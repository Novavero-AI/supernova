let
  nova-pkgs = builtins.fetchTarball {
    url = "https://github.com/Novavero-AI/nova-pkgs/archive/39a7917d6e6375f695c151f10edac6e43ddf748e.tar.gz";
    sha256 = "sha256-U82/RHZbE7A1T/GlP6fUYbAVDGhNL9B+Ag2o9uMlIes=";
  };
  pkgs = import nova-pkgs { };
in
pkgs.rustPlatform.buildRustPackage {
  pname = "supernova";
  version = "0.2.0";
  src = builtins.path {
    name = "supernova-source";
    path = ./.;
    filter = path: type: !(builtins.elem (baseNameOf path) [ "target" "result" ".git" ]);
  };
  cargoLock.lockFile = ./Cargo.lock;
  doCheck = true;
}
