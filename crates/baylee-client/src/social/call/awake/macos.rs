//! An activity somebody began: it takes the program out of App Nap, has its
//! timers end on time and keeps the machine from sleeping.

use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSActivityOptions, NSObjectProtocol, NSProcessInfo, ns_string};

use super::Need;

pub(super) struct Hold(Retained<ProtocolObject<dyn NSObjectProtocol>>);

impl Hold {
    pub(super) fn new(need: Need) -> Self {
        let mut options = NSActivityOptions::UserInitiated | NSActivityOptions::LatencyCritical;
        if need == Need::Picture {
            options |= NSActivityOptions::IdleDisplaySleepDisabled;
        }
        // The system shows the reason to who asks it what keeps it awake.
        let reason = ns_string!("a call");
        let info = NSProcessInfo::processInfo();
        Self(info.beginActivityWithOptions_reason(options, reason))
    }
}

impl Drop for Hold {
    #[allow(unsafe_code)] // Argued at the call.
    fn drop(&mut self) {
        // SAFETY: it is the token the same process information gave for the
        // activity that ends here, and it ends once.
        unsafe { NSProcessInfo::processInfo().endActivity(&self.0) };
    }
}
