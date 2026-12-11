# supernova

A small terminal animation in Rust, for showing nova-nix build a Rust program
natively on Windows. Tag `v1` is a one-line animation that uses the standard
library only; `v2` runs full screen with crossterm. `default.nix` builds it
with nova-pkgs' `rustPlatform.buildRustPackage`, at the nova-pkgs commit it
pins.

Build `v2` with nova-nix 0.13 or later on Windows, with nothing else installed:

```powershell
nova-nix build --expr 'import (builtins.fetchTarball "https://github.com/Novavero-AI/supernova/archive/v2.tar.gz")'
.\result\bin\supernova
```

From a clone, `nova-nix build .` builds the checkout. nova-nix 0.12 needs the
cache named: `--substituter https://cache.novavero.ai --trusted-key
cache.novavero.ai-1:9gQ7tLWMM+2tdC9H5sKMJltDIPfD7X2GWlZe8Aa8hHQ=`.
In `v2`, any key skips to the end, space plays it again, and q quits.

## License

MIT, see [LICENSE](LICENSE).
