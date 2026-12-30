//! No keyboard of the system's to ask for: the ordinary key events are read.
use super::{FieldKind, Overlay, SoftKey};
use bevy::prelude::{App, Rect, Vec2};

#[derive(Default)]
pub(super) struct Inner;

impl Overlay for Inner {}

#[allow(clippy::unused_self)] // the other back ends need every one of them
impl Inner {
    pub(super) fn open(&mut self, _kind: FieldKind, _value: &str) {}
    pub(super) fn close(&mut self) {}
    pub(super) fn takes_real_keys(&self) -> bool {
        false
    }
    pub(super) fn follow(&mut self, _value: &str, _typed: bool) {}
    pub(super) fn drain(&mut self) -> Vec<SoftKey> {
        Vec::new()
    }
    pub(super) fn install(_app: &mut App) {}
    pub(super) fn yields(&mut self) {}
    pub(super) fn reopens(&mut self) -> bool {
        false
    }
    pub(super) fn wants_fields(&mut self) -> bool {
        false
    }
    pub(super) fn fields_are(&mut self, _fields: Vec<Rect>, _caret: Option<Rect>) {}
    pub(super) fn tapped_beside(&mut self) -> Option<Vec2> {
        None
    }
    pub(super) fn rest(&mut self) {}
}
