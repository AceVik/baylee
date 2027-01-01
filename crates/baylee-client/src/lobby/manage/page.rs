//! Administration in a browser: there is none. A page neither asks Central for its
//! operator's reads nor may it reach a gateway's `/manage`, so nobody follows a game
//! as an administrator there.
use baylee_client_core::manage::central::Seated;
use bevy::prelude::*;

pub(crate) mod watched {
    pub(crate) use super::Watched;
}

/// The page of administration; a browser never has one.
#[derive(Resource)]
pub(crate) enum Page {}

impl Page {
    pub(crate) const fn is_open(&self) -> bool {
        match *self {}
    }

    pub(crate) const fn asks_something(&self) -> bool {
        match *self {}
    }

    pub(crate) const fn holds_keys(&self) -> bool {
        match *self {}
    }
}

/// The followed game's players; a page has none to tell of.
#[derive(Resource)]
pub(crate) enum Watched {}

impl Watched {
    pub(in crate::lobby) const fn ranked(&self) -> Option<&Seated> {
        match *self {}
    }
}
