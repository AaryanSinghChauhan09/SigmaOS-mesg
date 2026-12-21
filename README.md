# SigmaOS-mesg

`mesg(1)`-compatible terminal write-access control — report or toggle
whether other users may write to your terminal (`mesg y|n`).

- **Category:** Base / POSIX tools
- **Language:** Rust

## CLI

```
mesg [options] [y | n]

Options:
 -v, --verbose   explain what is being done
 -h, --help      display this help
 -V, --version   display version
```

With no argument, `mesg` reports the current state. `y`/`n` sets
write access (requires appropriate tty permissions; errors propagate
from the tty ioctls).

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-wall](https://github.com/AaryanSinghChauhan09/SigmaOS-wall) — broadcast messages to users
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
