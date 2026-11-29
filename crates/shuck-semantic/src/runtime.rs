use shuck_ast::{Name, Word};
use shuck_parser::ShellDialect;

const COMMON_PREINITIALIZED: &[&str] = &[
    "IFS",
    "OPTIND",
    "OPTARG",
    "OPTERR",
    "USER",
    "HOME",
    "HOSTNAME",
    "SHELL",
    "PWD",
    "TERM",
    "PATH",
    "CDPATH",
    "LD_LIBRARY_PATH",
    "LANG",
    "SUDO_USER",
    "DOAS_USER",
    "BASH_ENV",
    "BASH_XTRACEFD",
    "ENV",
    "INPUTRC",
    "MAIL",
    "OLDPWD",
    "PS1",
    "PS2",
    "PS4",
    "PROMPT_DIRTRIM",
    "SECONDS",
    "TIMEFORMAT",
    "TMOUT",
    "COMPREPLY",
];

const BASH_PREINITIALIZED: &[&str] = &[
    "EUID",
    "UID",
    "PPID",
    "SHLVL",
    "BASHPID",
    "EPOCHSECONDS",
    "BASH_ALIASES",
    "BASH_ARGC",
    "BASH_ARGV",
    "BASH_CMDS",
    "LINENO",
    "FUNCNAME",
    "BASH_SOURCE",
    "BASH_LINENO",
    "RANDOM",
    "BASH_REMATCH",
    "READLINE_LINE",
    "BASH_VERSION",
    "BASH_VERSINFO",
    "OSTYPE",
    "HISTCONTROL",
    "HISTFILE",
    "HISTFILESIZE",
    "HISTIGNORE",
    "HISTSIZE",
    "HISTTIMEFORMAT",
    "PIPESTATUS",
    "DIRSTACK",
    "GROUPS",
    "MAPFILE",
    "COLUMNS",
    "PROMPT_COMMAND",
    "PS3",
    "READLINE_POINT",
    "COMP_WORDBREAKS",
    "COMP_WORDS",
    "COMP_CWORD",
    "COMPREPLY",
    "COPROC",
];

const BASH_PREINITIALIZED_ARRAYS: &[&str] = &[
    "BASH_ALIASES",
    "BASH_ARGC",
    "BASH_ARGV",
    "BASH_CMDS",
    "BASH_LINENO",
    "BASH_REMATCH",
    "BASH_SOURCE",
    "BASH_VERSINFO",
    "COMP_WORDS",
    "COMPREPLY",
    "COPROC",
    "DIRSTACK",
    "FUNCNAME",
    "GROUPS",
    "MAPFILE",
    "PIPESTATUS",
];

const COMMON_KNOWN_RUNTIME_NAMES: &[&str] = &[
    "IFS",
    "USER",
    "HOME",
    "SHELL",
    "PWD",
    "TERM",
    "PATH",
    "CDPATH",
    "LANG",
    "SUDO_USER",
    "DOAS_USER",
    "PPID",
    "HOSTNAME",
    "SECONDS",
    "EUID",
    "TMPDIR",
    "GEM_HOME",
    "GEM_PATH",
];

const BASH_KNOWN_RUNTIME_NAMES: &[&str] = &[
    "LINENO",
    "FUNCNAME",
    "BASH_SOURCE",
    "BASH_LINENO",
    "RANDOM",
    "PIPESTATUS",
    "BASH_REMATCH",
    "READLINE_LINE",
    "BASH_VERSION",
    "BASH_VERSINFO",
    "OSTYPE",
    "HISTCONTROL",
    "HISTSIZE",
];

