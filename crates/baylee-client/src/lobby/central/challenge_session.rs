//! Scope challenge replies to the exact account worker, never the selected gate.

use std::sync::Arc;

impl super::Handle {
    pub(crate) fn same_session(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.line, &other.line)
    }
}
