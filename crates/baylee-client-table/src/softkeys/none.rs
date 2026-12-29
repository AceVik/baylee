//! No keyboard of the system's to ask for: the ordinary key events are read.
use super::{FieldKind, SoftKey};

#[derive(Default)]
pub(super) struct Inner;

#[allow(clippy::unused_self)] // the other back ends need every one of them
impl Inner {
    pub(super) fn open(&mut self, _kind: FieldKind, _value: &str) {}
    pub(super) fn close(&mut self) {}
    pub(super) fn covered(&self) -> u32 {
        0
    }
    pub(super) fn drain(&mut self) -> Vec<SoftKey> {
        Vec::new()
    }
}
