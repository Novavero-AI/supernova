let
  nova-pkgs = builtins.fetchTarball {
    url = "https://github.com/Novavero-AI/nova-pkgs/archive/ec3fc28d50828e79c44a0ce3b02eb8337ee2f72b.tar.gz";
    sha256 = "sha256-puTQD1nKRp7mKc3aYhf2pKgJvB6XFnPCZx4Ooa+RykU=";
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
  buildInputs = [ pkgs.zlib ];
  doCheck = true;
}
