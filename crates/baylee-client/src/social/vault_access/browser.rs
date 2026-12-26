//! A browser's chat lives in memory: no vault, no password kept, no session at
//! Central.

use super::{LobbyState, SocialHost};
use crate::social::standing::Trouble;

pub(crate) fn follow(_host: &mut SocialHost, lobby: &mut LobbyState) {
    // Browser chat remains explicitly ephemeral; no password is kept for it.
    lobby.vault_login = None;
}

/// What `native/standing.rs` answers from the session at Central.
#[allow(clippy::unused_self)] // the desktop's read the host
impl SocialHost {
    pub(crate) fn account_trouble(&self) -> Option<Trouble> {
        None
    }

    pub(in crate::social) fn table_trouble(&self) -> Option<Trouble> {
        None
    }

    pub(in crate::social) fn on_central(&self) -> bool {
        false
    }
}
