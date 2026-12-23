//! Every other system: nothing to ask, nothing to change.

use crate::{Rule, Unchanged};
use std::path::Path;

pub(crate) fn rule(_: &Path) -> Rule {
    Rule::NotNeeded
}

#[allow(clippy::unnecessary_wraps)] // the same shape as on Windows
pub(crate) fn allow(_: &Path) -> Result<(), Unchanged> {
    Ok(())
}

#[allow(clippy::unnecessary_wraps)] // the same shape as on Windows
pub(crate) fn forget() -> Result<(), Unchanged> {
    Ok(())
}

pub(crate) fn lines(_: &Path) -> Vec<String> {
    Vec::new()
}
