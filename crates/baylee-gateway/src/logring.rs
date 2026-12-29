//! The gateway's own log for its administrators: the last [`MOST`] lines in
//! memory, and warnings and errors in the store for a week
//! (`baylee_db::manage::log`), so that a restart leaves its reason behind.
//!
//! What a line may say is what the gateway logs anyway (`docs/privacy.md`
//! §"Logs"), and less: only the lines of this repository's own
//! programs are taken, whose words are ours to answer for (the agent and its
//! engines among them where a supervisor runs them: [`heard()`]), never those of
//! `baylee_gateway::audit`, which name accounts; a field that would name a
//! person, an address or a key is left out ([`CUT`]); and what looks like an
//! address, an e-mail or a key inside the words is blotted out ([`clean`]). The
//! last is a second net, not a licence to log one.
//!
//! The ring is the queue of what the store is still to get: a store that is
//! away costs nothing but the lines the ring has let go of by then, and the
//! writer's own trouble is told to the process' log alone.

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use baylee_db::manage::log::{self, LONGEST};
use parking_lot::Mutex;
use time::OffsetDateTime;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Metadata, Subscriber};
use tracing_subscriber::layer::{Context, Layer};

use crate::faults;

mod heard;

/// How many lines are kept in memory, and how many bytes of them.
const MOST: usize = 20_000;
const MOST_BYTES: usize = 8 << 20;
/// How often what is grave is written to the store, how many lines at once and
/// on one day. The rest is in the ring and is counted ([`faults`]).
const WRITE_EVERY: Duration = Duration::from_secs(5);
const AT_ONCE: usize = 100;
const A_DAY: usize = 20_000;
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
/// What stands where something was blotted out.
const BLOT: &str = "[…]";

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

/// The last lines, the newest at the end.
#[derive(Default)]
struct Ring {
    lines: VecDeque<Line>,
    bytes: usize,
    last: i64,
    /// Up to which line the store has what is grave.
    written: i64,
}

impl Ring {
    fn take(&mut self, now: i64, level: u8, part: &str, said: &str) {
        self.last = now.max(self.last + 1);
        self.bytes += said.len();
        self.lines.push_back(Line {
            at: self.last,
            level,
            part: part.into(),
            said: said.into(),
        });
        while self.lines.len() > MOST || self.bytes > MOST_BYTES {
            let Some(gone) = self.lines.pop_front() else {
                break;
            };
            self.bytes -= gone.said.len();
        }
    }

    /// What is grave and the store does not have yet, the oldest first.
    fn unwritten(&self) -> Vec<Line> {
        let from = self.lines.partition_point(|line| line.at <= self.written);
        self.lines
            .range(from..)
            .filter(|line| line.level <= WARN)
            .take(AT_ONCE)
            .cloned()
            .collect()
    }
}

/// The process has one log, so there is one ring.
static RING: LazyLock<Mutex<Ring>> = LazyLock::new(Mutex::default);

/// What takes the lines, behind [`taken`].
pub(crate) struct Keeps;

/// Whether the line or the place in the program `about` is one for the ring.
pub(crate) fn taken(about: &Metadata<'_>) -> bool {
    *about.level() <= Level::INFO && ours(about.target()) && about.target() != module_path!()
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
    if level <= WARN {
        faults::said(level, target, &message);
    }
    let said = short(&(message + &clean(fields)));
    let now = OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000;
    let now = i64::try_from(now).unwrap_or(i64::MAX);
    RING.lock().take(now, level, target, &said);
}

/// Takes a line of the log of `part`, which the supervisor runs beside this
/// gateway, by the same rules as one of its own ([`heard::read`]).
pub(crate) fn heard(part: &str, line: &str) {
    if let Some(line) = heard::read(part, line) {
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

/// `text` in one line, without what looks like an address, an e-mail or a key.
fn clean(text: &str) -> String {
    let parts = |c: char| c.is_whitespace() || c.is_control() || "()[]{}<>\"'`,;=|".contains(c);
    let mut clean = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.find(parts).unwrap_or(rest.len());
        let (word, behind) = rest.split_at(end);
        clean.push_str(if private(word) { BLOT } else { word });
        let mut chars = behind.chars();
        if let Some(between) = chars.next() {
            clean.push(if between.is_whitespace() || between.is_control() {
                ' '
            } else {
                between
            });
        }
        rest = chars.as_str();
    }
    clean
}

/// Whether `word` looks like an address, an e-mail or a key.
fn private(word: &str) -> bool {
    let bare = word.trim_matches(['.', ':', '!', '?', '/']);
    // `::` alone is an address, and a way through a program too.
    let address = bare.parse::<SocketAddr>().is_ok()
        || (bare.len() > 2 && bare.parse::<IpAddr>().is_ok())
        || word.contains("://")
        || (bare.contains('@') && !bare.starts_with('@'));
    address || word.split(['/', '.', ':', '&', '?']).any(key)
}

/// Whether `run` is long and mixed as no word is: a key, a token or a digest.
/// An id is none.
fn key(run: &str) -> bool {
    let id = run.len() == 36 && uuid::Uuid::try_parse(run).is_ok();
    if run.len() < 32 || id {
        return false;
    }
    let any = |of: fn(&u8) -> bool| run.bytes().any(|byte| of(&byte));
    let plain = run
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"-_+%".contains(&byte));
    let hex = run.bytes().all(|byte| byte.is_ascii_hexdigit());
    let mixed =
        any(u8::is_ascii_lowercase) && any(u8::is_ascii_uppercase) && any(u8::is_ascii_digit);
    plain && (hex || mixed)
}

