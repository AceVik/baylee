//! A desktop that no screen shows.
//!
//! Drivers may want a window to talk through. Whoever takes one over could
//! also draw what looks like a question of the system's, or look for other
//! programs' windows. So the process gets a desktop that has nothing on it but
//! what it makes itself, and that it can neither leave nor bring to the front.

use std::{
    ffi::OsString,
    io,
    mem::size_of,
    os::windows::ffi::OsStringExt,
    ptr::{null, null_mut},
    sync::OnceLock,
};

use windows_sys::{
    Win32::{
        Foundation::{GENERIC_ALL, LocalFree},
        Security::{
            Authorization::{
                ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
            },
            SECURITY_ATTRIBUTES,
        },
        System::{
            StationsAndDesktops::{
                CreateDesktopExW, GetThreadDesktop, GetUserObjectInformationW, UOI_NAME,
            },
            Threading::GetCurrentThreadId,
        },
    },
    core::w,
};

/// What its name begins with. The client's number follows.
const NAME: &str = "Baylee.Helper";
/// Kilobytes for what is on it. Without a number it takes as much as the
/// desktop with all of the player's programs.
const ROOM: u32 = 512;

/// Its name, with a zero at the end. Made when it is first needed, and gone
/// with this process.
pub(super) fn name() -> io::Result<&'static [u16]> {
    static MADE: OnceLock<Vec<u16>> = OnceLock::new();
    if let Some(made) = MADE.get() {
        return Ok(made);
    }
    let name = format!("{NAME}.{}", std::process::id());
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    make(&name)?;
    Ok(MADE.get_or_init(|| name))
}

fn make(name: &[u16]) -> io::Result<()> {
    // The client and the system may do everything with it. Whoever is in a
    // container may look at it, and make and use windows on it, but not show
    // it (0x100) or listen in (0x38). Nobody has too few rights to write to it.
    let rules = w!("D:P(A;;GA;;;OW)(A;;GA;;;SY)(A;;GA;;;BA)(A;;0x200C7;;;AC)S:(ML;;NW;;;LW)");
    let mut made = null_mut();
    // SAFETY: a text that ends, and a place of ours for what is then ours.
    let told = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            rules,
            SDDL_REVISION_1,
            &raw mut made,
            null_mut(),
        )
    };
    if told == 0 {
        return Err(io::Error::last_os_error());
    }
    let rules = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: made,
        bInheritHandle: 0,
    };
    // SAFETY: a name that ends, and rules that are there until the next line.
    // The desktop stays open as long as this process is there.
    let desk = unsafe {
        CreateDesktopExW(
            name.as_ptr(),
            null(),
            null(),
            0,
            GENERIC_ALL,
            &raw const rules,
            ROOM,
            null(),
        )
    };
    let failed = desk.is_null().then(io::Error::last_os_error);
    // SAFETY: the system made it for us, and it is not used again.
    unsafe { LocalFree(made) };
    failed.map_or(Ok(()), Err)
}

/// Whether this process is on one.
pub(super) fn apart() -> Option<bool> {
    let (mut name, mut needed) = ([0u16; 64], 0);
    // SAFETY: the desktop of this thread, which is not closed, and a place as
    // large as it is said to be.
    let told = unsafe {
        GetUserObjectInformationW(
            GetThreadDesktop(GetCurrentThreadId()),
            UOI_NAME,
            name.as_mut_ptr().cast(),
            size_of_val(&name) as u32,
            &raw mut needed,
        )
    };
    let name = OsString::from_wide(&name);
    (told != 0).then(|| name.to_string_lossy().starts_with(NAME))
}
