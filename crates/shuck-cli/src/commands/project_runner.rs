use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::{Serialize, de::DeserializeOwned};
use shuck_cache::{CacheKey, CacheKeyHasher, FileCacheKey, PackageCache};

use crate::discover::{
    DiscoveredFile, DiscoveryOptions, ProjectRoot, SkippedInput, discover_files_with_status,
};

/// A file that could not be processed. Runs continue past these and report them
/// at the end with a non-zero exit status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileError {
    pub path: PathBuf,
    pub message: String,
}

impl FileError {
    pub(crate) fn new(path: &Path, message: impl std::fmt::Display) -> Self {
        Self {
            path: path.to_path_buf(),
            message: message.to_string(),
        }
    }

    pub(crate) fn read(path: &Path, err: &anyhow::Error) -> Self {
        Self::new(path, format_args!("cannot read file: {err:#}"))
    }
}

/// Writes per-file errors to stderr in a stable order.
pub(crate) fn print_file_errors(errors: &[FileError]) -> io::Result<()> {
    if errors.is_empty() {
        return Ok(());
    }
    let mut errors = errors.iter().collect::<Vec<_>>();
    errors.sort_by(|left, right| left.path.cmp(&right.path));
    let mut stderr = io::stderr().lock();
    for error in errors {
        writeln!(stderr, "error: {}: {}", error.path.display(), error.message)?;
    }
    stderr.flush()
}

fn print_skipped_inputs(skipped: &[SkippedInput]) {
    let mut stderr = io::stderr().lock();
    for input in skipped {
        let _ = writeln!(
            stderr,
            "warning: skipping {}: {}",
            input.path.display(),
            input.reason
        );
    }
}

/// Project runs grouped by root plus any files discovery could not read.
pub(crate) struct PreparedProjectRuns<T, S>
where
    T: Clone + Serialize + DeserializeOwned,
{
    pub runs: Vec<ProjectRun<T, S>>,
    pub file_errors: Vec<FileError>,
}

pub(crate) struct ProjectRun<T, S>
where
    T: Clone + Serialize + DeserializeOwned,
{
    pub files: Vec<DiscoveredFile>,
    pub settings: S,
    pub cache: Option<PackageCache<T>>,
    /// Files dropped from this run because their metadata could not be read.
    pub file_errors: Vec<FileError>,
}

#[derive(Debug, Clone)]
pub(crate) struct PendingProjectFile {
    pub file: DiscoveredFile,
    pub file_key: FileCacheKey,
}

pub(crate) struct ProjectRunRequest<'a> {
    pub inputs: &'a [PathBuf],
    pub cwd: &'a Path,
    pub discovery_options: &'a DiscoveryOptions,
    pub cache_root: &'a Path,
    pub no_cache: bool,
    pub cache_tag: &'static [u8],
}

#[derive(Debug, Clone)]
struct ProjectCacheKey<S> {
    cache_tag: &'static [u8],
    canonical_project_root: PathBuf,
    settings: S,
}

impl<S> CacheKey for ProjectCacheKey<S>
where
    S: CacheKey,
{
    fn cache_key(&self, state: &mut CacheKeyHasher) {
        state.write_tag(self.cache_tag);
        crate::cache::build_fingerprint().cache_key(state);
        self.canonical_project_root.cache_key(state);
        self.settings.cache_key(state);
    }
}

pub(crate) fn prepare_project_runs<T, S, F>(
    inputs: &[PathBuf],
    cwd: &Path,
    discovery_options: &DiscoveryOptions,
    cache_root: &Path,
    no_cache: bool,
    cache_tag: &'static [u8],
    resolve_settings: F,
) -> Result<PreparedProjectRuns<T, S>>
where
    T: Clone + Serialize + DeserializeOwned,
    S: CacheKey + Clone,
    F: FnMut(&ProjectRoot) -> Result<S>,
{
    prepare_project_runs_with_cache_key(
        ProjectRunRequest {
            inputs,
            cwd,
            discovery_options,
            cache_root,
            no_cache,
            cache_tag,
        },
        resolve_settings,
        |_, _, _, settings| Ok(settings.clone()),
    )
}

