//! What the chat does, step by step, for the client's log (`docs/client.md`
//! §"Friends and chat"): every wait, refusal, hold and drop with its reason.
//! A step names no person, no conversation and no text: a send goes by its
//! request number, a delivery by its place in the inbox.

use std::fmt;

use baylee_protocol::social::Why;

use super::{ChatPhrase, ConvKind};

/// What an own line waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    /// The keys of somebody it goes to.
    Keys,
    /// Somebody it goes to, to have chat at all.
    NoChat,
    /// The player, to agree to the new keys of somebody verified by hand.
    Verification,
    /// The service's connection.
    Link,
    /// The service's answer.
    Answer,
    /// Its next try, after a refusal for now.
    Retry,
}

/// Why a delivery is not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dropping {
    /// Its conversation is none this build knows.
    Conversation,
    /// Its frame cannot be read.
    Unreadable,
    /// It was signed for another conversation or sender.
    Misaddressed,
    /// Its sender may not write there, or this account is not in it.
    NotMember,
    /// Its sender is blocked.
    Blocked,
    /// Its sender's keys do not name the device that signed it.
    UnknownDevice,
    /// Its signature or its seal does not open.
    Sealed,
    /// It was shown before.
    Seen,
    /// It is older than what is kept.
    TooOld,
    /// It is dated ahead of the service's clock.
    Ahead,
    /// Its text is none this build can show.
    Body,
    /// The player deleted that chat after it was written.
    Forgotten,
}

/// One step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// An own line waits.
    Waits {
        /// Its request.
        req: u32,
        /// Where it is said.
        kind: ConvKind,
        /// For what.
        wait: Waiting,
    },
    /// An own line was sealed and handed to its service.
    Leaves {
        /// Its request.
        req: u32,
        /// Where it is said.
        kind: ConvKind,
        /// How many devices it is sealed for.
        devices: usize,
    },
    /// Its service took it.
    Taken {
        /// Its request.
        req: u32,
    },
    /// Its service refused it.
    Refused {
        /// Its request.
        req: u32,
        /// The service's reason.
        why: Why,
    },
    /// An own line failed, and says so.
    Failed {
        /// Where it was said.
        kind: ConvKind,
        /// What the line says.
        phrase: ChatPhrase,
    },
    /// A delivery stands in its conversation.
    Opened {
        /// Its place in the inbox.
        seq: u64,
        /// Where it was said.
        kind: ConvKind,
    },
    /// A delivery is kept back while its sender's keys are fetched.
    Held {
        /// Its place in the inbox.
        seq: u64,
        /// Where it was said.
        kind: ConvKind,
    },
    /// A delivery cannot be opened, and its conversation says so.
    Unopened {
        /// Its place in the inbox.
        seq: u64,
        /// Why.
        why: Dropping,
    },
    /// A delivery is not shown.
    Dropped {
        /// Its place in the inbox.
        seq: u64,
        /// Why.
        why: Dropping,
    },
    /// Somebody's keys are asked for.
    KeysAsked {
        /// Of the game gateway rather than the account's service.
        game: bool,
        /// How many people's.
        people: usize,
    },
    /// Somebody's keys came.
    KeysTaken {
        /// From the game gateway rather than the account's service.
        game: bool,
        /// This account's own.
        own: bool,
        /// How many devices they list.
        devices: usize,
        /// How many of them are new here.
        added: usize,
        /// How many went.
        removed: usize,
        /// How many do not check.
        refused: usize,
    },
    /// The directory answered without somebody asked for.
    KeysWithheld {
        /// The game gateway rather than the account's service.
        game: bool,
        /// How many people.
        people: usize,
    },
    /// The directory refused to answer.
    KeysFailed {
        /// The game gateway rather than the account's service.
        game: bool,
        /// Its HTTP status, zero for none.
        status: u16,
    },
}

impl Step {
    /// A step that comes with every start and says nothing is wrong: the
    /// inbox keeps its messages for weeks and is read from its beginning.
    #[must_use]
    pub const fn quiet(self) -> bool {
        matches!(
            self,
            Self::Dropped {
                why: Dropping::Seen,
                ..
            }
        )
    }
}

/// Which directory a step speaks of.
const fn directory(game: bool) -> &'static str {
    if game { "the gateway" } else { "the account" }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Waits { req, kind, wait } => {
                write!(f, "send {req} ({kind:?}) waits: {wait:?}")
            }
            Self::Leaves { req, kind, devices } => {
                write!(f, "send {req} ({kind:?}) leaves for {devices} devices")
            }
            Self::Taken { req } => write!(f, "send {req} taken"),
            Self::Refused { req, why } => write!(f, "send {req} refused: {why:?}"),
            Self::Failed { kind, phrase } => write!(f, "a line ({kind:?}) failed: {phrase:?}"),
            Self::Opened { seq, kind } => write!(f, "delivery {seq} ({kind:?}) opened"),
            Self::Held { seq, kind } => {
                write!(f, "delivery {seq} ({kind:?}) waits for its sender's keys")
            }
            Self::Unopened { seq, why } => {
                write!(f, "delivery {seq} cannot be opened: {why:?}")
            }
            Self::Dropped { seq, why } => write!(f, "delivery {seq} not shown: {why:?}"),
            Self::KeysAsked { game, people } => {
                write!(f, "keys of {people} asked of {}", directory(game))
            }
            Self::KeysTaken {
                game,
                own,
                devices,
                added,
                removed,
                refused,
            } => write!(
                f,
                "{} keys from {}: {devices} devices, {added} new, {removed} gone, {refused} refused",
                if own { "own" } else { "a contact's" },
                directory(game)
            ),
            Self::KeysWithheld { game, people } => {
                write!(f, "keys of {people} withheld by {}", directory(game))
            }
            Self::KeysFailed { game, status } => {
                write!(f, "keys refused by {}: status {status}", directory(game))
            }
        }
    }
}
