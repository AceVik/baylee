//! More in the log for a while: an administrator raises one part of this gateway
//! to `debug` for an hour at most, and it falls back by itself, with a restart too.
//!
//! The parts are a closed list of this crate's own modules, whose `debug` lines
//! name a refusal by its kind and no person, ticket, key or frame
//! (`docs/protocol.md` §"What the gateway logs"). The transports (`rmcp`,
//! `tungstenite`), which could write out what they carry, and the database's
//! layer, which writes out its statements, are none of them. What the operator
//! set with `RUST_LOG` stands: a part is added to it and taken away again. The log
//! the administrators read ([`crate::logring`]) has the same lines meanwhile.

use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use parking_lot::Mutex;
use time::OffsetDateTime;
use tracing::{Level, Metadata};
use tracing_subscriber::{EnvFilter, Registry, reload};

use crate::Shared;

/// The most minutes one lasts; `OrderClaim`'s own bound is the same.
const MOST: u16 = 60;

/// A part of this gateway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// All of it.
    Gateway,
    /// Rooms, games and their engines, the Tower and the Adventure.
    Play,
    /// Friends and chat.
    Chat,
    /// The link to Baylee Central, sign-ins from there and ranked games.
    Central,
    /// The seat agents and their language models.
    Models,
}

impl Part {
    pub(crate) const ALL: [Self; 5] = [
        Self::Gateway,
        Self::Play,
        Self::Chat,
        Self::Central,
        Self::Models,
    ];

    /// What an order and the page call it.
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Gateway => "gateway",
            Self::Play => "play",
            Self::Chat => "chat",
            Self::Central => "central",
            Self::Models => "models",
        }
    }

    /// The part called `key`.
    pub(crate) fn of(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.key() == key)
    }

    /// The modules that write its lines.
    const fn modules(self) -> &'static [&'static str] {
        match self {
            Self::Gateway => &["baylee_gateway"],
            Self::Play => &[
                "baylee_gateway::engine",
                "baylee_gateway::keep",
                "baylee_gateway::chair",
                "baylee_gateway::routes",
                "baylee_gateway::tower",
                "baylee_gateway::world",
            ],
            Self::Chat => &["baylee_gateway::social"],
            Self::Central => &["baylee_gateway::central", "baylee_gateway::ranked"],
            Self::Models => &["baylee_gateway::seathost"],
        }
    }

    /// The filter that has it beside what the operator set.
    fn filter(self, usual: &str) -> EnvFilter {
        // Without a word of the operator's a filter writes errors, and one with a
        // directive writes only what that names.
        let mut said = match usual.trim() {
            "" => "error".to_owned(),
            set => set.to_owned(),
        };
        for module in self.modules() {
            said.push(',');
            said.push_str(module);
            said.push_str("=debug");
        }
        EnvFilter::new(said)
    }
}

/// The part that is raised, by its place in [`Part::ALL`] and one more; 0 for none.
/// The process has one log, and its filters are asked for every line.
static MORE: AtomicU8 = AtomicU8::new(0);

fn now_more(part: Option<Part>) {
    let at = part.and_then(|part| Part::ALL.iter().position(|of| *of == part));
    let at = at.and_then(|at| u8::try_from(at + 1).ok()).unwrap_or(0);
    MORE.store(at, Ordering::Relaxed);
}

/// Whether a part is raised.
pub(crate) fn anything_more() -> bool {
    MORE.load(Ordering::Relaxed) != 0
}

/// Whether `about` is a line that is written because its part is raised.
pub(crate) fn more(about: &Metadata<'_>) -> bool {
    let at = usize::from(MORE.load(Ordering::Relaxed));
    let part = at.checked_sub(1).and_then(|at| Part::ALL.get(at));
    *about.level() == Level::DEBUG
        && part.is_some_and(|part| {
            let of = |module: &&str| {
                let rest = about.target().strip_prefix(*module);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
            };
            part.modules().iter().any(of)
        })
}

/// The part that is raised, and until when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Raised {
    pub(crate) part: Part,
    pub(crate) until: OffsetDateTime,
}

/// The log's filter, and what of it is raised now.
pub(crate) struct LogDetail {
    filter: reload::Handle<EnvFilter, Registry>,
    /// What the operator set.
    usual: String,
    raised: Mutex<Option<Raised>>,
}

