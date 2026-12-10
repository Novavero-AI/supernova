let
  nova-pkgs = builtins.fetchTarball {
    url = "https://github.com/Novavero-AI/nova-pkgs/archive/0ed2c6e7e1fefb022618ecd8bc21c23dd2275e08.tar.gz";
    sha256 = "sha256-B949ZQra9EqY2izZCHynrFNiBs3d9J3QvTm7MUir84Q=";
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
}
