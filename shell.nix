{
  pkgs ? import <nixpkgs> { },
}:

pkgs.mkShell {
  buildInputs = with pkgs; [
    cargo
    clippy
    gnumake
    nodejs_22
    rustc
    rustfmt
    tmux
  ];

  # The pinned backlog CLI (tools/bin/backlog).
  shellHook = ''
    export PATH="$PWD/tools/bin:$PATH"
  '';
}
