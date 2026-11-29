{
  lib,
  rustPlatform,
}: let
  workspaceToml = (lib.importTOML ../Cargo.toml).workspace.package;
  cliToml = (lib.importTOML ../crates/shuck-cli/Cargo.toml).package;
in
  rustPlatform.buildRustPackage {
    pname = "shuck";
    inherit (workspaceToml) version;

    # Only the Cargo workspace goes into the build, so edits to docs, the
    # website, or CI config don't change the derivation or force a rebuild.
    src = lib.fileset.toSource {
      root = ../.;
      fileset = lib.fileset.unions [
        ../Cargo.toml
        ../Cargo.lock
        ../crates
        # `crates/shuck-linter/{rules,contracts}` are symlinks into these;
        # the linter's build script reads them to generate rule metadata.
        ../docs/rules
        ../contracts
      ];
    };

    cargoLock.lockFile = ../Cargo.lock;

    cargoBuildFlags = ["-p" cliToml.name];
    cargoTestFlags = ["-p" cliToml.name];

    # Nix's hardened GCC defines `_FORTIFY_SOURCE` unconditionally, which emits a
    # warning when optimization is disabled. jemalloc's `configure` compiles a test
    # with `-O0` plus `-Werror`, so that warning fails the build.
    hardeningDisable = ["fortify"];

    meta = {
      inherit (cliToml) description;
      homepage = "https://github.com/ewhauser/shuck";
      changelog = "https://github.com/ewhauser/shuck/blob/main/CHANGELOG.md";
      license = lib.licenses.mit;
      mainProgram = "shuck";
      platforms = import ./package-systems.nix;
    };
  }
