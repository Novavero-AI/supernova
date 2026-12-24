let
  nova-pkgs = builtins.fetchTarball {
    url = "https://github.com/Novavero-AI/nova-pkgs/archive/b5ee639214d77340a71b54da4829fc18d5fe6ea4.tar.gz";
    sha256 = "sha256-LFMHPl4uf7ZZz2VrKwZaIp8Z8CtctrXKiZmH8taPLWM=";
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
