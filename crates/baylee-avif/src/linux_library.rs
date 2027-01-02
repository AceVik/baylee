//! The distribution's own `libavcodec`, for decoding here and encoding in
//! `baylee-video`, and its `libavfilter`, which reads whole files there, as
//! well as the libraries a graphics card's driver brings.
//!
//! Only a library that root installed is loaded, by its full path: nobody who
//! can write less than the system can put code into the client this way.
#![allow(unsafe_code)]

use std::{
    ffi::{CStr, CString, c_void},
    os::unix::fs::MetadataExt,
    path::Path,
    ptr::NonNull,
};

/// A loaded library, which brings along those it is made of: `libavutil` and,
/// with `libavfilter`, all the others. It stays loaded until the process ends.
pub struct Library {
    handle: NonNull<c_void>,
    major: u32,
}

impl Library {
    /// The first of these major versions of `libavcodec` the system has.
    pub fn avcodec(majors: &[u32]) -> Option<Self> {
        Self::system("avcodec", majors)
    }

    /// The same of `libavfilter`.
    pub fn avfilter(majors: &[u32]) -> Option<Self> {
        Self::system("avfilter", majors)
    }

    /// A library of the graphics card's driver.
    pub fn driver(name: &str, major: u32) -> Option<Self> {
        Self::system(name, &[major])
    }

    /// None where the surroundings name other places for libraries: who sets
    /// those could have the hardware's driver replaced.
    fn system(name: &str, majors: &[u32]) -> Option<Self> {
        if ["LD_LIBRARY_PATH", "LD_PRELOAD", "LIBVA_DRIVERS_PATH"]
            .iter()
            .any(|k| std::env::var_os(k).is_some_and(|s| !s.is_empty()))
            || std::env::var_os("LIBVA_DRIVER_NAME").is_some_and(|name| {
                name.as_encoded_bytes()
                    .iter()
                    .any(|b| !b.is_ascii_alphanumeric() && !matches!(b, b'_' | b'-'))
            })
        {
            return None;
        }
        majors.iter().find_map(|&major| {
            [
                #[cfg(target_arch = "x86_64")]
                "/usr/lib/x86_64-linux-gnu",
                #[cfg(target_arch = "aarch64")]
                "/usr/lib/aarch64-linux-gnu",
                "/usr/lib64",
                "/usr/lib",
            ]
            .iter()
            .find_map(|folder| {
                let path = Path::new(folder).join(format!("lib{name}.so.{major}"));
                let path = installed(&path)?;
                // SAFETY: a checked, fixed, NUL-terminated path of the
                // system's. No bare name, current folder or foreign path.
                let handle =
                    unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_LOCAL | libc::RTLD_NOW) };
                Some(Self {
                    handle: NonNull::new(handle)?,
                    major,
                })
            })
        })
    }

    /// Its major version.
    pub fn major(&self) -> u32 {
        self.major
    }

    /// Where a function of its, or of one it brought along, lies.
    pub fn symbol(&self, name: &CStr) -> Option<NonNull<c_void>> {
        // SAFETY: the handle is never closed, and the name ends with a zero.
        NonNull::new(unsafe { libc::dlsym(self.handle.as_ptr(), name.as_ptr()) })
    }
}

/// Where a path really leads, if only root can write anywhere on the way.
fn installed(path: &Path) -> Option<CString> {
    let path = path.canonicalize().ok()?;
    for ancestor in path.ancestors() {
        let metadata = ancestor.metadata().ok()?;
        if metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
            return None;
        }
    }
    CString::new(path.as_os_str().as_encoded_bytes()).ok()
}
