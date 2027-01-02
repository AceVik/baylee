//! Sound goes first: what a call does is little, but it has to be done within
//! a few milliseconds, also while the game draws or the machine works hard.

/// Lets the calling thread go before the others for good. Best effort: where
/// the system refuses, it stays as it was.
pub(crate) fn go() {
    raise();
}

#[cfg(target_vendor = "apple")]
#[allow(unsafe_code)] // Argued at the call.
fn raise() {
    /// `QOS_CLASS_USER_INTERACTIVE`: work somebody notices at once. Its timers
    /// are not put off to save power either.
    const INTERACTIVE: std::ffi::c_uint = 0x21;
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(
            class: std::ffi::c_uint,
            relative: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
    // SAFETY: the declaration is `<pthread/qos.h>`'s, in the libSystem every
    // program here links. It takes two plain numbers, both in range, and
    // changes the calling thread's scheduling class alone.
    let _ = unsafe { pthread_set_qos_class_self_np(INTERACTIVE, 0) };
}

#[cfg(windows)]
#[allow(unsafe_code)] // Argued at the call.
fn raise() {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL,
    };
    // SAFETY: `GetCurrentThread` answers a pseudo handle that is always valid
    // for the calling thread and is never closed; the priority is one of the
    // constants the call names.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL) };
}

#[cfg(not(any(target_vendor = "apple", windows)))]
fn raise() {
    // What Android gives to sound, and a desktop to those it lets. The
    // priority belongs to the thread here, and no process named means the
    // calling one.
    let _ = rustix::process::setpriority_process(None, -16);
}

/// While it lives a wait ends when it should. Windows ends one up to 16 ms
/// late unless a program asks for better, and since Windows 11 also if it did
/// and nobody sees its window, unless it says that it means it.
pub(crate) struct Punctual(());

impl Punctual {
    #[cfg_attr(windows, allow(unsafe_code))] // Argued at the call.
    pub(crate) fn new() -> Self {
        #[cfg(windows)]
        {
            // SAFETY: it takes a plain number of milliseconds, and `drop` takes
            // the same one back, as the system asks.
            let _ = unsafe { windows_sys::Win32::Media::timeBeginPeriod(1) };
            unseen(true);
        }
        Self(())
    }
}

impl Drop for Punctual {
    #[cfg_attr(windows, allow(unsafe_code))] // Argued at the call.
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            unseen(false);
            // SAFETY: as above; each of these belongs to one `timeBeginPeriod`.
            let _ = unsafe { windows_sys::Win32::Media::timeEndPeriod(1) };
        }
    }
}

/// Whether the program is as fast and as punctual without a window to be seen
/// as with one, or as the system likes.
#[cfg(windows)]
#[allow(unsafe_code)] // Argued at the call.
fn unseen(equal: bool) {
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
        PROCESS_POWER_THROTTLING_STATE, ProcessPowerThrottling, SetProcessInformation,
    };
    let speed = PROCESS_POWER_THROTTLING_EXECUTION_SPEED;
    // Windows 10 knows only the first and refuses both together.
    for what in [
        speed,
        speed | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
    ] {
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: if equal { what } else { 0 },
            StateMask: 0,
        };
        // SAFETY: the pseudo handle is always valid and never closed. The
        // system reads the structure it names for this class, which lives
        // until the call returns, by the size that is given.
        let _ = unsafe {
            SetProcessInformation(
                GetCurrentProcess(),
                ProcessPowerThrottling,
                (&raw const state).cast(),
                size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            )
        };
    }
}
