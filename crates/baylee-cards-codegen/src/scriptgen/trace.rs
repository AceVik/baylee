//! What a diagnosis hears while a script is read.
//!
//! A reading never asks this module anything, so it cannot change what is
//! read. It is thread-local because a line's parameters ([`super::Params`])
//! and the free readers have no [`super::Tx`] to carry a recorder in. Off,
//! which is every read that produces a card, it costs one flag test per
//! parsed line and per guarded value, and an integer test per parameter.

use std::cell::{Cell, RefCell};

/// The readers whose failure says what kind of thing was not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reader {
    Chain,
    Cost,
    Filter,
    Target,
    Amount,
    Condition,
    Counter,
}

/// One thing a reader did, in order.
#[derive(Debug)]
pub(super) enum Event {
    /// A line was split into its parameters. Its place in the log, counted
    /// from one, is the `line` of the events about it.
    Line(String),
    /// A parameter was looked at; `None` when the line does not have it.
    Key {
        line: usize,
        key: String,
        value: Option<String>,
        left: usize,
    },
    /// A line was found to have a parameter no rule claimed.
    Unclaimed {
        line: usize,
        key: String,
        left: usize,
    },
    /// A refusal was given a reason, kept or not.
    Note(String),
    Enter(Reader, String),
    /// The reader entered at this place in the log came back.
    Exit {
        enter: usize,
        read: bool,
    },
}

thread_local! {
    static LISTENING: Cell<bool> = const { Cell::new(false) };
    static LOG: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
}

fn record(event: Event) -> usize {
    LOG.with_borrow_mut(|log| {
        log.push(event);
        log.len()
    })
}

/// Runs one reading and returns everything it did.
pub(super) fn listen<T>(read: impl FnOnce() -> T) -> (T, Vec<Event>) {
    LISTENING.set(true);
    let out = read();
    LISTENING.set(false);
    (out, LOG.take())
}

/// The number later events name this line by, zero when nobody listens.
pub(super) fn line(spec: &str) -> usize {
    if LISTENING.get() {
        record(Event::Line(spec.to_string()))
    } else {
        0
    }
}

pub(super) fn key(line: usize, key: &str, value: Option<&str>, left: usize) {
    if line != 0 {
        record(Event::Key {
            line,
            key: key.to_string(),
            value: value.map(str::to_string),
            left,
        });
    }
}

pub(super) fn unclaimed(line: usize, key: Option<&str>, left: usize) {
    if line != 0
        && let Some(key) = key
    {
        record(Event::Unclaimed {
            line,
            key: key.to_string(),
            left,
        });
    }
}

pub(super) fn note(what: &str) {
    if LISTENING.get() {
        record(Event::Note(what.to_string()));
    }
}

/// Runs one of the guarded readers on what it was given.
pub(super) fn reading<T>(
    reader: Reader,
    what: &str,
    read: impl FnOnce() -> Option<T>,
) -> Option<T> {
    if !LISTENING.get() {
        return read();
    }
    let enter = record(Event::Enter(reader, what.to_string())) - 1;
    let out = read();
    record(Event::Exit {
        enter,
        read: out.is_some(),
    });
    out
}
