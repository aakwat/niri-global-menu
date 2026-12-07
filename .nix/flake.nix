{
  description = "Development shell for niri-global-menu";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  };

  outputs = inputs: {
    devShells = builtins.mapAttrs (system: pkgs: {
      default = pkgs.mkShell {
        packages = with pkgs; [
          cargo
          rustc
          clippy
          rustfmt
          rust-analyzer
          pkg-config
        ];
        buildInputs = [ pkgs.gtk3 ];
        RUST_SRC_PATH = pkgs.rustPlatform.rustLibSrc;
      };
    }) inputs.nixpkgs.legacyPackages;
  };
}
