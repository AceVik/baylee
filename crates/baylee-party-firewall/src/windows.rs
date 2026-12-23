//! Windows: the firewall's list to look at, and `netsh`, elevated, to change it.

use crate::list::{self, Found, Ours};
use crate::{Rule, Unchanged};
use baylee_party_wire::limits::PORT;
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_CANCELLED, ERROR_MORE_DATA, ERROR_SUCCESS, GetLastError, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows_sys::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, REG_SZ, RegCloseKey, RegEnumValueW,
    RegOpenKeyExW,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

/// How long `netsh` may take once it runs. The player's own time to answer is
/// before that and has no limit.
const PATIENCE: u32 = 30_000;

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

fn look(program: &str) -> Found {
    let rules = rules().unwrap_or_default();
    list::read(rules.iter().map(String::as_str), program)
}

/// The path as it stands in a rule, and fit to stand between two quotes.
fn named(program: &Path) -> Option<&str> {
    program
        .to_str()
        .filter(|path| program.is_absolute() && !path.contains(['"', '%']))
        .filter(|path| !path.chars().any(char::is_control))
}

pub(crate) fn rule(program: &Path) -> Rule {
    let found = look(named(program).unwrap_or_default());
    if found.barred {
        Rule::Barred
    } else if found.blocked {
        Rule::Blocked
    } else if found.ours == Ours::Right {
        Rule::Present
    } else {
        Rule::Missing
    }
}

pub(crate) fn allow(program: &Path) -> Result<(), Unchanged> {
    let program = named(program).ok_or(Unchanged::Failed)?;
    let found = look(program);
    if found.barred {
        return Err(Unchanged::Failed);
    }
    if found.blocked {
        elevated(format!(
            "advfirewall firewall delete rule name=all dir=in program=\"{program}\""
        ))?;
    }
    if found.ours == Ours::Changed {
        forget()?;
    }
    if found.ours != Ours::Right {
        elevated(format!(
            "advfirewall firewall add rule name=\"{}\" dir=in action=allow protocol=TCP \
             localport={PORT} remoteip=localsubnet profile=private",
            list::name()
        ))?;
    }
    let found = look(program);
    confirmed(found.ours == Ours::Right && !found.blocked && !found.barred)
}

/// Every rule that names our port or this program, as Windows keeps it.
pub(crate) fn lines(program: &Path) -> Vec<String> {
    let program = program.to_string_lossy().to_lowercase();
    let port = format!("={PORT}|");
    let ours = |line: &String| line.contains(&port) || line.to_lowercase().contains(&program);
    rules()
        .unwrap_or_default()
        .into_iter()
        .filter(ours)
        .collect()
}

pub(crate) fn forget() -> Result<(), Unchanged> {
    if look("").ours == Ours::Missing {
        return Ok(());
    }
    elevated(format!(
        "advfirewall firewall delete rule name=\"{}\"",
        list::name()
    ))?;
    confirmed(look("").ours == Ours::Missing)
}

fn confirmed(done: bool) -> Result<(), Unchanged> {
    if done { Ok(()) } else { Err(Unchanged::Failed) }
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
    fn the_system_s_own_program_and_the_firewall_s_list_are_found() {
        assert!(netsh().unwrap().is_file());
        // Every Windows has some hundred, all for one direction or the other.
        let rules = rules().unwrap();
        assert!(rules.iter().any(|rule| rule.contains("|Dir=In|")));
        let program = std::env::current_exe().unwrap();
        assert_eq!(rule(&program), Rule::Missing);
    }
}