const ZSH_PREINITIALIZED: &[&str] = &[
    "ARGC",
    "BUFFER",
    "COLUMNS",
    "CURSOR",
    "histchars",
    "KEYS",
    "LBUFFER",
    "LINES",
    "MAILPATH",
    "MANPATH",
    "MATCH",
    "MBEGIN",
    "MEND",
    "MODULE_PATH",
    "NUMERIC",
    "POSTDISPLAY",
    "PROMPT",
    "PROMPT2",
    "PROMPT3",
    "PROMPT4",
    "PROMPT_EOL_MARK",
    "PSVAR",
    "RPROMPT",
    "RPROMPT2",
    "RPS1",
    "RPS2",
    "RBUFFER",
    "SPROMPT",
    "TIMEFMT",
    "WIDGET",
    "ZSH_ARGZERO",
    "ZSH_EVAL_CONTEXT",
    "ZSH_NAME",
    "ZSH_PATCHLEVEL",
    "ZSH_SUBSHELL",
    "ZSH_VERSION",
    "aliases",
    "argv",
    "cdpath",
    "commands",
    "dirstack",
    "fpath",
    "funcfiletrace",
    "functions",
    "funcsourcetrace",
    "funcstack",
    "functrace",
    "historywords",
    "jobdirs",
    "jobstates",
    "jobtexts",
    "mailpath",
    "manpath",
    "match",
    "mbegin",
    "mend",
    "module_path",
    "nameddirs",
    "options",
    "parameters",
    "path",
    "pipestatus",
    "psvar",
    // Zsh populates these in regex and ZLE contexts, but they are still
    // reserved runtime-provided names rather than user-defined locals.
    "region_highlight",
    "signals",
    "status",
    "termcap",
    "terminfo",
    "widgets",
    "zsh_eval_context",
];

const ZSH_PREINITIALIZED_ARRAYS: &[&str] = &[
    "aliases",
    "argv",
    "cdpath",
    "commands",
    "dirstack",
    "fpath",
    "funcfiletrace",
    "functions",
    "funcsourcetrace",
    "funcstack",
    "functrace",
    "historywords",
    "jobdirs",
    "jobstates",
    "jobtexts",
    "mailpath",
    "manpath",
    "match",
    "mbegin",
    "mend",
    "module_path",
    "nameddirs",
    "options",
    "parameters",
    "path",
    "pipestatus",
    "psvar",
    "signals",
    "termcap",
    "terminfo",
    "widgets",
    "zsh_eval_context",
];

const ZSH_PREINITIALIZED_ASSOCIATIVE_ARRAYS: &[&str] = &[
    "aliases",
    "compstate",
    "commands",
    "functions",
    "jobdirs",
    "jobstates",
    "jobtexts",
    "nameddirs",
    "options",
    "parameters",
    "termcap",
    "terminfo",
    "widgets",
];

// Parameters the zsh completion system (zshcompwid/zshcompsys) has already
// set up by the time an autoloaded completion function (`#compdef`/`#autoload`)
// runs. Assigning to them also feeds back into the completion widget, so they
// count as consumed too.
const ZSH_COMPLETION_FUNCTION_PREINITIALIZED: &[&str] = &[
    "CURRENT",
    "IPREFIX",
    "ISUFFIX",
    "PREFIX",
    "QIPREFIX",
    "QISUFFIX",
    "SUFFIX",
    "compstate",
    "curcontext",
    "service",
    "words",
];

const ZSH_COMPLETION_FUNCTION_PREINITIALIZED_ARRAYS: &[&str] = &["words"];

const ZSH_COMPLETION_FUNCTION_PREINITIALIZED_ASSOCIATIVE_ARRAYS: &[&str] = &["compstate"];

// Names that completion functions conventionally declare so that
// `_arguments` (possibly called from a helper) can fill them in by name. A
// declaration without a direct read is the intended pattern. `expl` is not
// listed: it only matters when passed to a helper such as `_wanted`, which the
// builder already records as a use.
const ZSH_COMPLETION_FUNCTION_ALWAYS_USED_BINDINGS: &[&str] =
    &["context", "line", "opt_args", "state", "state_descr"];

