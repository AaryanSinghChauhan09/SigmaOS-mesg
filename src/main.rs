// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `mesg` port — faithful to util-linux mesg(1):
//! getopt_long("vVh") with permutation, tty detection, rpmatch y/n
//! handling, and the util-linux help/version/diagnostic texts.

use sigmaos_mesg::*;
use std::ffi::OsString;
use std::os::unix::io::FromRawFd;
use std::process::ExitCode;

struct LongOpt {
    name: &'static str,
    val: i32,
}

const HELP_OPT: i32 = 1001;
const VERSION_OPT: i32 = 1002;
const LONGOPTS: &[LongOpt] = &[
    LongOpt {
        name: "verbose",
        val: 'v' as i32,
    },
    LongOpt {
        name: "version",
        val: VERSION_OPT,
    },
    LongOpt {
        name: "help",
        val: HELP_OPT,
    },
];

fn prog() -> String {
    std::env::args()
        .next()
        .and_then(|a| {
            std::path::Path::new(&a)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "mesg".to_string())
}

fn usage() -> ! {
    print!(
        "\nUsage:\n {0} [options] [y | n]\n\n\
Control write access of other users to your terminal.\n\n\
Options:\n \
 -v, --verbose  explain what is being done\n \
 -h, --help     display this help\n \
 -V, --version  display version\n\n\
For more details see mesg(1).\n",
        prog()
    );
    std::process::exit(0);
}

fn opt_error(msg: &str) -> ! {
    eprintln!("{}: {msg}", prog());
    eprintln!("Try '{} --help' for more information.", prog());
    std::process::exit(1);
}

fn parse_args(args: &[OsString]) -> (bool, Vec<OsString>) {
    let mut verbose = false;
    let mut operands: Vec<OsString> = Vec::new();
    let mut i = 0;
    let mut end_opts = false;
    while i < args.len() {
        let arg = args[i].to_string_lossy().into_owned();
        if end_opts || !arg.starts_with('-') || arg == "-" {
            operands.push(args[i].clone());
            i += 1;
            continue;
        }
        if arg == "--" {
            end_opts = true;
            i += 1;
            continue;
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (name, has_eq) = match long.split_once('=') {
                Some((n, _)) => (n, true),
                None => (long, false),
            };
            let matches: Vec<&LongOpt> = LONGOPTS
                .iter()
                .filter(|lo| lo.name.starts_with(name))
                .collect();
            let lo = if matches.len() == 1 {
                matches[0]
            } else if matches.is_empty() {
                opt_error(&format!("unrecognized option '--{long}'"));
            } else if let Some(exact) = matches.iter().find(|lo| lo.name == name) {
                exact
            } else {
                let list = matches
                    .iter()
                    .map(|lo| format!("'--{}'", lo.name))
                    .collect::<Vec<_>>()
                    .join(" ");
                opt_error(&format!(
                    "option '--{long}' is ambiguous; possibilities: {list}"
                ));
            };
            if has_eq {
                opt_error(&format!("option '--{}' doesn't allow an argument", lo.name));
            }
            match lo.val {
                HELP_OPT => usage(),
                VERSION_OPT => {
                    println!("mesg (sigmaos) 0.1.0");
                    std::process::exit(0);
                }
                _ => verbose = true,
            }
            i += 1;
            continue;
        }
        for c in arg[1..].chars() {
            match c {
                'v' => verbose = true,
                'V' => {
                    println!("mesg (sigmaos) 0.1.0");
                    std::process::exit(0);
                }
                'h' => usage(),
                _ => opt_error(&format!("invalid option -- '{c}'")),
            }
        }
        i += 1;
    }
    (verbose, operands)
}

fn main() -> ExitCode {
    // setlocale(LC_ALL, "") so YESEXPR/NOEXPR reflect the user locale.
    unsafe {
        let empty = std::ffi::CString::new("").unwrap();
        libc::setlocale(libc::LC_ALL, empty.as_ptr());
    }

    let (verbose, operands) = parse_args(&std::env::args_os().skip(1).collect::<Vec<_>>());

    let fd = get_terminal_stdfd();
    if fd < 0 {
        if verbose {
            eprintln!("{}: no tty", prog());
        }
        return ExitCode::from(MESG_EXIT_FAILURE as u8);
    }

    let tty = terminal_tty_path(fd);
    // mesg.c only warns about the /proc fallback when verbose.
    if tty.starts_with("/proc/self/fd") && verbose {
        eprintln!(
            "{}: ttyname() failed, attempting to go around using: {}",
            prog(),
            tty
        );
    }

    if operands.is_empty() {
        let mode = match stat_mode(&tty) {
            Some(m) => m,
            None => {
                eprintln!(
                    "{}: stat of {} failed: {}",
                    prog(),
                    tty,
                    std::io::Error::last_os_error()
                );
                return ExitCode::from(MESG_EXIT_FAILURE as u8);
            }
        };
        if mode & (libc::S_IWGRP | libc::S_IWOTH) != 0 {
            println!("is y");
            return ExitCode::from(IS_ALLOWED as u8);
        }
        println!("is n");
        return ExitCode::from(IS_NOT_ALLOWED as u8);
    }

    let arg = operands[0].to_string_lossy().into_owned();

    // open(tty, O_RDONLY) then fstat/fchmod on that fd.
    let ctty = match std::ffi::CString::new(tty.as_str()) {
        Ok(c) => c,
        Err(_) => {
            eprintln!("{}: cannot open {}", prog(), tty);
            return ExitCode::from(MESG_EXIT_FAILURE as u8);
        }
    };
    let ofd = unsafe { libc::open(ctty.as_ptr(), libc::O_RDONLY) };
    if ofd < 0 {
        eprintln!(
            "{}: cannot open {}: {}",
            prog(),
            tty,
            std::io::Error::last_os_error()
        );
        return ExitCode::from(MESG_EXIT_FAILURE as u8);
    }
    // Safety: ofd is a valid fd we just opened; wrap without closing on drop
    // issues by using from_raw_fd and letting it close at scope end.
    let _file = unsafe { std::fs::File::from_raw_fd(ofd) };

    match rpmatch(&arg) {
        RPMATCH_YES => {
            if let Err(e) = set_mesg(ofd, true) {
                eprintln!("{}: change {} mode failed: {}", prog(), tty, e);
                return ExitCode::from(MESG_EXIT_FAILURE as u8);
            }
            if verbose {
                println!("write access to your terminal is allowed");
            }
            ExitCode::from(IS_ALLOWED as u8)
        }
        RPMATCH_NO => {
            if let Err(e) = set_mesg(ofd, false) {
                eprintln!("{}: change {} mode failed: {}", prog(), tty, e);
                return ExitCode::from(MESG_EXIT_FAILURE as u8);
            }
            if verbose {
                println!("write access to your terminal is denied");
            }
            ExitCode::from(IS_NOT_ALLOWED as u8)
        }
        _ => {
            eprintln!("{}: invalid argument: {}", prog(), arg);
            eprintln!("Try '{} --help' for more information.", prog());
            std::process::exit(1);
        }
    }
}