pub(crate) fn prepare_project_runs_with_cache_key<T, S, C, F, K>(
    request: ProjectRunRequest<'_>,
    mut resolve_settings: F,
    mut resolve_cache_key: K,
) -> Result<PreparedProjectRuns<T, S>>
where
    T: Clone + Serialize + DeserializeOwned,
    C: CacheKey,
    F: FnMut(&ProjectRoot) -> Result<S>,
    // Receives the run's own files, then every discovered file across all
    // runs (so keys can depend on inputs from sibling project roots).
    K: FnMut(&ProjectRoot, &[DiscoveredFile], &[DiscoveredFile], &S) -> Result<C>,
{
    let discovery =
        discover_files_with_status(request.inputs, request.cwd, request.discovery_options)?;
    print_skipped_inputs(&discovery.skipped);
    let file_errors = discovery
        .errors
        .into_iter()
        .map(|error| FileError {
            path: error.path,
            message: error.message,
        })
        .collect();
    let all_files = discovery.files;
    let mut groups: BTreeMap<ProjectRoot, Vec<DiscoveredFile>> = BTreeMap::new();
    for file in all_files.iter().cloned() {
        groups
            .entry(file.project_root.clone())
            .or_default()
            .push(file);
    }

    let mut runs = Vec::new();
    for (project_root, files) in groups {
        let settings = resolve_settings(&project_root)?;
        let cache = if request.no_cache {
            None
        } else {
            let cache_settings = resolve_cache_key(&project_root, &files, &all_files, &settings)?;
            Some(PackageCache::<T>::open(
                request.cache_root,
                project_root.canonical_root.clone(),
                crate::cache::CACHE_VERSION_DIR,
                &ProjectCacheKey {
                    cache_tag: request.cache_tag,
                    canonical_project_root: project_root.canonical_root.clone(),
                    settings: cache_settings,
                },
            )?)
        };

        runs.push(ProjectRun {
            files,
            settings,
            cache,
            file_errors: Vec::new(),
        });
    }

    Ok(PreparedProjectRuns { runs, file_errors })
}