/// What a page of the log asks for.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sought {
    /// The least grave there is to be.
    pub(crate) level: u8,
    /// Words to be found, in small letters.
    pub(crate) find: Option<String>,
    /// Only what is older than this line.
    pub(crate) before: Option<i64>,
}

/// The newest `most` lines of the ring that are `sought`, the newest first, and
/// when its oldest line was written.
pub(crate) fn page(sought: &Sought, most: usize) -> (Vec<Line>, Option<i64>) {
    // Not looked through under the lock: whoever logs would wait for it.
    let (lines, oldest) = {
        let ring = RING.lock();
        let oldest = ring.lines.front().map(|line| line.at);
        (ring.lines.iter().cloned().collect::<Vec<_>>(), oldest)
    };
    (of(&lines, sought, most), oldest)
}

fn of(lines: &[Line], sought: &Sought, most: usize) -> Vec<Line> {
    let found = |line: &&Line| {
        line.level <= sought.level
            && sought.before.is_none_or(|before| line.at < before)
            && sought.find.as_ref().is_none_or(|find| {
                let whole = format!("{} {}", line.part, line.said);
                whole.to_lowercase().contains(find)
            })
    };
    lines
        .iter()
        .rev()
        .filter(found)
        .take(most)
        .cloned()
        .collect()
}

/// Writes what is grave to the store, and what went wrong to its day, for as
/// long as the process runs.
pub(crate) fn spawn(state: crate::Shared) {
    told_of_panics();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(WRITE_EVERY);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut today = (OffsetDateTime::now_utc().date(), 0);
        let mut well = true;
        loop {
            interval.tick().await;
            let wrote = write(&state, &mut today).await;
            let wrote = faults::write(&state).await.and(wrote);
            // Told once, and here alone: a line about it would be the next one
            // that cannot be written.
            if let Err(why) = &wrote
                && well
            {
                tracing::warn!("warnings and errors cannot be kept in the store: {why}");
            }
            well = wrote.is_ok();
        }
    });
}

/// Writes what is left when the gateway stops; a store that is away holds that
/// up for no longer than a moment.
pub(crate) async fn settle(state: &crate::Shared) {
    let mut today = (OffsetDateTime::now_utc().date(), 0);
    let writes = async {
        let lines = write(state, &mut today).await;
        faults::write(state).await.and(lines)
    };
    let _ = tokio::time::timeout(Duration::from_secs(2), writes).await;
}

/// Has a panic say in the log where it was. What it was about is on the
/// process' error output alone: it may hold a value.
fn told_of_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |about| {
        before(about);
        // One while the ring is held would wait for itself.
        if RING.try_lock().is_some() {
            let place = about.location().map_or("", std::panic::Location::file);
            tracing::error!("a part of the gateway broke off in {place}");
        }
    }));
}

/// Writes the next lines, unless there were enough of them today.
async fn write(
    state: &crate::Shared,
    (day, count): &mut (time::Date, usize),
) -> Result<(), sea_orm::DbErr> {
    let lines = RING.lock().unwritten();
    let Some(last) = lines.last().map(|line| line.at) else {
        return Ok(());
    };
    let now = OffsetDateTime::now_utc().date();
    if *day != now {
        (*day, *count) = (now, 0);
    }
    if *count < A_DAY {
        let kept: Vec<log::Line> = lines.iter().filter_map(stored).collect();
        log::keep(&state.db, &kept).await?;
        *count += kept.len();
    }
    RING.lock().written = last;
    Ok(())
}

fn stored(line: &Line) -> Option<log::Line> {
    Some(log::Line {
        at: moment(line.at)?,
        level: line.level.into(),
        part: line.part.chars().take(80).collect(),
        said: line.said.to_string(),
    })
}

/// The moment of `at`, microseconds since 1970.
pub(crate) fn moment(at: i64) -> Option<OffsetDateTime> {
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(at) * 1_000).ok()
}

#[cfg(test)]
mod tests;
