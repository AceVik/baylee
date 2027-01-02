//! Work that steps aside for the game: the updater's threads run below the
//! client's own, so on a busy processor a frame comes before a checksum. On
//! an idle one they are as fast as ever.

/// Lowers the calling thread's priority for good. Best effort: where the
/// system refuses, the thread stays as it was.
pub(crate) fn step_aside() {
    lower();
}

/// Lowers the calling program's priority for good: for a helper with a
/// process of its own. To be called before it starts threads, which take
/// theirs from the calling one. Best effort, as above.
pub fn program_steps_aside() {
    lower_program();
}

#[cfg(not(windows))]
fn lower_program() {
    let _ = rustix::process::setpriority_process(None, NICE);
}

#[cfg(windows)]
fn lower_program() {
    use windows_sys::Win32::System::Threading::{
        BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess, SetPriorityClass,
    };
    // SAFETY: `GetCurrentProcess` answers a pseudo handle that is always valid
    // and is never closed; the class is one of the constants the call names.
    let _ = unsafe { SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS) };
}

/// The niceness of work that steps aside: well behind the client's, ahead of
/// what a user runs at 19.
#[cfg(not(windows))]
const NICE: i32 = 10;

#[cfg(not(any(target_vendor = "apple", windows)))]
fn lower() {
    // On Linux the priority belongs to the thread, and no process named
    // means the calling one.
    let _ = rustix::process::setpriority_process(None, NICE);
}

#[cfg(target_vendor = "apple")]
fn lower() {
    /// `QOS_CLASS_UTILITY`: work the user does not wait for.
    const UTILITY: std::ffi::c_uint = 0x11;
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(
            class: std::ffi::c_uint,
            relative: std::ffi::c_int,
        ) -> std::ffi::c_int;
    }
    // SAFETY: the declaration is `<pthread/qos.h>`'s, in the libSystem every
    // program here links. It takes two plain numbers, both in range, and
    // changes the calling thread's scheduling class alone.
    let _ = unsafe { pthread_set_qos_class_self_np(UTILITY, 0) };
}

#[cfg(windows)]
fn lower() {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST,
    };
    // SAFETY: `GetCurrentThread` answers a pseudo handle that is always valid
    // for the calling thread and is never closed; the priority is one of the
    // constants the call names.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST) };
}

#[cfg(all(test, not(any(target_vendor = "apple", windows))))]
mod tests {
    /// Only the thread that asks steps aside: the client's own keep theirs.
    #[test]
    fn a_thread_steps_aside_alone() {
        let nice = || rustix::process::getpriority_process(None).unwrap();
        let before = nice();
        let aside = std::thread::spawn(move || {
            super::step_aside();
            nice()
        });
        assert_eq!(aside.join().unwrap(), super::NICE.max(before));
        assert_eq!(nice(), before);
    }
}