impl<T, S> ProjectRun<T, S>
where
    T: Clone + Serialize + DeserializeOwned,
{
    pub(crate) fn take_pending_files<F>(&mut self, on_hit: F) -> Result<Vec<PendingProjectFile>>
    where
        F: FnMut(DiscoveredFile, T) -> Result<()>,
    {
        self.take_pending_files_with_validator(|_, _| Ok(true), on_hit)
    }

    pub(crate) fn take_pending_files_with_validator<V, F>(
        &mut self,
        mut validate_hit: V,
        mut on_hit: F,
    ) -> Result<Vec<PendingProjectFile>>
    where
        V: FnMut(&DiscoveredFile, &T) -> Result<bool>,
        F: FnMut(DiscoveredFile, T) -> Result<()>,
    {
        let mut pending = Vec::new();

        for file in self.files.drain(..) {
            let file_key = match FileCacheKey::from_path(&file.absolute_path) {
                Ok(file_key) => file_key,
                Err(err) => {
                    self.file_errors.push(FileError::new(
                        &file.display_path,
                        format_args!("cannot access file: {err}"),
                    ));
                    continue;
                }
            };
            if let Some(cache) = self.cache.as_mut()
                && let Some(cached) = cache.get(&file.relative_path, &file_key)
            {
                if !validate_hit(&file, &cached)? {
                    pending.push(PendingProjectFile { file, file_key });
                    continue;
                }
                on_hit(file, cached)?;
                continue;
            }

            pending.push(PendingProjectFile { file, file_key });
        }

        Ok(pending)
    }

    pub(crate) fn persist_cache(self) -> Result<()> {
        if let Some(cache) = self.cache {
            cache.persist()?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde::{Deserialize, Serialize};
    use tempfile::tempdir;

    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    struct DummyCacheData {
        name: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct DummySettings;

    impl CacheKey for DummySettings {
        fn cache_key(&self, state: &mut CacheKeyHasher) {
            state.write_tag(b"dummy-settings");
        }
    }

    fn cache_root(root: &Path) -> PathBuf {
        root.join("cache")
    }

    fn discovery_options(cache_root: &Path) -> DiscoveryOptions {
        DiscoveryOptions {
            parallel: false,
            cache_root: Some(cache_root.to_path_buf()),
            ..DiscoveryOptions::default()
        }
    }

    #[test]
    fn groups_discovered_files_by_project_root() {
        let tempdir = tempdir().unwrap();
        let nested = tempdir.path().join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(tempdir.path().join("shuck.toml"), "[format]\n").unwrap();
        fs::write(nested.join("shuck.toml"), "[format]\n").unwrap();
        fs::write(tempdir.path().join("root.sh"), "#!/bin/bash\necho root\n").unwrap();
        fs::write(nested.join("nested.sh"), "#!/bin/bash\necho nested\n").unwrap();

        let runs = prepare_project_runs::<DummyCacheData, DummySettings, _>(
            &[tempdir.path().to_path_buf()],
            tempdir.path(),
            &discovery_options(&cache_root(tempdir.path())),
            &cache_root(tempdir.path()),
            true,
            b"dummy-cache",
            |_| Ok(DummySettings),
        )
        .unwrap()
        .runs;

        assert_eq!(runs.len(), 2);
        let mut display_paths = runs
            .iter()
            .map(|run| run.files[0].display_path.clone())
            .collect::<Vec<_>>();
        display_paths.sort();
        assert_eq!(
            display_paths,
            vec![PathBuf::from("nested/nested.sh"), PathBuf::from("root.sh")]
        );
    }

    #[test]
    fn cached_hits_are_reported_and_uncached_files_stay_pending() {
        let tempdir = tempdir().unwrap();
        fs::write(tempdir.path().join("one.sh"), "#!/bin/bash\necho one\n").unwrap();
        fs::write(tempdir.path().join("two.sh"), "#!/bin/bash\necho two\n").unwrap();

        let cache_root = cache_root(tempdir.path());
        let mut runs = prepare_project_runs::<DummyCacheData, DummySettings, _>(
            &[tempdir.path().to_path_buf()],
            tempdir.path(),
            &discovery_options(&cache_root),
            &cache_root,
            false,
            b"dummy-cache",
            |_| Ok(DummySettings),
        )
        .unwrap()
        .runs;
        let mut run = runs.pop().unwrap();
        let mut pending = run.take_pending_files(|_, _| unreachable!()).unwrap();
        assert_eq!(pending.len(), 2);

        let cached = pending.remove(0);
        run.cache.as_mut().unwrap().insert(
            cached.file.relative_path.clone(),
            cached.file_key.clone(),
            DummyCacheData {
                name: cached.file.display_path.display().to_string(),
            },
        );
        run.persist_cache().unwrap();

        let mut runs = prepare_project_runs::<DummyCacheData, DummySettings, _>(
            &[tempdir.path().to_path_buf()],
            tempdir.path(),
            &discovery_options(&cache_root),
            &cache_root,
            false,
            b"dummy-cache",
            |_| Ok(DummySettings),
        )
        .unwrap()
        .runs;
        let mut run = runs.pop().unwrap();

        let mut cached_hits = Vec::new();
        let pending = run
            .take_pending_files(|file, cached| {
                cached_hits.push((file.display_path, cached.name));
                Ok(())
            })
            .unwrap();

        assert_eq!(cached_hits.len(), 1);
        assert_eq!(pending.len(), 1);
    }
}
