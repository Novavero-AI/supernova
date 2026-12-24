let
  nova-pkgs = builtins.fetchTarball {
    url = "https://github.com/Novavero-AI/nova-pkgs/archive/93ee2ff6ce4916dff265a7ed22153eac5f4e7d51.tar.gz";
    sha256 = "sha256-/8Rv+XMkuTxfTpr7gopUYu7yx1rxUO2eXQ4jIVqP0l4=";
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
