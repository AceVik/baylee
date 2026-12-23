//! Words another person chose, made fit for one's own screen.
//!
//! The party program refuses a name that is none. A guest's client cannot
//! refuse its host's words, so it cleans them: the host is somebody else.

use baylee_core::decklimits;
use baylee_protocol::names;

/// The longest name of a person, in bytes and in characters.
pub const PERSON: usize = names::USERNAME_MAX;

/// The longest name of a party, in characters.
pub const PARTY: usize = baylee_protocol::social::GROUP_NAME_MAX;

/// The longest name of a party, in bytes.
pub const PARTY_BYTES: usize = PARTY * 4;

/// `text` as one visible line of at most `most` characters.
#[must_use]
pub fn line(text: &str, most: usize) -> String {
    text.chars()
        .filter(|c| !names::invisible(*c))
        .take(most)
        .collect()
}

/// A person's name as somebody else's machine gives it.
#[must_use]
pub fn person(name: &str) -> String {
    match names::username(name) {
        Ok(name) => name.shown,
        Err(_) => names::nearest(&line(name, PERSON)),
    }
}

/// A deck's name as somebody else's machine gives it.
#[must_use]
pub fn deck(name: &str) -> String {
    line(name, decklimits::MAX_NAME_BYTES)
}
