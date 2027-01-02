//! What a page keeps of the account's chat by itself: nothing. Its archive is
//! the one at Central, and what the page has of it is in its memory, so a
//! browser on somebody else's computer keeps no conversation.
//!
//! What was written in the last seconds before the tab closed may be missing
//! from the archive. What arrived is not lost with it: a delivery is
//! acknowledged only when the archive that holds it is at Central.
use super::{ChatDevice, Error, restore::ensure_running, sync::account_part};
use baylee_client_core::social::{Social, disk::MemoryDisk, vault::password::Scope};
use std::{collections::BTreeMap, path::Path, sync::atomic::AtomicBool};

/// This browser's number among the account's installations. It says nothing
/// about the player and opens nothing.
const INSTALLATION: &str = "chat-installation";

/// The page cannot wait for an outstanding snapshot on exit.
pub(super) const WAIT_ON_EXIT: bool = false;

/// Where an archive would lie.
#[derive(Clone, Copy)]
pub(super) struct Folder;

/// The account's place in this browser.
pub(super) struct Place;

impl Place {
    pub(super) async fn open(_: Scope, cancelled: &AtomicBool) -> Result<Self, Error> {
        ensure_running(cancelled).map(|()| Self)
    }

    #[allow(clippy::unused_self)] // a computer's asks its folder
    pub(super) fn installation(&self) -> Result<String, Error> {
        use crate::settings::store;
        if let Some(known) = store::read_named(INSTALLATION)
            && uuid::Uuid::try_parse(&known).is_ok_and(|id| id.get_version_num() == 7)
        {
            return Ok(known);
        }
        let id = uuid::Uuid::now_v7().to_string();
        // Without a store this visit has a number of its own.
        let _ = store::keep_named(INSTALLATION, &id);
        Ok(id)
    }

    #[allow(clippy::unused_self)]
    pub(super) const fn own(&self) -> Option<&Path> {
        None
    }

    #[allow(clippy::unused_self)]
    pub(super) const fn folder(&self, _: &ChatDevice) -> Folder {
        Folder
    }

    #[allow(clippy::unused_self)]
    pub(super) const fn retire(&self) -> Result<(), Error> {
        Ok(())
    }

    #[allow(clippy::unused_self)]
    pub(super) const fn retire_imports(&self, _: &str, _: &str) {}
}

/// The archive this page works on.
pub(super) struct Local {
    pub(super) disk: MemoryDisk,
}

impl Local {
    #[allow(clippy::unnecessary_wraps)] // a folder may not be readable
    pub(super) fn snapshot(&self) -> Result<BTreeMap<String, Vec<u8>>, Error> {
        Ok(self.disk.files.clone())
    }
}

/// An archive here from before Central had one.
#[allow(clippy::unnecessary_wraps)]
pub(super) const fn local_initial(
    _: &ChatDevice,
    _: [Folder; 1],
) -> Result<Option<MemoryDisk>, Error> {
    Ok(None)
}

/// There is no replica here that could be damaged.
#[derive(Default)]
pub(super) struct Repairs;

impl Repairs {
    #[allow(clippy::unnecessary_wraps, clippy::unused_self)]
    pub(super) const fn merge_local(
        &mut self,
        _: &mut Social,
        _: &ChatDevice,
        _: Folder,
        _: &mut MemoryDisk,
    ) -> Result<(), Error> {
        Ok(())
    }

    /// Hands `upload` what the account takes of `disk`, and keeps the rest.
    pub(super) async fn publish(
        self,
        _: &Folder,
        device: &ChatDevice,
        disk: MemoryDisk,
        upload: impl AsyncFnOnce(BTreeMap<String, Vec<u8>>) -> Result<(), Error>,
    ) -> Result<Local, Error> {
        upload(account_part(device, disk.files.clone())?).await?;
        Ok(Local { disk })
    }
}
