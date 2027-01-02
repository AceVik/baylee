//! A page keeps no file of an account: whoever serves the page could read what
//! it keeps. What was opened stays in the session's memory.

use super::{Arc, BTreeSet, Media};
use baylee_client_core::social::{
    disk::names::{FileName, Namer},
    media::FileId,
};
use std::path::PathBuf;
use zeroize::Zeroizing;

pub(super) const fn install(_: &mut bevy::app::App) {}

pub(super) type Name = FileName;

#[derive(Default)]
pub(super) struct Kept {
    pub on: bool,
    #[cfg(any(test, feature = "dev-control"))]
    pub staged: Option<u64>,
}

/// There is none.
#[derive(Clone, Copy)]
pub(super) enum Spot {}

/// An opened file's sealed bytes.
#[derive(Clone)]
pub(super) enum Cipher {
    Here(Arc<Vec<u8>>),
}

impl Cipher {
    pub fn of(sealed: Vec<u8>, _: Option<&Spot>) -> Self {
        Self::Here(Arc::new(sealed))
    }

    pub fn open(&self, file: &Media) -> Option<Zeroizing<Vec<u8>>> {
        let Self::Here(sealed) = self;
        file.open(sealed.as_slice())
    }

    pub fn cost(&self) -> usize {
        let Self::Here(sealed) = self;
        sealed.len()
    }

    #[allow(clippy::unused_self)] // a device's may be gone from its disk
    pub const fn lasts(&self) -> bool {
        true
    }

    #[allow(clippy::unused_self)]
    pub fn lighten(&mut self, _: impl FnOnce() -> Option<Spot>) {}
}

#[allow(clippy::unused_self)] // a device's asks its folder
impl Kept {
    pub fn open(&mut self, _: PathBuf, _: Namer, _: u64) {}

    /// There is nothing to begin.
    pub const fn begun(&self) -> bool {
        true
    }

    pub const fn close(&mut self) {}

    pub const fn settled(&self) -> bool {
        true
    }

    pub const fn name(&self, _: &FileId) -> Option<Name> {
        None
    }

    pub const fn here(&self, _: Option<Name>) -> Option<Spot> {
        None
    }

    pub const fn place(&self, _: Option<Name>) -> Option<Spot> {
        None
    }

    pub const fn put(&self, _: &FileId, _: &Arc<Vec<u8>>) {}

    pub fn hold_to(&self, _: impl FnOnce() -> BTreeSet<FileId>) -> bool {
        true
    }

    pub const fn keep_to(&self, _: u64) {}

    pub const fn forget(&self, _: &FileId) {}

    pub const fn empty(&self) {}

    pub const fn burn(&self) {}

    pub const fn size(&self) -> Option<u64> {
        None
    }

    pub const fn changes(&self) -> u64 {
        0
    }
}
