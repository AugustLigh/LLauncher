{
  description = "LLauncher NixOS development environment and package";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane";
  };

  outputs =
    { nixpkgs, crane, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      lib = pkgs.lib;
      craneLib = crane.mkLib pkgs;

      version = (builtins.fromJSON (builtins.readFile ./package.json)).version;

      gstPluginPath = lib.makeSearchPathOutput "lib" "lib/gstreamer-1.0" (
        with pkgs.gst_all_1;
        [
          gst-plugins-base
          gst-plugins-good
          gst-libav
        ]
      );
      gioModuleDir = "${pkgs.glib-networking}/lib/gio/modules";
      trayLibPath = lib.makeLibraryPath [ pkgs.libayatana-appindicator ];

      frontend = pkgs.stdenv.mkDerivation {
        pname = "llauncher-frontend";
        inherit version;
        src = lib.fileset.toSource {
          root = ./.;
          fileset = lib.fileset.unions [
            ./index.html
            ./package.json
            ./yarn.lock
            ./tsconfig.json
            ./tsconfig.node.json
            ./vite.config.js
            ./public
            ./src
          ];
        };

        offlineCache = pkgs.fetchYarnDeps {
          yarnLock = ./yarn.lock;
          hash = "sha256-VkELfFDluG+EFYNzrZMzOQOWEb4thgCKrd6B2Hv+eWc=";
        };

        nativeBuildInputs = with pkgs; [
          nodejs
          yarnConfigHook
          yarnBuildHook
        ];

        installPhase = ''
          runHook preInstall
          cp -r dist "$out"
          runHook postInstall
        '';
      };

      rustCommon = {
        pname = "llauncher";
        inherit version;
        strictDeps = true;
        doCheck = false;
        dontWrapGApps = true;

        nativeBuildInputs = with pkgs; [
          pkg-config
          wrapGAppsHook3
        ];
        buildInputs = with pkgs; [
          webkitgtk_4_1
          openssl
          dbus
        ];
      };

      cargoArtifacts = craneLib.buildDepsOnly (
        rustCommon
        // {
          cargoExtraArgs = "--features tauri/custom-protocol --lib";
          src = lib.fileset.toSource {
            root = ./src-tauri;
            fileset = lib.fileset.unions [
              ./src-tauri/Cargo.toml
              ./src-tauri/Cargo.lock
              ./src-tauri/build.rs
            ];
          };
        }
      );

      llauncher = craneLib.buildPackage (
        rustCommon
        // {
          inherit cargoArtifacts;
          cargoExtraArgs = "--features tauri/custom-protocol --bin llauncher";

          src = lib.fileset.toSource {
            root = ./src-tauri;
            fileset = lib.fileset.unions [
              ./src-tauri/Cargo.toml
              ./src-tauri/Cargo.lock
              ./src-tauri/build.rs
              ./src-tauri/tauri.conf.json
              ./src-tauri/src
              ./src-tauri/capabilities
              ./src-tauri/icons
              ./src-tauri/gryphlink-start/gryphlink-start.exe
              ./src-tauri/efmi-inject/efmi-inject.exe
            ];
          };

          postPatch = ''
            substituteInPlace Cargo.toml \
              --replace-fail 'crate-type = ["staticlib", "cdylib", "rlib"]' 'crate-type = ["rlib"]'
          '';

          preBuild = ''
            ln -s ${frontend} ../dist
          '';

          postInstall = ''
            install -Dm644 ${./packaging/flatpak/io.github.augustligh.LLauncher.desktop} \
              "$out/share/applications/io.github.augustligh.LLauncher.desktop"
            for spec in 32x32:32x32.png 64x64:64x64.png 128x128:128x128.png 256x256:128x128@2x.png 512x512:icon.png; do
              install -Dm644 "icons/''${spec#*:}" \
                "$out/share/icons/hicolor/''${spec%%:*}/apps/io.github.augustligh.LLauncher.png"
            done
          '';

          postFixup = ''
            mv "$out/bin/llauncher" "$out/bin/.llauncher-unwrapped"
            gappsWrapperArgs+=(
              --prefix LD_LIBRARY_PATH : "${trayLibPath}"
              --set-default GIO_MODULE_DIR "${gioModuleDir}"
              --set-default GST_PLUGIN_SYSTEM_PATH_1_0 "${gstPluginPath}"
            )
            wrapGApp "$out/bin/.llauncher-unwrapped"
            cat > "$out/bin/llauncher" <<EOF
            #!${pkgs.runtimeShell}
            exec ${pkgs.steam-run-free}/bin/steam-run "$out/bin/.llauncher-unwrapped" "\$@"
            EOF
            chmod +x "$out/bin/llauncher"
          '';

          meta = {
            description = "Open-source launcher for Arknights: Endfield";
            homepage = "https://github.com/AugustLigh/LLauncher";
            license = lib.licenses.mit;
            mainProgram = "llauncher";
            platforms = [ system ];
          };
        }
      );
    in
    {
      packages.${system}.default = llauncher;

      devShells.${system}.default = craneLib.devShell {
        inputsFrom = [ llauncher ];
        packages = with pkgs; [
          rust-analyzer
          cargo-tauri
          nodejs
          yarn
        ];

        GIO_MODULE_DIR = gioModuleDir;
        GST_PLUGIN_SYSTEM_PATH_1_0 = gstPluginPath;

        shellHook = ''
          export LD_LIBRARY_PATH="${trayLibPath}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        '';
      };
    };
}
