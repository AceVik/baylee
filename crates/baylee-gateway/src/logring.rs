//! The gateway's own log for its administrators: the last lines in memory
//! ([`ring`]), and warnings and errors in the store for a week
//! (`baylee_db::manage::log`), so that a restart leaves its reason behind.
//!
//! What a line may say is what the gateway logs anyway (`docs/privacy.md`
//! §"Logs"), and less: only the lines of this repository's own
//! programs are taken, whose words are ours to answer for (the agent and its
//! engines among them where a supervisor runs them: [`heard()`]), never those of
//! `baylee_gateway::audit`, which name accounts; a field that would name a
//! person, an address or a key is left out ([`CUT`]); and what looks like an
//! address, an e-mail, a key or a place on a disk inside the words is blotted
//! out ([`clean`](mod@clean)). The last is a second net, not a licence to log
//! one.
//!
//! Nobody outside can push out what matters by having the gateway say something
//! often: what comes again and again is counted ([`repeats`]), and each level
//! and each part has a share of its own in memory ([`ring`]) and in the store
//! ([`store`]).
//!
//! The ring is the queue of what the store is still to get: a store that is
//! away costs nothing but the lines the ring has let go of by then, and the
//! writer's own trouble is told to the process' log alone.

use std::fmt::Write as _;
use std::sync::{Arc, LazyLock};

use baylee_db::manage::log::LONGEST;
use parking_lot::Mutex;
use time::OffsetDateTime;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Metadata, Subscriber};
use tracing_subscriber::layer::{Context, Layer};

use crate::faults;

mod clean;
mod heard;
mod repeats;
mod ring;
mod store;

pub(crate) use clean::clean as blotted;
use clean::{clean, clean_fields};
pub(crate) use store::settle;

/// The fields that are left out.
const CUT: [&str; 14] = [
    "account",
    "addr",
    "address",
    "authorization",
    "display_name",
    "email",
    "ip",
    "key",
    "password",
    "peer",
    "secret",
    "ticket",
    "token",
    "username",
];
/// How grave a line is, as the store numbers it.
pub(crate) const ERROR: u8 = 1;
/// A warning.
pub(crate) const WARN: u8 = 2;
/// Everything else that is told.
pub(crate) const INFO: u8 = 3;

/// A line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    /// When, in microseconds since 1970; no two lines have the same.
    pub(crate) at: i64,
    /// [`ERROR`], [`WARN`] or [`INFO`].
    pub(crate) level: u8,
    /// Which part of the program said it.
    pub(crate) part: Arc<str>,
    /// What.
    pub(crate) said: Arc<str>,
}

/// What was said lately: the lines, how often what is not among them came, and
/// up to which line of each level the store has them.
#[derive(Default)]
struct Log {
    ring: ring::Ring,
    repeats: repeats::Repeats,
    written: [i64; 2],
}

impl Log {
    /// Takes a line whose kind is `words`, or counts it where there were so many
    /// of them.
    fn keep(&mut self, now: i64, (level, part): (u8, &str), words: &str, said: &str) {
        self.tell(now);
        if self.repeats.whole(now, level, part, words) {
            self.ring.take(now, level, part, said);
        }
    }

    /// Takes the counts that are due.
    fn tell(&mut self, now: i64) {
        let due = self.repeats.due(now);
        self.told(now, due);
    }

    /// Takes every count there is: nobody will ask for them later.
    fn tell_all(&mut self, now: i64) {
        let all = self.repeats.all(now);
        self.told(now, all);
    }

    fn told(&mut self, now: i64, told: Vec<repeats::Told>) {
        for (level, part, said) in told {
            self.ring.take(now, level, &part, &said);
        }
    }

    /// The next lines of `level` the store does not have yet, the oldest first.
    fn unwritten(&self, level: u8) -> Vec<Line> {
        let written = self.written[usize::from(level - ERROR)];
        self.ring.after(level, written, store::AT_ONCE)
    }

    fn wrote(&mut self, level: u8, last: i64) {
        self.written[usize::from(level - ERROR)] = last;
    }
}

/// The process has one log.
static LOG: LazyLock<Mutex<Log>> = LazyLock::new(Mutex::default);

/// What takes the lines, behind [`taken`].
pub(crate) struct Keeps;

/// Whether the line or the place in the program `about` is one for the ring.
pub(crate) fn taken(about: &Metadata<'_>) -> bool {
    *about.level() <= Level::INFO
        && ours(about.target())
        && !about
            .target()
            .starts_with(concat!(module_path!(), "::store"))
}

/// Whether what `target` says is this repository's own words, and none of the
/// audit's.
fn ours(target: &str) -> bool {
    let audit = target
        .strip_prefix("baylee_gateway::audit")
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"));
    target.starts_with("baylee_") && !audit
}

impl<S: Subscriber> Layer<S> for Keeps {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let about = event.metadata();
        if !taken(about) {
            return;
        }
        let level = match *about.level() {
            Level::ERROR => ERROR,
            Level::WARN => WARN,
            _ => INFO,
        };
        let mut words = Words::default();
        event.record(&mut words);
        keep(level, about.target(), &words.message, &words.fields);
    }
}

