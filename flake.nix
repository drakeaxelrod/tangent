{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

        toolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
        };

        libraries = with pkgs; [
          webkitgtk_4_1
          gtk3
          cairo
          gdk-pixbuf
          glib
          dbus
          openssl
          librsvg
          libayatana-appindicator
        ];

      in {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            pkg-config
            toolchain
            nodejs_22
            nodePackages.pnpm
            cargo-tauri
          ];

          buildInputs = with pkgs; [
            webkitgtk_4_1
            gtk3
            librsvg
            openssl
            dbus
            libsoup_3
            glib
            cairo
            gdk-pixbuf
            harfbuzz
            pango

            # protobuf compiler for prost-build
            protobuf

            # BLE runtime support
            bluez

            # for commands
            just

            # System tray support
            libayatana-appindicator

            # for quick commands
            python3
          ];

          shellHook = ''
            export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath libraries}:$LD_LIBRARY_PATH"
            export OPENSSL_INCLUDE_DIR="${pkgs.openssl.dev}/include/openssl"
            export OPENSSL_LIB_DIR="${pkgs.openssl.out}/lib"
            export OPENSSL_ROOT_DIR="${pkgs.openssl.out}"
            export WEBKIT_DISABLE_COMPOSITING_MODE=1
          '';
        };
      });
}
