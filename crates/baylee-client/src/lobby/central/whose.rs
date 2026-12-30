//! Remembers which account something was about, for the administration.

use std::sync::{Arc, Weak};

/// Which signed-in account something was about, for later: it holds neither the
/// account's worker nor its session.
pub(crate) struct Whose(Weak<super::line::Line>);

impl Whose {
    pub(crate) fn is(&self, handle: &super::Handle) -> bool {
        Weak::ptr_eq(&self.0, &Arc::downgrade(&handle.line))
    }
}

impl super::Handle {
    pub(crate) fn whose(&self) -> Whose {
        Whose(Arc::downgrade(&self.line))
    }
}
