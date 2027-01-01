{
  description = "mcsapi: an xmonad-like desktop policy for Smithay compositors";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # The toolchain comes from nixpkgs (rustc there is newer than the
    # workspace's rust-version), so its binary cache covers rustc, clippy and
    # rust-analyzer. crane has no inputs of its own, so it needs no `follows`.
    crane.url = "github:ipetkov/crane";
    # cargo losos-rules, the code rules and Clippy lints every repository of
    # LosOS has. Its modules are not used, so nor are the inputs they have.
    common = {
      url = "git+https://github.com/losos-project/common?shallow=1";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.disko.follows = "";
      inputs.impermanence.follows = "";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      common,
    }:
    let
      inherit (nixpkgs) lib;
      # Wayland only: Smithay and GPUI's wayland backend are Linux-only.
      systems = [ "x86_64-linux" ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      perSystem =
        pkgs:
        let
          craneLib = import ./nix/crane.nix { inherit crane pkgs; };

          # Cargo sources only; READMEs and the Node addon's JavaScript stay out
          # of the build hash. bindings/node is a workspace member, so its
          # Rust sources are in.
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              # The names clippy lets doc comments write without backticks.
              ./clippy.toml
              (lib.fileset.fileFilter (f: f.hasExt "rs" || f.name == "Cargo.toml") ./crates)
              ./crates/mcsapi-components-gpui/locales
              (lib.fileset.fileFilter (f: f.hasExt "rs" || f.name == "Cargo.toml") ./bindings/node)
              # mcsapi-global-menu writes its Wayland code from these.
              ./crates/mcsapi-global-menu/protocols
              # mcsapi-zed-icons' build.rs embeds these SVGs.
              ./crates/mcsapi-zed-icons/icons
            ];
          };

          libs = import ./nix/libs.nix { inherit pkgs; };
          lososRules = common.packages.${pkgs.stdenv.hostPlatform.system}.cargo-losos-rules;

          commonArgs = {
            inherit src;
            strictDeps = true;
            pname = "mcsapi-workspace";
            version = "0.1.0";
            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = libs.build;
            # Tests that open a window or create a GL context find the libs.
            LD_LIBRARY_PATH = lib.makeLibraryPath libs.runtime;
            VK_DRIVER_FILES = libs.softwareVulkan;
          };

          # One build per feature set, like the CI matrix: default and GPUI.
          variants = {
            default = "";
            gpui = "--features mcsapi/gpui,smithay-gpui/gpui,mcsapi-compositor/gpui";
          };

          depsFor =
            features:
            craneLib.buildDepsOnly (
              commonArgs
              // {
                cargoExtraArgs = "--locked --workspace ${features}";
              }
            );
          deps = lib.mapAttrs (_: depsFor) variants;

          variantChecks = lib.concatMapAttrs (
            name: features:
            let
              args = commonArgs // {
                cargoArtifacts = deps.${name};
                cargoExtraArgs = "--locked --workspace ${features}";
              };
            in
            {
              "clippy-${name}" = craneLib.mkCargoDerivation (
                args
                // {
                  pnameSuffix = "-clippy";
                  nativeBuildInputs = args.nativeBuildInputs ++ [
                    pkgs.clippy
                    lososRules
                  ];
                  buildPhaseCargoCommand = "cargo losos-rules --clippy --release --locked --workspace ${features} --all-targets";
                }
              );
              # Unit, integration and doc tests, as in CI.
              "test-${name}" = craneLib.cargoTest args;
              "doc-${name}" = craneLib.cargoDoc (
                args
                // {
                  cargoDocExtraArgs = "--no-deps";
                  RUSTDOCFLAGS = "-D warnings";
                }
              );
            }
          ) variants;

          bin =
            pname:
            craneLib.buildPackage (
              commonArgs
              // {
                inherit pname;
                cargoArtifacts = deps.default;
                cargoExtraArgs = "--locked -p ${pname}";
                doCheck = false;
                meta.mainProgram = pname;
              }
            );

          packages = rec {
            mcsapi-mcp = bin "mcsapi-mcp";
            x2mcsapi = bin "x2mcsapi";
            default = pkgs.symlinkJoin {
              name = "mcsapi";
              paths = [
                mcsapi-mcp
                x2mcsapi
              ];
            };
          };
        in
        {
          inherit packages;

          checks =
            variantChecks
            // {
              # Every code rule and the design rules (nix/check-code.ts).
              code-rules = import ./nix/code-rules.nix {
                inherit pkgs lososRules;
                src = self;
              };
              fmt = craneLib.cargoFmt {
                inherit (commonArgs) src pname version;
                cargoExtraArgs = "--all";
              };
              # The headless example CI runs after the tests.
              example-desktop = craneLib.mkCargoDerivation (
                commonArgs
                // {
                  pname = "mcsapi-example-desktop";
                  cargoArtifacts = deps.default;
                  # --workspace keeps feature unification, and so the deps, shared.
                  buildPhaseCargoCommand = ''
                    cargoWithProfile build --locked --workspace --examples
                    target/release/examples/desktop > desktop.out
                  '';
                  installPhaseCommand = "install -Dm644 desktop.out $out/desktop.out";
                }
              );
            }
            // lib.mapAttrs' (name: lib.nameValuePair "package-${name}") packages;

          devShells.default = import ./nix/shell.nix {
            inherit
              pkgs
              craneLib
              commonArgs
              lososRules
              ;
            deps = deps.gpui;
          };
        };

      all = forAllSystems perSystem;
    in
    {
      packages = lib.mapAttrs (_: s: s.packages) all;
      checks = lib.mapAttrs (_: s: s.checks) all;
      devShells = lib.mapAttrs (_: s: s.devShells) all;
    };
}
