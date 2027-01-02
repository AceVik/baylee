//! Tells when the kernel makes or removes a camera's file.

use std::{
    ffi::c_int,
    fs::File,
    io::Read,
    os::fd::FromRawFd,
    time::{Duration, Instant},
};

/// The names of a camera come a little after its file, and its file a little
/// before its rights.
const SETTLES: Duration = Duration::from_secs(1);

pub(crate) struct Watch {
    /// None where the system gives no watch: then nothing ever changes.
    events: Option<File>,
    again: Option<Instant>,
}

impl Watch {
    pub(crate) fn new() -> Self {
        Self::of(c"/dev")
    }

    fn of(folder: &std::ffi::CStr) -> Self {
        // SAFETY: takes flags and answers with a new file or -1.
        let file = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        let events = (file >= 0).then(|| {
            // SAFETY: a file of ours that nobody else has.
            unsafe { File::from_raw_fd(file) }
        });
        let what = libc::IN_CREATE | libc::IN_DELETE | libc::IN_ATTRIB;
        let events = events.filter(|_| {
            // SAFETY: an open file, and a path that ends with a zero.
            unsafe { libc::inotify_add_watch(file, folder.as_ptr(), what) >= 0 }
        });
        Self {
            events,
            again: None,
        }
    }

    pub(crate) fn changed(&mut self) -> bool {
        let mut came = false;
        let mut bytes = [0; 4096];
        while let Some(events) = &mut self.events
            && let Ok(len @ 1..) = events.read(&mut bytes)
        {
            came |= cameras(&bytes[..len]);
        }
        let now = Instant::now();
        if came {
            self.again = Some(now + SETTLES);
        } else if self.again.is_some_and(|again| now >= again) {
            self.again = None;
            came = true;
        }
        came
    }
}

/// Whether one of these events is about a camera's file.
fn cameras(mut events: &[u8]) -> bool {
    // `inotify_event`: 16 bytes, the last four the length of the name behind.
    const HEAD: usize = size_of::<[c_int; 4]>();
    while let Some((head, rest)) = events.split_at_checked(HEAD) {
        let len = u32::from_ne_bytes([head[12], head[13], head[14], head[15]]) as usize;
        let Some((name, rest)) = rest.split_at_checked(len) else {
            break;
        };
        if name.starts_with(b"video") {
            return true;
        }
        events = rest;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_camera_that_comes_or_goes_is_told_twice() {
        let folder = std::env::temp_dir().join(format!("baylee-camera-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = std::ffi::CString::new(folder.to_str().unwrap()).unwrap();
        let mut watch = Watch::of(&path);
        assert!(!watch.changed());
        std::fs::write(folder.join("ttyUSB0"), "").unwrap();
        assert!(!watch.changed());
        std::fs::write(folder.join("video7"), "").unwrap();
        assert!(watch.changed());
        assert!(!watch.changed());
        // Once more when its names are there too.
        watch.again = Some(Instant::now());
        assert!(watch.changed());
        assert!(!watch.changed());
        std::fs::remove_file(folder.join("video7")).unwrap();
        assert!(watch.changed());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_folder_that_is_not_there_changes_nothing() {
        assert!(!Watch::of(c"/nowhere/at/all").changed());
    }

    #[test]
    fn a_cut_event_is_not_read_beyond_its_end() {
        let mut event = [0; 32];
        event[12] = 200;
        assert!(!cameras(&event));
        event[12] = 16;
        event[16..21].copy_from_slice(b"video");
        assert!(cameras(&event));
        assert!(!cameras(&event[..30]));
    }
}
