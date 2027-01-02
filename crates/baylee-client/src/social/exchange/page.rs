//! A page has no sockets and no devices of ours, so nobody is called there:
//! [`Calls::ready`](super::call::state::Calls) stays `false`.
use bevy::prelude::*;

/// Nothing to connect.
#[derive(Default)]
pub(super) struct Exchange;

impl Exchange {
    pub(super) fn end(&mut self, _: Option<&mut super::Social>) {}
}

pub(super) fn install(_: &mut App) {}
