//! What keeps the chat from working, in one word for the window's head: a
//! session that ended or an answer this build cannot read must be seen by
//! the player, not only by the log. What the session at Central says of it
//! stands in `vault_access/native/standing.rs`.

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
}
