//! What keeps the chat from working, in one word for the window's head: a
//! session that ended or an answer this build cannot read must be seen by
//! the player, not only by the log.

use baylee_client_core::social::{ChatPhrase, ChatTab};

use super::SocialHost;

/// Why the chat does not work now. Each is tried again by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // a browser's chat has no Central session
pub(crate) enum Trouble {
    /// It is being opened.
    Opening,
    /// Baylee Central ended this sign-in: the account signed in elsewhere.
    SignedOut,
    /// Baylee Central refused this computer.
    Refused,
    /// The account has no display name, and Central carries no message of
    /// somebody without one.
    NoName,
    /// Baylee Central's terms wait to be accepted.
    Terms,
    /// Central and this build do not understand each other.
    Update,
    /// Baylee Central does not answer.
    Unreachable,
    /// The chat saved here or at Central could not be read or written.
    Archive,
    /// The game gateway does not take this computer's chat: nothing said at
    /// a table is sent or arrives.
    Table,
}

impl Trouble {
    /// Its words.
    pub(crate) const fn phrase(self) -> ChatPhrase {
        match self {
            Self::Opening => ChatPhrase::HeadOpening,
            Self::SignedOut => ChatPhrase::HeadSignedOut,
            Self::Refused => ChatPhrase::HeadRefused,
            Self::NoName => ChatPhrase::HeadNoName,
            Self::Terms => ChatPhrase::HeadTerms,
            Self::Update => ChatPhrase::HeadUpdate,
            Self::Unreachable => ChatPhrase::HeadUnreachable,
            Self::Archive => ChatPhrase::HeadArchive,
            Self::Table => ChatPhrase::HeadTable,
        }
    }
}

impl SocialHost {
    /// What keeps the chat from working on `tab`.
    pub(crate) fn trouble(&self, tab: ChatTab) -> Option<Trouble> {
        self.account_trouble().or_else(|| {
            matches!(tab, ChatTab::All | ChatTab::Table | ChatTab::Team)
                .then(|| self.table_trouble())
                .flatten()
        })
    }

    /// What keeps the account's own chat from working: private messages,
    /// groups and contacts.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn account_trouble(&self) -> Option<Trouble> {
        use super::vault_access::Error;
        if let Some(bridge) = &self.central
            && let Some(trouble) = bridge.trouble()
        {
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

    /// A browser's chat lives in memory and has no session of its own.
    #[cfg(target_arch = "wasm32")]
    #[allow(clippy::unused_self)] // the desktop's reads the host
    pub(crate) fn account_trouble(&self) -> Option<Trouble> {
        None
    }

    /// What keeps the table's chat from working.
    #[cfg(not(target_arch = "wasm32"))]
    fn table_trouble(&self) -> Option<Trouble> {
        self.central
            .as_ref()
            .is_some_and(super::central::Bridge::table_refused)
            .then_some(Trouble::Table)
    }

    #[cfg(target_arch = "wasm32")]
    #[allow(clippy::unused_self)] // the desktop's reads the host
    fn table_trouble(&self) -> Option<Trouble> {
        None
    }
}
