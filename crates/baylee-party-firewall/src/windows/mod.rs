//! Windows: the firewall's list, the networks, and `netsh`, elevated, to change it.

mod networks;

use crate::{Ran, System};
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS,
    GetLastError, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows_sys::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, REG_SZ, RRF_RT_REG_DWORD, RegCloseKey,
    RegEnumValueW, RegGetValueW, RegOpenKeyExW,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

/// Windows asks.
pub const ASKS: bool = true;

/// How long `netsh` may take once it runs. The player's own time to answer is
/// before that and has no limit.
const PATIENCE: u32 = 30_000;

/// The system's own folder, asked of the system and not of the environment, which
/// anybody who starts us can set.
fn system_folder() -> Option<PathBuf> {
    let mut folder = [0_u16; 260];
    // SAFETY: the pointer and the length are those of `folder`, which outlives
    // the call.
    let length = unsafe { GetSystemDirectoryW(folder.as_mut_ptr(), 260) };
    let folder = folder.get(..usize::try_from(length).ok()?)?;
    (!folder.is_empty()).then(|| PathBuf::from(OsString::from_wide(folder)))
}

/// `netsh` in it.
fn netsh(folder: &Path) -> PathBuf {
    folder.join("netsh.exe")
}

/// Where the firewall keeps its rules. Everybody may read it.
const RULES: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules";

/// The longest rule that is read, in UTF-16 units. Windows makes them some
/// hundred long; whoever makes a longer one is not asking about us.
const LONGEST: usize = 16 * 1024;

/// The firewall's rules, one a line. `None`: the list could not be opened.
fn rules() -> Option<Vec<String>> {
    let path: Vec<u16> = RULES.encode_utf16().chain([0]).collect();
    let mut key = std::ptr::null_mut();
    // SAFETY: the path ends in a zero and outlives the call, and `key` is where
    // the handle goes.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            path.as_ptr(),
            0,
            KEY_READ | KEY_WOW64_64KEY,
            &raw mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return None;
    }
    let mut all = Vec::new();
    let mut name = vec![0_u16; LONGEST];
    let mut data = vec![0_u16; LONGEST];
    for at in 0.. {
        let mut name_length = LONGEST as u32;
        let mut length = size_of_val(&data[..]) as u32;
        let mut kind = 0;
        // SAFETY: `key` is open. Both lengths are those of the buffers they stand
        // beside, the first in units and the second in bytes, and everything
        // outlives the call.
        let read = unsafe {
            RegEnumValueW(
                key,
                at,
                name.as_mut_ptr(),
                &raw mut name_length,
                std::ptr::null(),
                &raw mut kind,
                data.as_mut_ptr().cast(),
                &raw mut length,
            )
        };
        match read {
            ERROR_SUCCESS if kind == REG_SZ => {
                let units = data.get(..length as usize / 2).unwrap_or_default();
                let line = String::from_utf16_lossy(units);
                all.push(line.trim_end_matches('\0').to_owned());
            }
            ERROR_SUCCESS | ERROR_MORE_DATA => {}
            _ => break,
        }
    }
    // SAFETY: opened above, and closed exactly once.
    unsafe { RegCloseKey(key) };
    Some(all)
}

/// Where Windows keeps "Block all incoming connections" for private networks, which it
/// calls standard there.
const PRIVATE: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\StandardProfile";
const SHUT: &str = "DoNotAllowExceptions";

/// A number out of the registry, or `None` where there is none.
fn number(path: &str, name: &str) -> Option<u32> {
    let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let mut value = 0_u32;
    let mut length = size_of::<u32>() as u32;
    // SAFETY: both strings end in a zero. `value` has the four bytes that `length` says
    // and that the one allowed kind has. Everything outlives the call.
    let read = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            path.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut value).cast(),
            &raw mut length,
        )
    };
    (read == ERROR_SUCCESS).then_some(value)
}

const _: () = assert!(crate::CANCELLED == ERROR_CANCELLED);

#[derive(Debug)]
struct Windows;

#[allow(clippy::unnecessary_wraps)] // the same shape as elsewhere
pub(crate) fn system() -> Option<Arc<dyn System>> {
    Some(Arc::new(Windows))
}

impl System for Windows {
    fn rules(&self) -> Option<Vec<String>> {
        rules()
    }

    fn shut(&self) -> bool {
        number(PRIVATE, SHUT).is_some_and(|value| value != 0)
    }

    fn networks(&self) -> Option<Vec<(std::net::Ipv4Addr, bool)>> {
        networks::all()
    }

    fn netsh(&self, words: &str) -> Ran {
        elevated(words.to_owned())
    }
}

/// Runs `netsh` as an administrator, on a thread of its own: the shell needs COM,
/// and how the caller's thread uses COM is the caller's business.
fn elevated(words: String) -> Ran {
    let Some(folder) = system_folder() else {
        return Ran::Never(ERROR_FILE_NOT_FOUND);
    };
    std::thread::spawn(move || run(&netsh(&folder), &folder, &words))
        .join()
        .unwrap_or(Ran::Late)
}

/// Runs it in this folder: ours may be one that others can write to, and an
/// administrator's program looks for what it needs where it runs.
fn run(program: &Path, folder: &Path, words: &str) -> Ran {
    let path = |path: &Path| -> Vec<u16> { path.as_os_str().encode_wide().chain([0]).collect() };
    let (program, folder) = (path(program), path(folder));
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
        lpDirectory: folder.as_ptr(),
        nShow: SW_HIDE,
        ..SHELLEXECUTEINFOW::default()
    };
    // SAFETY: the structure has its size, and its four strings end in a zero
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
            if ended { Ran::Ended(code) } else { Ran::Late }
        }
    } else if started {
        // No handle to wait for, so nobody knows what came of it.
        Ran::Late
    } else {
        // SAFETY: reads this thread's last error, right after the call that set it.
        Ran::Never(unsafe { GetLastError() })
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
    use crate::{Firewall, Rule};

    /// Looking changes nothing and asks nobody. Changing does, so what comes of a
    /// question is tested with played answers (`tests.rs`) and once by hand
    /// (`docs/play/lan-party.md`).
    #[test]
    fn the_system_s_own_program_and_the_firewall_s_list_are_found() {
        assert!(netsh(&system_folder().unwrap()).is_file());
        // Every Windows has some hundred, all for one direction or the other.
        let rules = rules().unwrap();
        assert!(rules.iter().any(|rule| rule.contains("|Dir=In|")));
        // It is there on every Windows, on or off.
        assert!(number(PRIVATE, "EnableFirewall").is_some());
        let firewall = Firewall::of(std::env::current_exe().unwrap());
        assert!(!firewall.allowed());
        let rule = firewall.rule(None);
        assert!(!matches!(rule, Rule::NotNeeded | Rule::Present));
        println!("{:?}: {rule:?}", networks::all());
    }
}
