let
  nova-pkgs = builtins.fetchTarball {
    url = "https://github.com/Novavero-AI/nova-pkgs/archive/60093c368431388ca96a4a7c6316f6cb35284da1.tar.gz";
    sha256 = "sha256-7xStumcZ29Y+9qokDlH5JQR57pokIejMDBnDfB+BHRY=";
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
