{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      supportedSystems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forSupportedSystems = nixpkgs.lib.genAttrs supportedSystems;

      pkgsFor = forSupportedSystems (
        system:
        import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        }
      );

      mkRustToolchain = pkgs: pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

      workspaceMetadata = builtins.fromTOML (builtins.readFile ./Cargo.toml);
    in
    {
      packages = forSupportedSystems (
        system:
        let
          pkgs = pkgsFor.${system};
          rustToolchain = mkRustToolchain pkgs;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = rustToolchain;
            rustc = rustToolchain;
          };
        in
        {
          default = rustPlatform.buildRustPackage {
            pname = "closure-blk";
            version = workspaceMetadata.workspace.package.version;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
          };
        }
      );

      devShells = forSupportedSystems (
        system:
        let
          pkgs = pkgsFor.${system};
          rustToolchain = mkRustToolchain pkgs;
        in
        {
          default = pkgs.mkShell {
            packages = [
              rustToolchain
              pkgs.rust-analyzer
            ];
          };
        }
      );

      formatter = forSupportedSystems (
        system:
        let
          pkgs = pkgsFor.${system};
          rustToolchain = mkRustToolchain pkgs;
        in
        pkgs.treefmt.withConfig {
          runtimeInputs = [
            rustToolchain
            pkgs.taplo
            pkgs.nixfmt
          ];
          settings.formatter = {
            rust = {
              command = "rustfmt";
              includes = [ "*.rs" ];
            };
            toml = {
              command = "taplo";
              options = [ "format" ];
              includes = [ "*.toml" ];
            };
            nix = {
              command = "nixfmt";
              includes = [ "*.nix" ];
            };
          };
        }
      );
    };
}
