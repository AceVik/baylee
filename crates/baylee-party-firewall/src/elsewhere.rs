//! Every other system: nothing to ask, nothing to change.

use crate::System;
use std::sync::Arc;

pub(crate) fn system() -> Option<Arc<dyn System>> {
    None
}
