{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs }:
    let pkgs = nixpkgs.legacyPackages.x86_64-linux;
    in { devShells.x86_64-linux.default = pkgs.mkShell {
      packages = with pkgs; [ rustc cargo rustfmt clippy gnumake cmake pkg-config sqlite python312 uv nodejs chromium ];
      LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [ pkgs.stdenv.cc.cc pkgs.libGL pkgs.glib pkgs.zlib ];
    }; };
}
