//! Scope challenge replies to the exact account worker, never the selected gate.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Weak};

/// Which signed-in account something was about, for later: it holds neither the
/// account's worker nor its session.
pub(crate) struct Whose(Weak<AtomicBool>);

impl Whose {
    pub(crate) fn is(&self, handle: &super::Handle) -> bool {
        Weak::ptr_eq(&self.0, &Arc::downgrade(&handle.active))
    }
}

impl super::Handle {
    pub(crate) fn same_session(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.active, &other.active)
    }

    pub(crate) fn whose(&self) -> Whose {
        Whose(Arc::downgrade(&self.active))
    }
}
