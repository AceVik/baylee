//! The system keeps what a thread needs until the same thread takes it back.

use std::marker::PhantomData;
use windows_sys::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, EXECUTION_STATE,
    SetThreadExecutionState,
};

use super::Need;

/// It stays on the thread that asked.
pub(super) struct Hold(PhantomData<*const ()>);

impl Hold {
    pub(super) fn new(need: Need) -> Self {
        let screen = if need == Need::Picture {
            ES_DISPLAY_REQUIRED
        } else {
            0
        };
        tell(ES_SYSTEM_REQUIRED | screen);
        Self(PhantomData)
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        tell(0);
    }
}

#[allow(unsafe_code)] // Argued at the call.
fn tell(needs: EXECUTION_STATE) {
    // SAFETY: it takes flags the system names and nothing else, and concerns
    // the calling thread alone. If it is refused, the machine sleeps as ever.
    let _ = unsafe { SetThreadExecutionState(ES_CONTINUOUS | needs) };
}
