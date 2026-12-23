//! Every reader of this crate that sees another person's bytes, as a function
//! of those bytes.
//!
//! `tests/hostile.rs` drives them with mutated messages on every run, and
//! `fuzz/` with coverage. Each checks more than the absence of a panic: what a
//! reader accepts, it writes and reads again as the same thing, so nothing is
//! accepted that this party could not have said.

use crate::door::{self, FromGuest, FromHost};
use crate::find::{Answer, Question};
use crate::limits::DOOR_BYTES;
use crate::opening::{LENGTH, Opening, Reply};
use crate::room::{Request, Tell};

/// What a host reads at the door, and a guest from a host that is not proven.
///
/// # Panics
/// When a reader breaks its promise.
pub fn at_the_door(bytes: &[u8]) {
    let Some((head, rest)) = bytes.split_first_chunk::<{ door::HEAD }>() else {
        return;
    };
    let Ok(length) = door::length(*head) else {
        return;
    };
    assert!((1..=DOOR_BYTES).contains(&length));
    let Some(body) = rest.get(..length) else {
        return;
    };
    if let Ok(said) = FromGuest::read(head[0], body) {
        assert_eq!(said.write(), [head.as_slice(), body].concat());
    }
    if let Ok(said) = FromHost::read(head[0], body) {
        let again = said.write();
        assert_eq!(FromHost::read(again[0], &again[door::HEAD..]), Ok(said));
    }
}

/// What a host reads first on every other connection.
///
/// # Panics
/// When a reader breaks its promise.
pub fn opening(bytes: &[u8]) {
    if let Some(bytes) = bytes.first_chunk::<LENGTH>()
        && let Ok(opening) = Opening::read(bytes)
    {
        assert_eq!(opening.write(), *bytes);
    }
    if let Some(byte) = bytes.first()
        && let Ok(reply) = Reply::read(*byte)
    {
        assert_eq!(reply.write(), *byte);
    }
}

/// What anybody on the network can send to somebody who looks for a party, or
/// has one.
///
/// # Panics
/// When a reader breaks its promise.
pub fn packet(bytes: &[u8]) {
    if let Ok(question) = Question::read(bytes) {
        assert_eq!(question.write(), bytes);
    }
    if let Ok(answer) = Answer::read(bytes) {
        assert_eq!(Answer::read(&answer.write()), Ok(answer));
    }
}

/// What a guest can send once they are in, and a host to its guests.
///
/// # Panics
/// When a reader breaks its promise.
pub fn in_the_room(bytes: &[u8]) {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return;
    };
    if let Ok(request) = Request::read(text) {
        if let crate::room::Ask::Deck { deck, .. } = &request.ask {
            let _ = deck.measured();
        }
        assert_eq!(Request::read(&request.write()), Ok(request));
    }
    if let Ok(tell) = Tell::read(text) {
        assert_eq!(Tell::read(&tell.write()), Ok(tell));
    }
}
