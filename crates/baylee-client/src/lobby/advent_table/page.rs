//! What a page keeps of the event cosmetics: none yet, so every table wears
//! the client's own sleeves and mats.
// PLATFORM-TODO(browser): the artwork's transfer still waits on a thread.
use crate::{event_cosmetics::MatchLooks, net::SeatTicket};
use baylee_account::{
    Error,
    advent::{AssetMeta, AssetScope},
};
use bevy::prelude::*;
use std::sync::atomic::AtomicBool;

pub(super) mod cache {
    /// Nothing is kept of what is not fetched.
    #[derive(Clone, Default)]
    pub(in crate::lobby) struct Cache;
}

pub(super) async fn load_asset(
    _: &super::central::Handle,
    _: AssetScope,
    _: &AssetMeta,
    _: &AtomicBool,
) -> Result<(AssetMeta, Vec<u8>), Error> {
    Err(Error::Unavailable)
}

/// The seat whose table's cosmetics would be asked for.
#[derive(Resource)]
pub(super) struct HomeSeat;

impl HomeSeat {
    pub(super) const fn from_ticket(_: &SeatTicket, _: u64) -> Option<Self> {
        None
    }

    // PLATFORM(browser): nobody administers from a page, so nobody follows unseen.
    pub(super) const fn follow(_: &mut Commands, _: &SeatTicket, _: u64) {}

    pub(super) const fn matches(&self, _: &str, _: u64, _: uuid::Uuid, _: &str) -> bool {
        false
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<MatchLooks>();
}
