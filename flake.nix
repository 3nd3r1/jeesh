{
  description = "A tmux-native console for Claude Code and Antigravity CLI instances";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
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
            }
          )
        );
    in
    {
      packages = forAllSystems (
        pkgs:
        let
          cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
          jeesh = pkgs.rustPlatform.buildRustPackage {
            pname = cargoToml.package.name;
            version = cargoToml.package.version;

            src = pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./src
                ./tests
              ];
            };

            cargoLock.lockFile = ./Cargo.lock;

            nativeBuildInputs = [
              pkgs.pkg-config
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
              pkgs.makeWrapper
            ];

            buildInputs = [ pkgs.sqlite ];

            nativeCheckInputs = [ pkgs.tmux ];

            postInstall = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
              wrapProgram $out/bin/jeesh \
                --suffix PATH : ${pkgs.lib.makeBinPath [ pkgs.libnotify ]}
            '';

            meta = {
              description = cargoToml.package.description;
              homepage = cargoToml.package.homepage;
              license = pkgs.lib.licenses.mit;
              mainProgram = "jeesh";
            };
          };
        in
        {
          inherit jeesh;
          default = jeesh;
        }
      );

      devShells = forAllSystems (pkgs: {
        default = import ./shell.nix { inherit pkgs; };
      });

      checks = forAllSystems (pkgs: {
        jeesh = self.packages.${pkgs.stdenv.hostPlatform.system}.jeesh;
      });
    };
}
