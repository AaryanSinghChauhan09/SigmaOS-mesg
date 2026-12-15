// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-mesg core library — faithful port of util-linux mesg(1):
//! terminal fd detection, ttyname fallback via /proc/self/fd, and the
//! locale-aware rpmatch(3) yes/no matcher (YESEXPR/NOEXPR regexes).

use std::ffi::{CStr, CString};

pub const IS_ALLOWED: i32 = 0;
pub const IS_NOT_ALLOWED: i32 = 1;
pub const MESG_EXIT_FAILURE: i32 = 2;

pub const RPMATCH_YES: i32 = 1;
pub const RPMATCH_NO: i32 = 0;
pub const RPMATCH_INVALID: i32 = -1;
pub const RPMATCH_ERROR: i32 = -2;

/// get_terminal_stdfd: first of stdin/stdout/stderr that isatty, else -1.
pub fn get_terminal_stdfd() -> i32 {
    for fd in [0, 1, 2] {
        unsafe {
            if libc::isatty(fd) == 1 {
                return fd;
            }
        }
    }
    -1
}

/// ttyname(fd), falling back to "/proc/self/fd/<fd>" like mesg.c.
pub fn terminal_tty_path(fd: i32) -> String {
    unsafe {
        let p = libc::ttyname(fd);
        if !p.is_null() {
            return CStr::from_ptr(p).to_string_lossy().into_owned();
        }
    }
    format!("/proc/self/fd/{fd}")
}

/// rpmatch(3): match RESPONSE against the locale YESEXPR/NOEXPR regexes
/// (nl_langinfo + regcomp REG_EXTENDED + regexec), returning
/// RPMATCH_YES/NO/INVALID/ERROR.
pub fn rpmatch(response: &str) -> i32 {
    unsafe {
        let c = match CString::new(response) {
            Ok(c) => c,
            Err(_) => return RPMATCH_INVALID,
        };
        rpmatch_c(c.as_ptr())
    }
}

unsafe fn try_match(
    response: *const libc::c_char,
    tag: libc::nl_item,
    matched: i32,
    unmatched: i32,
) -> i32 {
    let pattern = libc::nl_langinfo(tag);
    if pattern.is_null() {
        return unmatched;
    }
    let mut re: libc::regex_t = std::mem::zeroed();
    let pc = CStr::from_ptr(pattern);
    let pat = match CString::new(pc.to_bytes()) {
        Ok(p) => p,
        Err(_) => return unmatched,
    };
    // glibc caches compiled patterns; we compile per call (cheap enough
    // for a single-argument tool and avoids global state).
    if libc::regcomp(&mut re, pat.as_ptr(), libc::REG_EXTENDED) != 0 {
        return RPMATCH_INVALID;
    }
    let rc = libc::regexec(&re, response, 0, std::ptr::null_mut(), 0);
    libc::regfree(&mut re);
    if rc == 0 {
        matched
    } else {
        unmatched
    }
}

unsafe fn rpmatch_c(response: *const libc::c_char) -> i32 {
    // glibc: `try(YESEXPR, 1, 0) ?: try(NOEXPR, 0, -1)` — `a ?: b`
    // yields a when nonzero (hit=1 or regcomp-fail=-1), else b.
    let yes = try_match(response, libc::YESEXPR, RPMATCH_YES, RPMATCH_NO);
    if yes != RPMATCH_NO {
        return yes;
    }
    try_match(response, libc::NOEXPR, RPMATCH_NO, RPMATCH_INVALID)
}

/// fchmod wrapper for the y/n mode change (this build uses
/// S_IWGRP | S_IWOTH — the non-USE_TTY_GROUP branch).
pub fn set_mesg(fd: i32, allow: bool) -> std::io::Result<()> {
    unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        if libc::fstat(fd, &mut st) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mode = st.st_mode;
        let new_mode = if allow {
            mode | libc::S_IWGRP | libc::S_IWOTH
        } else {
            mode & !(libc::S_IWGRP | libc::S_IWOTH)
        };
        if libc::fchmod(fd, new_mode) != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

/// stat the tty path; returns st_mode or None.
pub fn stat_mode(path: &str) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).ok().map(|m| m.mode())
}
