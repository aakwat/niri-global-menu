{
  description = "Global application menu for Niri and Waybar";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  };

  outputs = inputs: {
    packages = builtins.mapAttrs (system: pkgs: {
      default = pkgs.rustPlatform.buildRustPackage {
        pname = "niri-global-menu";
        version = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).workspace.package.version;
        src = ../.;
        cargoLock.lockFile = ../Cargo.lock;
        nativeBuildInputs = [ pkgs.pkg-config ];
        buildInputs = [ pkgs.gtk3 ];
        doCheck = false;
      };
    }) inputs.nixpkgs.legacyPackages;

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
