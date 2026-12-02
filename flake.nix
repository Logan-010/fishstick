{
  description = "Fishstick Flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    flake-utils.url = "github:numtide/flake-utils";

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    naersk = {
      url = "github:nix-community/naersk";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      fenix,
      naersk,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };

        toolchain = fenix.packages.${system}.latest.toolchain;

        naersk-lib = pkgs.callPackage naersk {
          cargo = toolchain;
          rustc = toolchain;
        };

        # pdfium-render's `static` feature uses direct link-time bindings.
        # Nixpkgs ships a shared PDFium library; Nix retains it in the runtime
        # closure, without requiring dlopen() or a runtime library-path variable.
        pdfium = pkgs.pdfium;
        pdfiumLibPath = "${pkgs.lib.getLib pdfium}/lib";
      in
      {
        packages.default = naersk-lib.buildPackage {
          src = ./.;
          buildInputs = [ pdfium ];
          PDFIUM_DYNAMIC_LIB_PATH = pdfiumLibPath;
          doCheck = true;
        };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            # Rust
            toolchain
            rust-analyzer

            # Dependencies
            pkg-config
            pdfium

            # Development
            git
            gnumake
          ];

          RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
          PDFIUM_DYNAMIC_LIB_PATH = pdfiumLibPath;
        };
      }
    );
}
