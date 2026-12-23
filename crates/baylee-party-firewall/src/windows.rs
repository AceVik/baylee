//! Windows: `netsh`, once to look and once, elevated, to change.

use crate::{Rule, Unchanged};
use baylee_party_wire::limits::PORT;
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
use std::os::windows::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError, WAIT_OBJECT_0};
use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, GetExitCodeProcess, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

/// How long `netsh` may take once it runs. The player's own time to answer is
/// before that and has no limit.
const PATIENCE: u32 = 30_000;

/// The rule's name, with the port: a rule for another port is not this one.
fn name() -> String {
    format!("name=\"Baylee LAN party (TCP {PORT})\"")
}

/// `netsh` out of the system's own folder, asked of the system and not of the
/// environment, which anybody who starts us can set.
fn netsh() -> Option<PathBuf> {
    let mut folder = [0_u16; 260];
    // SAFETY: the pointer and the length are those of `folder`, which outlives
    // the call.
    let length = unsafe { GetSystemDirectoryW(folder.as_mut_ptr(), 260) };
    let folder = folder.get(..usize::try_from(length).ok()?)?;
    (!folder.is_empty()).then(|| PathBuf::from(OsString::from_wide(folder)).join("netsh.exe"))
}

pub(crate) fn rule() -> Rule {
    let shown = netsh().and_then(|netsh| {
        Command::new(netsh)
            .raw_arg(format!("advfirewall firewall show rule {}", name()))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .ok()
    });
    // Its words are in the player's language; its exit code is not.
    if shown.is_some_and(|status| status.success()) {
        Rule::Present
    } else {
        Rule::Missing
    }
}

pub(crate) fn allow() -> Result<(), Unchanged> {
    if rule() == Rule::Present {
        return Ok(());
    }
    elevated(format!(
        "advfirewall firewall add rule {} dir=in action=allow protocol=TCP localport={PORT} \
         remoteip=localsubnet profile=private",
        name()
    ))?;
    confirmed(Rule::Present)
}

pub(crate) fn forget() -> Result<(), Unchanged> {
    if rule() == Rule::Missing {
        return Ok(());
    }
    elevated(format!("advfirewall firewall delete rule {}", name()))?;
    confirmed(Rule::Missing)
}

fn confirmed(wanted: Rule) -> Result<(), Unchanged> {
    if rule() == wanted {
        Ok(())
    } else {
        Err(Unchanged::Failed)
    }
}

/// Runs `netsh` as an administrator, on a thread of its own: the shell needs COM,
/// and how the caller's thread uses COM is the caller's business.
fn elevated(words: String) -> Result<(), Unchanged> {
    let netsh = netsh().ok_or(Unchanged::Failed)?;
    std::thread::spawn(move || run(netsh.as_os_str().encode_wide().collect(), &words))
        .join()
        .unwrap_or(Err(Unchanged::Failed))
}

fn run(mut program: Vec<u16>, words: &str) -> Result<(), Unchanged> {
    program.push(0);
    let words: Vec<u16> = words.encode_utf16().chain([0]).collect();
    let verb: Vec<u16> = "runas".encode_utf16().chain([0]).collect();
    // SAFETY: a new thread that has not used COM; a success is paired with
    // `CoUninitialize` below, on this same thread.
    let com = unsafe {
        CoInitializeEx(
            std::ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        )
    };
    let mut asked = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // Waits until the program is started, and gives its handle.
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: verb.as_ptr(),
        lpFile: program.as_ptr(),
        lpParameters: words.as_ptr(),
        nShow: SW_HIDE,
        ..SHELLEXECUTEINFOW::default()
    };
    // SAFETY: the structure has its size, and its three strings end in a zero
    // and live until after the call; everything else is null.
    let started = unsafe { ShellExecuteExW(&raw mut asked) } != 0;
    let result = if started && !asked.hProcess.is_null() {
        let mut code = 1;
        // SAFETY: the handle is ours by SEE_MASK_NOCLOSEPROCESS, open, and closed
        // exactly once, here; `code` outlives the call.
        unsafe {
            let ended = WaitForSingleObject(asked.hProcess, PATIENCE) == WAIT_OBJECT_0
                && GetExitCodeProcess(asked.hProcess, &raw mut code) != 0;
            CloseHandle(asked.hProcess);
            if ended && code == 0 {
                Ok(())
            } else {
                Err(Unchanged::Failed)
            }
        }
    // SAFETY: reads this thread's last error, right after the call that set it.
    } else if !started && unsafe { GetLastError() } == ERROR_CANCELLED {
        Err(Unchanged::Refused)
    } else {
        Err(Unchanged::Failed)
    };
    if com >= 0 {
        // SAFETY: pairs the successful initialisation above.
        unsafe { CoUninitialize() };
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looking changes nothing and asks nobody. Changing does, so that is tried
    /// by hand (`docs/lan-party.md`).
    #[test]
    fn the_system_s_own_program_is_found_and_answers() {
        assert!(netsh().unwrap().is_file());
        let _ = rule();
        let missing = Command::new(netsh().unwrap())
            .raw_arg("advfirewall firewall show rule name=\"Baylee no such rule\"")
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(!missing.success());
    }
}