impl LogDetail {
    /// The filter the log begins with, from the operator's `RUST_LOG`, and the
    /// hand on it.
    pub(crate) fn new(usual: Option<String>) -> (reload::Layer<EnvFilter, Registry>, Self) {
        let usual = usual.unwrap_or_default();
        let (layer, filter) = reload::Layer::new(EnvFilter::new(&usual));
        let detail = Self {
            filter,
            usual,
            raised: Mutex::new(None),
        };
        (layer, detail)
    }

    /// What is raised now.
    pub(crate) fn raised(&self) -> Option<Raised> {
        *self.raised.lock()
    }

    /// Raises `part` until `until`, in place of what is raised. `false` where the
    /// log takes no other filter any more.
    fn raise(&self, part: Part, until: OffsetDateTime) -> bool {
        let mut raised = self.raised.lock();
        // Before the other filter is taken, since that asks every filter anew.
        now_more(Some(part));
        let taken = self.filter.reload(part.filter(&self.usual)).is_ok();
        if taken {
            *raised = Some(Raised { part, until });
        } else {
            now_more(raised.map(|raised| raised.part));
        }
        taken
    }

    /// Falls back to what the operator set, unless something else was raised
    /// since `of`.
    fn fall_back(&self, of: Raised) -> bool {
        let mut raised = self.raised.lock();
        let still = *raised == Some(of);
        if still {
            now_more(None);
            let _ = self.filter.reload(EnvFilter::new(&self.usual));
            *raised = None;
        }
        still
    }
}

/// Raises `part` for `minutes` and has it fall back then. `false` where it was
/// not taken.
pub(crate) fn raise(state: &Shared, part: Part, minutes: u16) -> bool {
    let minutes = minutes.clamp(1, MOST);
    let lasts = Duration::from_secs(u64::from(minutes) * 60);
    let until = OffsetDateTime::now_utc() + lasts;
    if !state.log.raise(part, until) {
        return false;
    }
    let state = state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(lasts).await;
        if state.log.fall_back(Raised { part, until }) {
            tracing::info!(part = part.key(), "the log says as much as before again");
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_subscriber::layer::SubscriberExt as _;

    /// What of a chat's `debug`, a seat agent's `debug`, the store's `debug` and
    /// the store's `error` would be written now.
    fn written() -> [bool; 4] {
        use tracing::{Level, enabled};
        [
            enabled!(target: "baylee_gateway::social", Level::DEBUG),
            enabled!(target: "baylee_gateway::seathost", Level::DEBUG),
            enabled!(target: "sqlx::query", Level::DEBUG),
            enabled!(target: "sqlx::query", Level::ERROR),
        ]
    }

    #[test]
    fn a_part_is_raised_and_falls_back() {
        for (part, usual, then) in [
            (Part::Chat, "info", [true, false, false, true]),
            (Part::Models, "info", [false, true, false, true]),
            // An operator who asked for nothing goes on reading every error.
            (Part::Gateway, "", [true, true, false, true]),
        ] {
            let (layer, log) = LogDetail::new(Some(usual.to_owned()));
            tracing::subscriber::with_default(tracing_subscriber::registry().with(layer), || {
                let before = written();
                assert_eq!(before, [false, false, false, true]);
                let until = OffsetDateTime::UNIX_EPOCH;
                assert!(log.raise(part, until));
                assert_eq!(written(), then, "{part:?}");
                // The end of one that was raised before it ends nothing.
                let earlier = until - Duration::from_secs(1);
                assert!(!log.fall_back(Raised {
                    part,
                    until: earlier
                }));
                assert_eq!(written(), then);
                assert!(log.fall_back(Raised { part, until }));
                assert_eq!(written(), before);
                assert_eq!(log.raised(), None);
            });
        }
    }

    /// What could write out what it carries is in no part.
    #[test]
    fn only_this_crate_s_own_modules_are_raised() {
        for part in Part::ALL {
            assert_eq!(Part::of(part.key()), Some(part));
            for module in part.modules() {
                assert!(module.starts_with("baylee_gateway"), "{module}");
            }
        }
        for none in ["", "sqlx", "rmcp", "tungstenite", "baylee_gateway"] {
            assert_eq!(Part::of(none), None, "{none}");
        }
    }
}
