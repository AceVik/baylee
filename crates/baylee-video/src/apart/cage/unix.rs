//! What comes along into a new process unasked.
// Two calls with plain numbers.
#![allow(unsafe_code)]

use std::ffi::c_int;

/// Closes everything but the three pipes that is not marked as the process's
/// own. Called before anything else, while nobody uses such a number.
pub(super) fn leave() {
    let Ok(open) = std::fs::read_dir("/dev/fd") else {
        return;
    };
    let open: Vec<c_int> = open
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .filter(|number| *number > libc::STDERR_FILENO)
        .collect();
    for number in open {
        // SAFETY: neither call has a pointer, and one about a number that is
        // not in use any more only fails. Files of this process close with a
        // new program, so nothing that owns one of these is left without it.
        unsafe {
            let marks = libc::fcntl(number, libc::F_GETFD);
            if marks >= 0 && marks & libc::FD_CLOEXEC == 0 {
                libc::close(number);
            }
        }
    }
}
