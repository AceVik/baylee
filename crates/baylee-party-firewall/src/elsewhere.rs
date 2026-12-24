//! Every other system: nothing to ask, nothing to change.

use crate::System;
use std::sync::Arc;

/// Nobody is asked here.
pub const ASKS: bool = false;

pub(crate) fn system() -> Option<Arc<dyn System>> {
    None
}
