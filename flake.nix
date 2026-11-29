{
  description = "Instruments: Rust audio plugins (CLAP/VST3) with models trained in Julia";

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
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );

      # Oldest Julia accepted from the system before the flake's own is used instead.
      minJulia = "1.10";
    in
    {
      packages = forAllSystems (pkgs: {
        # Official Julia binaries, patched for Nix. Realised lazily by the default shell
        # only when the system has no (recent enough) julia of its own.
        julia = pkgs.julia-bin;
        default = self.packages.${pkgs.stdenv.hostPlatform.system}.julia;
      });

      devShells = forAllSystems (
        pkgs:
        let
          inherit (pkgs) lib stdenv;
          system = stdenv.hostPlatform.system;

          # Same toolchain as rustup would pick: rust-toolchain.toml is the single source.
          rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

          # Libraries a plugin's standalone build and its GUI (baseview / egui / vizia) link
          # or dlopen on Linux. macOS gets CoreAudio and Cocoa from the SDK.
          linuxLibs = with pkgs; [
            alsa-lib
            libjack2
            libGL
            libx11
            libxcursor
            libxrandr
            libxi
            libxcb
            libxcb-wm
            libxkbcommon
            vulkan-loader
            wayland
          ];

          common = with pkgs; [
            rust
            pkg-config
            cargo-nextest # faster test runner
            cargo-deny # licence / advisory checks (VST3 bindings are GPL: see the vault)
            just # task runner
            git
            nodejs_22 # Quartz (site/build.sh)
            nixfmt
          ];

          mkDevShell =
            { withJulia }:
            pkgs.mkShell {
              packages = common ++ lib.optionals withJulia [ pkgs.julia-bin ];
              buildInputs = lib.optionals stdenv.isLinux linuxLibs;

              LD_LIBRARY_PATH = lib.optionalString stdenv.isLinux (lib.makeLibraryPath linuxLibs);
              RUST_SRC_PATH = "${rust}/lib/rustlib/src/rust/library";
              # Julia's environment for training lives in training/ (Project.toml + Manifest.toml).
              JULIA_PROJECT = "@.";

              shellHook = lib.optionalString (!withJulia) ''
                # Use the system's julia when it is recent enough, otherwise fetch the flake's.
                # Set INSTRUMENTS_NIX_JULIA=1 to always use the flake's (pinned) Julia.
                _sys_julia="$(command -v julia || true)"
                _use_nix=1
                if [ -n "$_sys_julia" ] && [ "''${INSTRUMENTS_NIX_JULIA:-0}" != 1 ]; then
                  _v="$("$_sys_julia" --startup-file=no -e 'print(VERSION.major, ".", VERSION.minor)' 2>/dev/null || true)"
                  if [ -n "$_v" ] && [ "$(printf '%s\n%s\n' "${minJulia}" "$_v" | sort -V | head -n1)" = "${minJulia}" ]; then
                    _use_nix=0
                    echo "instruments: using system julia $_v ($_sys_julia)"
                  else
                    echo "instruments: system julia ''${_v:-?} is older than ${minJulia}; using the flake's"
                  fi
                fi
                if [ "$_use_nix" = 1 ]; then
                  _jl="$(nix build --no-link --print-out-paths '${self}#packages.${system}.julia')" \
                    && export PATH="$_jl/bin:$PATH" \
                    && echo "instruments: using flake julia ($_jl)"
                fi
                unset _sys_julia _use_nix _v _jl
              '';
            };
        in
        {
          # Julia from the system if present (>= minJulia), else from nixpkgs.
          default = mkDevShell { withJulia = false; };
          # Fully pinned, including Julia: for CI and bit-for-bit reproduction.
          pure = mkDevShell { withJulia = true; };
        }
      );

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
