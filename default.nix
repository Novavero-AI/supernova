let
  nova-pkgs = builtins.fetchTarball {
    url = "https://github.com/Novavero-AI/nova-pkgs/archive/2d6517192bdfbc49eeda7af81ee29ed3982868c6.tar.gz";
    sha256 = "sha256-oNcIijlOTH2UYreAHQ6qZgLHqA2gJfUoSv8M+64ZgVs=";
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