const ALWAYS_USED_BINDINGS: &[&str] = &["IFS", "PATH", "CDPATH", "COMPREPLY", "FLAGS_PARENT"];
const BASH_ALWAYS_USED_BINDINGS: &[&str] = &["COMPREPLY"];
const EMPTY_IMPLICIT_READS: &[&str] = &[];
const READ_IMPLICIT_READS: &[&str] = &["IFS"];
const COMMON_KNOWN_BUILTINS: &[&str] = &[
    "break", "builtin", "command", "continue", "exit", "export", "getopts", "printf", "read",
    "readonly", "return",
];
const BASH_KNOWN_BUILTINS: &[&str] = &["mapfile", "readarray"];
const ZSH_KNOWN_BUILTINS: &[&str] = &["compinit", "integer", "zparseopts", "zstyle"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RuntimePrelude {
    shell_dialect: ShellDialect,
    bash_enabled: bool,
    common_preinitialized: &'static [&'static str],
    bash_preinitialized: &'static [&'static str],
    zsh_preinitialized: &'static [&'static str],
    always_used_bindings: &'static [&'static str],
    bash_always_used_bindings: &'static [&'static str],
    zsh_completion_function: bool,
}

impl RuntimePrelude {
    pub(crate) fn new(shell_dialect: ShellDialect, bash_enabled: bool) -> Self {
        Self {
            shell_dialect,
            bash_enabled,
            common_preinitialized: COMMON_PREINITIALIZED,
            bash_preinitialized: BASH_PREINITIALIZED,
            zsh_preinitialized: ZSH_PREINITIALIZED,
            always_used_bindings: ALWAYS_USED_BINDINGS,
            bash_always_used_bindings: BASH_ALWAYS_USED_BINDINGS,
            zsh_completion_function: false,
        }
    }

    /// Marks the file as a zsh autoloaded completion function, which runs with
    /// the completion system's special parameters already in place.
    pub(crate) fn with_zsh_completion_function(mut self, enabled: bool) -> Self {
        self.zsh_completion_function = enabled && self.shell_dialect == ShellDialect::Zsh;
        self
    }

    pub(crate) fn bash_enabled(&self) -> bool {
        self.bash_enabled
    }

    pub(crate) fn is_preinitialized(&self, name: &Name) -> bool {
        contains_name(self.common_preinitialized, name)
            || is_locale_binding(name)
            || (self.bash_enabled && contains_name(self.bash_preinitialized, name))
            || (self.shell_dialect == ShellDialect::Zsh
                && contains_name(self.zsh_preinitialized, name))
            || (self.zsh_completion_function
                && contains_name(ZSH_COMPLETION_FUNCTION_PREINITIALIZED, name))
    }

    pub(crate) fn is_known_runtime_name(&self, name: &Name) -> bool {
        contains_name(COMMON_KNOWN_RUNTIME_NAMES, name)
            || contains_name(BASH_KNOWN_RUNTIME_NAMES, name)
            || is_locale_binding(name)
            || (self.shell_dialect == ShellDialect::Zsh
                && contains_name(self.zsh_preinitialized, name))
            || (self.zsh_completion_function
                && contains_name(ZSH_COMPLETION_FUNCTION_PREINITIALIZED, name))
    }

    pub(crate) fn is_preinitialized_array(&self, name: &Name) -> bool {
        (self.bash_enabled && contains_name(BASH_PREINITIALIZED_ARRAYS, name))
            || (self.shell_dialect == ShellDialect::Zsh
                && contains_name(ZSH_PREINITIALIZED_ARRAYS, name))
            || (self.zsh_completion_function
                && contains_name(ZSH_COMPLETION_FUNCTION_PREINITIALIZED_ARRAYS, name))
    }

    pub(crate) fn is_preinitialized_associative_array(&self, name: &Name) -> bool {
        (self.shell_dialect == ShellDialect::Zsh
            && contains_name(ZSH_PREINITIALIZED_ASSOCIATIVE_ARRAYS, name))
            || (self.zsh_completion_function
                && contains_name(
                    ZSH_COMPLETION_FUNCTION_PREINITIALIZED_ASSOCIATIVE_ARRAYS,
                    name,
                ))
    }

