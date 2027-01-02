//! A container of its own for the process that reads files.
//!
//! What a process may do here hangs on what it was started with, and next to
//! nothing of that can be given away later. So the client prepares it (see
//! [`start`]), and the process only looks whether that is really so before it
//! trusts a decoder of the system's with somebody else's file.
//!
//! | What holds it in | What it takes away |
//! | --- | --- |
//! | A container without a single permission (`AppContainer`) | files and settings of the player's, every connection, other processes, devices |
//! | Only the handles in a list | whatever else the client had open |
//! | A job for one process, which ends with the client | further programs, clipboard, desktop, other programs' windows, all the memory there is |
//! | A desktop that no screen shows | windows somebody could see |
//! | Rules the system keeps for it | programs as children, foreign code beside its own, libraries from elsewhere |
//!
//! The container is the one that the system's own apps run in, games and
//! players among them, so the drivers of graphics cards know it: it may read
//! what belongs to the system, and talk to the card.
#![allow(unsafe_code)]

mod desk;
mod start;
#[cfg(test)]
mod tests;

use std::{
    fs::File,
    io::{self, Seek},
    mem::{ManuallyDrop, size_of},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::Path,
    ptr::null_mut,
};

use windows_sys::Win32::{
    Foundation::HANDLE,
    Security::{
        GetTokenInformation, TOKEN_GROUPS, TOKEN_INFORMATION_CLASS, TOKEN_QUERY, TokenCapabilities,
        TokenIsAppContainer,
    },
    System::{
        Diagnostics::Debug::{
            SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX, SetErrorMode,
        },
        JobObjects::{
            JOBOBJECT_BASIC_UI_RESTRICTIONS, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOBOBJECTINFOCLASS, JobObjectBasicUIRestrictions, JobObjectExtendedLimitInformation,
            QueryInformationJobObject,
        },
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
};

pub(in crate::apart) use start::Start;

/// No name of a file begins with this one: what follows is the number under
/// which the process was handed the file.
const HANDED: char = '?';

/// Whether this process was started in there.
pub(super) fn close(own: Option<&Path>) -> Option<()> {
    // SAFETY: takes a number. Nobody is asked anything when this one fails.
    unsafe {
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
    }
    // A file it was not handed is one it cannot open.
    if let Some(own) = own {
        handed(own)?.ok()?;
    }
    (contained()? && held()? && desk::apart()?).then_some(())
}

/// The file that was handed over under this name, if it is one of those, from
/// its start. Everybody who asks gets the same one: who reads it beside
/// somebody else says from where each time.
pub(crate) fn handed(name: &Path) -> Option<io::Result<File>> {
    let number: usize = name.to_str()?.strip_prefix(HANDED)?.parse().ok()?;
    // SAFETY: a number that only the client gives, for a file it has opened
    // for this process and that stays open as long as it runs: it is not
    // closed here.
    let file = ManuallyDrop::new(unsafe {
        File::from_raw_handle(std::ptr::without_provenance_mut(number))
    });
    Some(file.try_clone().and_then(|mut file| {
        file.rewind()?;
        Ok(file)
    }))
}

/// In a container that may do nothing beyond what every container may.
fn contained() -> Option<bool> {
    let mut token: HANDLE = null_mut();
    // SAFETY: this process, and a place of ours for a handle that is ours.
    let token = unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) == 0 {
            return None;
        }
        OwnedHandle::from_raw_handle(token)
    };
    let mut inside = 0u32;
    about(&token, TokenIsAppContainer, &mut inside)?;
    // One with any does not fit in here, and is an error.
    let mut can = TOKEN_GROUPS::default();
    about(&token, TokenCapabilities, &mut can)?;
    Some(inside == 1 && can.GroupCount == 0)
}

fn about<T>(token: &OwnedHandle, what: TOKEN_INFORMATION_CLASS, into: &mut T) -> Option<()> {
    let (size, mut needed) = (size_of::<T>() as u32, 0);
    // SAFETY: a live handle, and a place as large as it is said to be for what
    // this question is answered with, see the two calls above.
    let told = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            what,
            std::ptr::from_mut(into).cast(),
            size,
            &raw mut needed,
        )
    };
    (told != 0).then_some(())
}

/// In the job that was made for it, and alone there.
fn held() -> Option<bool> {
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    job(JobObjectExtendedLimitInformation, &mut limits)?;
    let mut surface = JOBOBJECT_BASIC_UI_RESTRICTIONS::default();
    job(JobObjectBasicUIRestrictions, &mut surface)?;
    let memory = limits.ProcessMemoryLimit;
    let limits = limits.BasicLimitInformation;
    Some(
        memory <= start::MEMORY
            && limits.LimitFlags & start::LIMITS == start::LIMITS
            && limits.ActiveProcessLimit == 1
            && surface.UIRestrictionsClass & start::SURFACE == start::SURFACE,
    )
}

fn job<T>(what: JOBOBJECTINFOCLASS, into: &mut T) -> Option<()> {
    // SAFETY: no job is named, so it is that of this process, and a place as
    // large as it is said to be for what this question is answered with.
    let told = unsafe {
        QueryInformationJobObject(
            null_mut(),
            what,
            std::ptr::from_mut(into).cast(),
            size_of::<T>() as u32,
            null_mut(),
        )
    };
    (told != 0).then_some(())
}
