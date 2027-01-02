//! The system's own sandbox, as browsers use it for the same work. Its
//! language is not documented but has stayed the same for as long as they do.
// One call, with two strings that outlive it.
#![allow(unsafe_code)]

use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    path::Path,
};

/// Reading what belongs to the system, its video and sound services, and the
/// drivers behind them. They decode in processes of their own. The base that is
/// taken in lets this version of the language look for every service of every
/// program, which is taken back; the last rule that fits counts.
const RULES: &str = r#"(version 1)
(deny default)
(import "system.sb")
(deny mach-lookup (xpc-service-name-prefix ""))
(allow file-read*
  (subpath "/System")
  (subpath "/usr/lib")
  (subpath "/usr/share")
  (subpath "/Library/Apple"))
(allow file-read-metadata (literal "/"))
(allow sysctl-read)
(allow mach-lookup
  (global-name-prefix "com.apple.coremedia.")
  (global-name-prefix "com.apple.videotoolbox.")
  (global-name "com.apple.audio.AudioComponentRegistrar")
  (global-name "com.apple.CoreVideo.CVPixelBufferPool"))
(allow iokit-open (iokit-user-client-class "IOSurfaceRootUserClient"))
"#;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFBundleGetMainBundle() -> *mut c_void;
    fn CFBundleGetInfoDictionary(bundle: *mut c_void) -> *const c_void;
    fn sandbox_init(profile: *const c_char, flags: u64, error: *mut *mut c_char) -> c_int;
    fn sandbox_free_error(error: *mut c_char);
}

pub(super) fn close(own: Option<&Path>) -> Option<()> {
    let mut rules = RULES.to_owned();
    if let Some(own) = own {
        let own = own.canonicalize().ok()?;
        let own = own.to_str()?.replace('\\', "\\\\").replace('"', "\\\"");
        rules.push_str("(allow file-read* (literal \"");
        rules.push_str(&own);
        rules.push_str("\"))\n");
        // Its pictures are turned and made smaller by the graphics chip. What
        // runs there is compiled by a service, unless the system still has it
        // from the last time: without that it works for a while and then not.
        rules.push_str(
            "(allow iokit-open (iokit-user-client-class \"AGXDeviceUserClient\"))
(allow mach-lookup (xpc-service-name \"com.apple.MTLCompilerService\"))
",
        );
    }
    let rules = CString::new(rules).ok()?;
    // The system remembers what it read about its program, and some of it
    // does not expect that there is nothing to be read later.
    // SAFETY: the first answers something that lasts as long as the process,
    // or nothing, and the second is only asked about something.
    unsafe {
        let program = CFBundleGetMainBundle();
        if !program.is_null() {
            CFBundleGetInfoDictionary(program);
        }
    }
    let mut error = std::ptr::null_mut();
    // SAFETY: the rules end with a zero, and `error` is a place for one
    // pointer, which is given back below.
    let closed = unsafe { sandbox_init(rules.as_ptr(), 0, &raw mut error) } == 0;
    if !error.is_null() {
        // SAFETY: the system has just made this text, which ends with a zero.
        let said = unsafe { CStr::from_ptr(error) }
            .to_string_lossy()
            .into_owned();
        // Nobody reads it but who looks into this by hand.
        let _ = std::io::Write::write_fmt(&mut std::io::stderr(), format_args!("{said}\n"));
        // SAFETY: it came from there, and is not used again.
        unsafe { sandbox_free_error(error) };
    }
    closed.then_some(())
}
