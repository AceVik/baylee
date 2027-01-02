//! The line of a call that nobody took. The caller's client writes it into the
//! private conversation as a sealed message of its own kind
//! ([`Attachment::MissedCall`]), so it also reaches somebody whose devices were
//! all away. Words that somebody types have no kind, and never become one.

use super::{Attachment, Body, ChatPhrase};

/// The whole text of such a line, for a client that does not know the kind.
/// Another text takes the kind away ([`Body::checked`]), so that nothing hides
/// behind what this client draws instead of it.
pub(super) const fn words(film: bool) -> &'static str {
    if film {
        "Missed video call"
    } else {
        "Missed call"
    }
}

impl Body {
    /// A line of a call that nobody took, rung as a video call or not.
    #[must_use]
    pub fn of_a_missed_call(film: bool) -> Self {
        Self {
            text: words(film).to_owned(),
            attachment: Some(Attachment::MissedCall { film }),
            ..Self::default()
        }
    }

    /// The call that nobody took, and whether it was a video call.
    #[must_use]
    pub fn missed_call(&self) -> Option<bool> {
        match self.attachment {
            Some(Attachment::MissedCall { film }) => Some(film),
            _ => None,
        }
    }
}

/// What the line says to its reader: that they missed a call, or that theirs
/// (`mine`) was not answered.
#[must_use]
pub const fn said(film: bool, mine: bool) -> ChatPhrase {
    match (mine, film) {
        (false, false) => ChatPhrase::CallMissed,
        (false, true) => ChatPhrase::CallMissedVideo,
        (true, false) => ChatPhrase::CallUnanswered,
        (true, true) => ChatPhrase::CallUnansweredVideo,
    }
}
