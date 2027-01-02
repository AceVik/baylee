//! A page plays no videos yet.
// The same answers as elsewhere, which here depend on nothing.
#![allow(clippy::unused_self, clippy::unnecessary_wraps)]

use super::super::Cipher;
use baylee_client_core::social::media::Media;
use std::{path::PathBuf, sync::Arc};

/// No page is started with arguments.
pub const VIDEO_FLAG: &str = "--chat-video";

/// Nor is it ever asked to.
#[must_use]
pub fn video_helper_if_asked() -> bool {
    false
}

#[derive(Clone, Copy)]
pub(crate) struct Place;
pub(crate) const PLACE: Place = Place;

pub struct Facts {
    pub size: (u32, u32),
    pub ms: u32,
    pub channels: u8,
}

pub struct Heard {
    pub channels: u8,
    pub samples: Vec<i16>,
}

pub struct Picture {
    pub size: (u32, u32),
    pub nv12: Vec<u8>,
}

pub struct Tile {
    pub at: u32,
    pub size: (u32, u32),
    pub rgba: Vec<u8>,
}

pub enum Found {
    Facts(Facts),
    Tile(Tile),
}

/// There is none.
pub struct Show(());

impl Show {
    pub fn chosen(_: PathBuf, _: (u32, u32), _: (u32, u32), _: Place) -> Option<Self> {
        None
    }
    pub fn facts(&self) -> Option<Facts> {
        None
    }
    pub fn heard(&self) -> Option<Arc<Heard>> {
        None
    }
    pub fn ready(&self) -> bool {
        false
    }
    pub fn broken(&self) -> bool {
        true
    }
    pub fn ended(&self) -> bool {
        true
    }
    pub fn next(&self) -> Option<Picture> {
        None
    }
    pub fn picture(&self, _: u32, _: Option<Vec<u8>>) -> Option<Picture> {
        None
    }
    pub fn seek(&self, _: u32) {}
    pub fn room(&self, _: (u32, u32)) {}
}

pub fn received(_: Media, _: Cipher, _: (u32, u32)) -> Option<Show> {
    None
}

/// There is none.
pub struct Strip(());

impl Strip {
    pub fn of(_: PathBuf, _: (u32, u32)) -> Option<Self> {
        None
    }
    pub fn next(&self) -> Result<Option<Found>, ()> {
        Err(())
    }
}