    pub(crate) fn preinitialized_names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        names.extend_from_slice(self.common_preinitialized);
        if self.bash_enabled {
            names.extend_from_slice(self.bash_preinitialized);
        }
        if self.shell_dialect == ShellDialect::Zsh {
            names.extend_from_slice(self.zsh_preinitialized);
        }
        if self.zsh_completion_function {
            names.extend_from_slice(ZSH_COMPLETION_FUNCTION_PREINITIALIZED);
        }
        names.sort_unstable();
        names.dedup();
        names
    }

    pub(crate) fn known_builtin_names(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        names.extend_from_slice(COMMON_KNOWN_BUILTINS);
        if self.bash_enabled {
            names.extend_from_slice(BASH_KNOWN_BUILTINS);
        }
        if self.shell_dialect == ShellDialect::Zsh {
            names.extend_from_slice(ZSH_KNOWN_BUILTINS);
        }
        names.sort_unstable();
        names.dedup();
        names
    }

    pub(crate) fn is_always_used_binding(&self, name: &Name) -> bool {
        self.is_preinitialized(name)
            || contains_name(self.always_used_bindings, name)
            || is_locale_binding(name)
            || (self.bash_enabled && contains_name(self.bash_always_used_bindings, name))
            || (self.zsh_completion_function
                && contains_name(ZSH_COMPLETION_FUNCTION_ALWAYS_USED_BINDINGS, name))
    }

    pub(crate) fn implicit_reads_for_simple_command(
        &self,
        command_name: &Name,
        _args: &[&Word],
        _source: &str,
    ) -> &'static [&'static str] {
        match command_name.as_str() {
            "read" => READ_IMPLICIT_READS,
            _ => EMPTY_IMPLICIT_READS,
        }
    }
}

/// Returns `true` when `source` is a zsh autoload function file: its first line
/// is a `#compdef` or `#autoload` tag, which compinit requires on that line.
#[must_use]
pub fn source_has_zsh_autoload_tag(source: &str) -> bool {
    let first_line = source.split_once('\n').map_or(source, |(line, _)| line);
    is_zsh_autoload_tag_line(first_line)
}

/// Returns `true` when `line` is a zsh autoload/completion tag comment
/// (`#compdef …` or `#autoload …`). The tag must directly follow `#`.
#[must_use]
pub fn is_zsh_autoload_tag_line(line: &str) -> bool {
    line.trim_start()
        .strip_prefix('#')
        .is_some_and(|comment| comment.starts_with("compdef") || comment.starts_with("autoload"))
}

fn contains_name(names: &[&str], name: &Name) -> bool {
    names.iter().any(|candidate| *candidate == name.as_str())
}

fn is_locale_binding(name: &Name) -> bool {
    let name = name.as_str();
    name == "LANG" || name.starts_with("LC_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_zsh_autoload_tag_only_on_first_line() {
        assert!(source_has_zsh_autoload_tag("#compdef git\n_arguments\n"));
        assert!(source_has_zsh_autoload_tag("#autoload\n"));
        assert!(!source_has_zsh_autoload_tag("# compdef git\n"));
        assert!(!source_has_zsh_autoload_tag("#!/bin/zsh\n#compdef git\n"));
        assert!(!source_has_zsh_autoload_tag(""));
    }

    #[test]
    fn completion_function_parameters_require_zsh_and_the_flag() {
        let words = Name::from("words");
        let state = Name::from("state");

        let plain = RuntimePrelude::new(ShellDialect::Zsh, false);
        assert!(!plain.is_preinitialized(&words));
        assert!(!plain.is_always_used_binding(&state));

        let completion =
            RuntimePrelude::new(ShellDialect::Zsh, false).with_zsh_completion_function(true);
        assert!(completion.is_preinitialized(&words));
        assert!(completion.is_preinitialized_array(&words));
        assert!(completion.is_preinitialized_associative_array(&Name::from("compstate")));
        assert!(completion.is_always_used_binding(&state));
        assert!(!completion.is_preinitialized(&state));

        let bash = RuntimePrelude::new(ShellDialect::Bash, true).with_zsh_completion_function(true);
        assert!(!bash.is_preinitialized(&words));
        assert!(!bash.is_always_used_binding(&state));
    }
}
