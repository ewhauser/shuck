{
  description = "A fast shell script linter";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    nixpkgs,
    flake-utils,
    rust-overlay,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [(import rust-overlay)];
        };

        # Build with the same pinned toolchain that `rust-toolchain.toml` selects
        # for rustup users, so the package and local builds use one compiler.
        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        rustPlatform = pkgs.makeRustPlatform {
          cargo = rustToolchain;
          rustc = rustToolchain;
        };
      in
        {
          devShells.default = pkgs.mkShell {
            packages = with pkgs; [
              hyperfine
              samply
              neovim
              python3
              lua
              shellcheck
              shfmt
              zsh
              cargo-fuzz
              cargo-shear
              yq
            ];
          };
        }
        // pkgs.lib.optionalAttrs (builtins.elem system (import ./nix/package-systems.nix)) {
          packages = rec {
            shuck = pkgs.callPackage ./nix/package.nix {inherit rustPlatform;};
            default = shuck;
          };
        }
    );
}
