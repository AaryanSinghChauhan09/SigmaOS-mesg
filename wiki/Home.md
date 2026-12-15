# SigmaOS-mesg

`SigmaOS-mesg` is a byte-faithful Rust port of the `mesg(1)` command from
util-linux: it controls write access of other users to your terminal.

## What it does

`mesg [options] [y | n]` — with no argument, prints `is y` or `is n`
depending on the terminal's group/other write bits; with `y` or `n`,
changes the mode via `fchmod` on the tty.

Supported surface:

- **Terminal detection** — first of stdin/stdout/stderr that `isatty`,
  `ttyname()` with `/proc/self/fd/<fd>` fallback (util-linux
  `get_terminal_stdfd`/`ttyutils` semantics).
- **Query mode** — `stat` the tty; `is y` when `S_IWGRP|S_IWOTH` set,
  else `is n`; exit codes 0/1.
- **Set mode** — `fchmod` adds or clears `S_IWGRP|S_IWOTH` on an
  `O_RDONLY` fd of the tty; `-v/--verbose` explains the action.
- **rpmatch(3)** — locale-aware yes/no matching via `nl_langinfo`
  `YESEXPR`/`NOEXPR` + `regcomp(REG_EXTENDED)`/`regexec`; invalid
  arguments produce `invalid argument: <arg>` + try-help, exit 1.
- **Options** — `-v/--verbose`, `-h/--help`, `-V/--version`;
  getopt_long with unique-prefix abbreviation and permutation.

## Build & test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## See Also

- [SigmaOS-who](https://github.com/AaryanSinghChauhan09/SigmaOS-who) —
  sibling terminal/session reporter
- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet
  connector and registry
