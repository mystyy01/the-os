{
  description = "the-os";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          rustup
          gnumake
          cmake
          clang
          lld
          pkgsCross.x86_64-embedded.buildPackages.binutils-unwrapped
          nasm
          qemu
          grub2
          xorriso
          mtools
          dosfstools
          e2fsprogs
          OVMF.fd
        ];

        OVMF_FD = "${pkgs.OVMF.fd}/FV/OVMF.fd";

        hardeningDisable = [ "all" ];
      };
    };
}