/// Takes a line, and counts what is grave.
fn keep(level: u8, target: &str, message: &str, fields: &str) {
    let message = clean(message);
    let words = faults::fixed(&message);
    if level <= WARN {
        faults::said(level, target, &words);
    }
    let said = short(&(message + &clean_fields(fields)));
    LOG.lock().keep(micros(), (level, target), &words, &said);
}

/// Now, in microseconds since 1970.
fn micros() -> i64 {
    let now = OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000;
    i64::try_from(now).unwrap_or(i64::MAX)
}

/// Takes a line of the log of a part the supervisor runs beside this gateway, by
/// the same rules as one of its own ([`heard::read`]).
pub(crate) fn heard(line: &str) {
    if let Some(line) = heard::read(line) {
        keep(line.level, &line.target, &line.message, &line.fields);
    }
}

/// What a line says: its words, and its fields behind them.
#[derive(Default)]
struct Words {
    message: String,
    fields: String,
}

/// Writes no more than a line may hold, and gives up there: a value may be of
/// any length.
struct Bounded<'a>(&'a mut String);

impl std::fmt::Write for Bounded<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        if self.0.len() + text.len() > LONGEST * 2 {
            return Err(std::fmt::Error);
        }
        self.0.push_str(text);
        Ok(())
    }
}

impl Words {
    fn put(&mut self, field: &Field, value: std::fmt::Arguments<'_>) {
        // One that is too long ends where it is.
        let _ = match field.name() {
            "message" => Bounded(&mut self.message).write_fmt(value),
            name if CUT.contains(&name) || name.starts_with("log.") => Ok(()),
            name => Bounded(&mut self.fields)
                .write_fmt(format_args!(" {name}="))
                .and_then(|()| Bounded(&mut self.fields).write_fmt(value)),
        };
    }
}

impl Visit for Words {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.put(field, format_args!("{value}"));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.put(field, format_args!("{value:?}"));
    }
}

/// At most [`LONGEST`] characters of `said`, and never none.
fn short(said: &str) -> String {
    let said: String = said.trim().chars().take(LONGEST).collect();
    if said.is_empty() { "–".into() } else { said }
}

/// What a page of the log asks for.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sought {
    pub(crate) after: Option<i64>,
    pub(crate) part: Option<String>,
    pub(crate) forward: bool,
    /// The least grave there is to be.
    pub(crate) level: u8,
    /// Words to be found, in small letters.
    pub(crate) find: Option<String>,
    /// Only what is older than this line.
    pub(crate) before: Option<i64>,
}

/// The newest `most` lines in memory that are `sought`, the newest first, and
/// since when all that are as grave are there.
pub(crate) fn page(sought: &Sought, most: usize) -> (Vec<Line>, Option<i64>) {
    // Not looked through under the lock: whoever logs would wait for it.
    let (lines, whole) = {
        let mut log = LOG.lock();
        log.tell(micros());
        log.ring.all(sought.level)
    };
    (of(&lines, sought, most), whole)
}

fn of(lines: &[Line], sought: &Sought, most: usize) -> Vec<Line> {
    let found = |line: &&Line| {
        line.level <= sought.level
            && sought.before.is_none_or(|before| line.at < before)
            && sought.after.is_none_or(|after| line.at > after)
            && sought
                .part
                .as_deref()
                .is_none_or(|part| line.part.as_ref() == part)
            && sought.find.as_ref().is_none_or(|find| {
                let whole = format!("{} {}", line.part, line.said);
                whole.to_lowercase().contains(find)
            })
    };
    let selected = lines.iter().filter(found);
    if sought.forward {
        selected.take(most).cloned().collect()
    } else {
        selected.rev().take(most).cloned().collect()
    }
}

/// Split only what survived the original field filter and blotting.
pub(crate) fn fields(said: &str) -> (String, std::collections::BTreeMap<String, String>) {
    let mut fields = std::collections::BTreeMap::new();
    let mut end = said.len();
    let starts: Vec<_> = clean::words(said)
        .filter_map(|(at, word)| clean::field(word).map(|name| (at, name)))
        .collect();
    for (at, name) in starts.into_iter().rev() {
        if !CUT.contains(&name) {
            fields.insert(
                name.to_owned(),
                said[at + name.len() + 1..end].trim().to_owned(),
            );
        }
        end = at;
    }
    (said[..end].trim_end().to_owned(), fields)
}

/// Writes what is grave to the store for as long as the process runs.
pub(crate) fn spawn(state: crate::Shared) {
    told_of_panics();
    store::spawn(state);
}

/// Has a panic say in the log where it was. What it was about is on the
/// process' error output alone: it may hold a value.
fn told_of_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |about| {
        before(about);
        // One while the ring is held would wait for itself.
        if LOG.try_lock().is_some() {
            let place = about.location().map_or("", std::panic::Location::file);
            let place = baylee_worker::source(place);
            tracing::error!("a part of the gateway broke off in {place}");
        }
    }));
}

/// The moment of `at`, microseconds since 1970.
pub(crate) fn moment(at: i64) -> Option<OffsetDateTime> {
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(at) * 1_000).ok()
}

#[cfg(test)]
mod tests;
