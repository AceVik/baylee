//! What the session at Baylee Central says about the chat.

use super::{Error, SocialHost};
use crate::social::central::Bridge;
use crate::social::standing::Trouble;

impl SocialHost {
    /// What keeps the account's own chat from working: private messages,
    /// groups and contacts.
    pub(crate) fn account_trouble(&self) -> Option<Trouble> {
        if let Some(trouble) = self.central.as_ref().and_then(Bridge::trouble) {
            return Some(trouble);
        }
        match self.vault.error? {
            Error::SignedOut => Some(Trouble::SignedOut),
            Error::Terms => Some(Trouble::Terms),
            Error::Update => Some(Trouble::Update),
            Error::Offline => Some(Trouble::Unreachable),
            Error::Busy => Some(Trouble::Opening),
            _ => Some(Trouble::Archive),
        }
    }

    /// What keeps the table's chat from working.
    pub(in crate::social) fn table_trouble(&self) -> Option<Trouble> {
        self.central
            .as_ref()
            .is_some_and(Bridge::table_refused)
            .then_some(Trouble::Table)
    }

    /// Whether Central carries the account's chat, and so sets its clock.
    pub(in crate::social) fn on_central(&self) -> bool {
        self.central.is_some()
    }
}
