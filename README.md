# supernova

A small terminal animation in Rust, for showing
[nova-nix](https://github.com/Novavero-AI/nova-nix) build a Rust program natively
on Windows. Tag `v1` is a one-line animation that uses the standard library only;
`v2` runs full screen with crossterm. `default.nix` builds it with
[nova-pkgs](https://github.com/Novavero-AI/nova-pkgs)'
`rustPlatform.buildRustPackage`, at the nova-pkgs commit it pins.

Build `v2` with nova-nix 0.13 or later on Windows, with nothing else installed:

```powershell
nova-nix build --expr 'import (builtins.fetchTarball "https://github.com/Novavero-AI/supernova/archive/v2.tar.gz")'
.\result\bin\supernova
```

From a clone, `nova-nix build .` builds the checkout, with nova-nix 0.16 or
later. In `v2`, q or Esc quits and any other key skips to the end, where space or
Enter plays it again.

## License

MIT, see [LICENSE](LICENSE).
