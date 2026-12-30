//! A line of the agent's or of an engine's own log, as
//! `tracing_subscriber::fmt` writes it: read back into what the gateway's own
//! lines are made of, so that the same rules hold for what it may say.

use super::clean::{field, words};
use super::{CUT, ERROR, INFO, WARN, ours};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

/// What a line says.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Heard {
    pub(super) level: u8,
    /// Which part of which program said it.
    pub(super) target: String,
    pub(super) message: String,
    /// The fields behind it, as they were written, up to one of [`CUT`].
    pub(super) fields: String,
}

/// Reads a line of a part's log. `None` for one that is none of this
/// repository's own, whose words nobody here answers for. That it is a line of
/// that log at all, and not somebody's words behind a line break, the supervisor
/// has seen to (`baylee_worker::log::MARK_ENV`).
pub(super) fn read(line: &str) -> Option<Heard> {
    let line = plain(line);
    let (at, rest) = line.trim_start().split_once(' ')?;
    OffsetDateTime::parse(at, &Rfc3339).ok()?;
    let (level, rest) = rest.trim_start().split_once(' ')?;
    let level = match level {
        "ERROR" => ERROR,
        "WARN" => WARN,
        "INFO" => INFO,
        _ => return None,
    };
    let (target, said) = rest.trim_start().split_once(": ")?;
    let named = target
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"_:".contains(&byte));
    if !named || !ours(target) {
        return None;
    }
    let (message, fields) = said.split_at(fields_from(said));
    Some(Heard {
        level,
        target: target.to_owned(),
        message: message.to_owned(),
        fields: shown(fields).to_owned(),
    })
}

/// `line` without the colours a terminal would show.
fn plain(line: &str) -> String {
    let mut plain = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(char) = chars.next() {
        if char == '\u{1b}' {
            // `ESC [ 32 m`: up to its letter.
            let _ = chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            plain.push(char);
        }
    }
    plain
}

/// Where the fields begin behind the message.
fn fields_from(said: &str) -> usize {
    let first = words(said).find(|(_, word)| field(word).is_some());
    first.map_or(said.len(), |(at, _)| at.saturating_sub(1))
}

/// `fields` up to the first that is left out: where its value ends cannot be
/// told for certain, so nothing behind it is shown either.
fn shown(fields: &str) -> &str {
    let hidden = |name: &str| CUT.contains(&name) || name.starts_with("log.");
    let first = words(fields).find(|(_, word)| field(word).is_some_and(hidden));
    fields[..first.map_or(fields.len(), |(at, _)| at)].trim_end()
}
