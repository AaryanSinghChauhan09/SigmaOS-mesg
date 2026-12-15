// SPDX-License-Identifier: GPL-3.0-or-later
//! AAA integration tests for SigmaOS-mesg.

use sigmaos_mesg::*;
use std::process::Command;

fn mesg(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_mesg"))
        .args(args)
        .output()
        .expect("spawn mesg")
}

#[test]
fn test_no_tty_fails() {
    // Test harness has no tty on any std stream.
    let out = mesg(&[]);
    assert_eq!(out.status.code(), Some(MESG_EXIT_FAILURE));
    assert!(out.stdout.is_empty());
}

#[test]
fn test_no_tty_verbose_warns() {
    let out = mesg(&["-v"]);
    assert_eq!(out.status.code(), Some(MESG_EXIT_FAILURE));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("no tty"));
}

#[test]
fn test_help() {
    let out = mesg(&["--help"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Control write access of other users to your terminal."));
    assert!(stdout.contains("-v, --verbose"));
}

#[test]
fn test_version() {
    let out = mesg(&["--version"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("mesg"));
}

#[test]
fn test_invalid_option() {
    let out = mesg(&["-z"]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("invalid option"));
}

#[test]
fn test_rpmatch_locale_yesno() {
    // en_IN locale YESEXPR is "^[+1yY]", NOEXPR "^[-0nN]" — prefix regexes.
    assert_eq!(rpmatch("y"), RPMATCH_YES);
    assert_eq!(rpmatch("yes"), RPMATCH_YES);
    assert_eq!(rpmatch("Y"), RPMATCH_YES);
    assert_eq!(rpmatch("yx"), RPMATCH_YES);
    assert_eq!(rpmatch("n"), RPMATCH_NO);
    assert_eq!(rpmatch("no"), RPMATCH_NO);
    assert_eq!(rpmatch("bogus"), RPMATCH_INVALID);
    assert_eq!(rpmatch(""), RPMATCH_INVALID);
}

#[test]
fn test_get_terminal_stdfd_returns_valid_or_minus_one() {
    // Environment-dependent: any of -1 (none) or a std fd number is valid.
    let fd = get_terminal_stdfd();
    assert!(fd == -1 || (0..=2).contains(&fd));
}
