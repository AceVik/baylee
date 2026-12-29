//! What the gateway cannot do itself, for an administrator who orders it: an
//! update looked for, installed, held back or taken back, a part started anew,
//! a backup made. The gateway faces the internet and starts no program, so it
//! asks whoever does ([`Hands`]) with a file and reads the answer from another
//! (`baylee_companions::order`).
//!
//! Whoever takes the order looks at everything again and counts by the hour.
//! What is refused stands on the page with its reason until the next order
//! ([`ManageHands::refused`]): that a release was withdrawn, say, is learned
//! only by asking.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use baylee_companions::order::{self, Answer, Order, Refused, Restarts, What};
use serde::Serialize;
use time::OffsetDateTime;

use super::backup::Known;
use crate::admin::Refusal;
use crate::blocks::iso;
use crate::{Shared, err};

/// How long whoever takes the orders has for an answer. Before it says that a
/// release may be gone back to, the supervisor asks GitHub.
const ANSWERS_WITHIN: Duration = Duration::from_secs(20);
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// Who carries out what the gateway cannot, beside the supervisor there may be.
#[derive(Default)]
pub(crate) struct Hands {
    /// The two directories of a server's helper (`BAYLEE_HOST_ORDERS`).
    helper: Option<PathBuf>,
    /// One order at a time: there is one file for it.
    turn: Arc<tokio::sync::Mutex<()>>,
    refused: parking_lot::Mutex<Option<OrderRefused>>,
}

impl Hands {
    /// `helper` is `BAYLEE_HOST_ORDERS`.
    ///
    /// # Errors
    /// A sentence for the operator where it is no absolute path; the gateway
    /// does not start.
    pub(crate) fn from_env(helper: Option<&str>) -> Result<Self, String> {
        let helper = helper
            .map(str::trim)
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from);
        if let Some(dir) = &helper
            && !dir.is_absolute()
        {
            return Err(format!(
                "BAYLEE_HOST_ORDERS: {} is no absolute path",
                dir.display()
            ));
        }
        Ok(Self {
            helper,
            ..Self::default()
        })
    }

    /// Where the helper takes orders and where it answers, if one is set up.
    fn helper(&self) -> Option<Way> {
        let dir = self.helper.as_deref()?;
        let way = Way {
            orders: dir.join("in"),
            answers: dir.join("out"),
        };
        way.orders.is_dir().then_some(way)
    }
}

/// Where an order is put and where its answer lies.
struct Way {
    orders: PathBuf,
    answers: PathBuf,
}

/// What can be ordered here of whoever starts this gateway's programs.
/// @openapi
#[derive(Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each says one thing of the server and none rules another out"
)]
pub(crate) struct ManageHands {
    /// @description The parts that can be started anew: `agent` (with the
    /// engines, the gateway around it) and `gateway`; empty where nobody here
    /// takes such an order.
    restarts: Vec<&'static str>,
    /// @description Whether a restart waits for the games it would end. Where it
    /// does not, it is refused while there are any.
    waits: bool,
    /// @description Whether updates can be looked for, installed, held back and
    /// taken back.
    updates: bool,
    /// @description Whether a backup can be started.
    backup: bool,
    /// @description Whether this server has a service that makes backups, as
    /// its helper says; `null` where nobody says.
    backup_unit: Option<bool>,
    /// @description Whether the server's helper is to say how the backups stand
    /// and has not yet: nothing is known of them then, for better or worse.
    backup_awaited: bool,
    /// @description Since when a backup is being made.
    /// @openapi format: date-time
    backup_since: Option<String>,
    /// @description The games running now.
    running: usize,
    /// @description Of them, those a restart waits for: it would end them, or
    /// they are ranked matches or have a language model at the table.
    waited_for: usize,
    /// @description The last of these orders, where it was refused.
    refused: Option<OrderRefused>,
}

/// An order whoever starts this gateway's programs did not carry out.
/// @openapi
#[derive(Clone, Serialize)]
pub(crate) struct OrderRefused {
    /// @description When.
    /// @openapi format: date-time
    at: String,
    /// @description The order's word.
    order: &'static str,
    /// @description Why not; more may follow.
    /// @openapi enum: [unknown, busy, operator, off, built, barred, failed, withdrawn, gone, unreachable, games, often, disk, silent]
    why: &'static str,
}

/// What can be ordered now.
pub(super) fn hands(state: &Shared, backups: Known) -> ManageHands {
    let supervised = state.supervised.is_some();
    let helper = state.manage.hands.helper().is_some();
    let on_agents = state.agents.lock().games();
    let restart = crate::keep::Restart::now(state);
    ManageHands {
        restarts: if supervised || helper {
            vec!["agent", "gateway"]
        } else {
            Vec::new()
        },
        waits: supervised,
        updates: supervised,
        backup: helper && backups.unit != Some(false),
        backup_unit: backups.unit,
        backup_awaited: backups.awaited,
        backup_since: backups.since,
        running: restart.running,
        waited_for: restart.waited_for(on_agents),
        refused: state.manage.hands.refused.lock().clone(),
    }
}

const fn word(what: &What) -> &'static str {
    match what {
        What::Look => "look_for_update",
        What::Install { .. } => "install_update",
        What::Hold { .. } => "hold_update",
        What::Back { .. } => "go_back",
        What::Restart { .. } => "restart_part",
        What::Backup => "start_backup",
    }
}

/// The part `name`, started anew.
pub(in crate::manage) async fn restart(state: &Shared, name: &str) -> Result<(), Refusal> {
    let part = match name {
        "agent" => Restarts::Agent,
        "gateway" => Restarts::Gateway,
        _ => return Err(err(StatusCode::NOT_FOUND, "no such part is started here")),
    };
    give(state, What::Restart { part }).await
}

/// What `what` makes of the version `version`.
pub(in crate::manage) async fn version(
    state: &Shared,
    version: &str,
    what: fn(semver::Version) -> What,
) -> Result<(), Refusal> {
    let version = semver::Version::parse(version)
        .map_err(|_| err(StatusCode::NOT_FOUND, "there is no such version"))?;
    give(state, what(version)).await
}

/// Has `what` carried out by whoever takes such orders here, and waits for the
/// answer: it is done, or on its way.
pub(in crate::manage) async fn give(state: &Shared, what: What) -> Result<(), Refusal> {
    let hands = &state.manage.hands;
    let supervisor = state.supervised.as_ref().map(|supervised| Way {
        orders: supervised.run().to_owned(),
        answers: supervised.run().to_owned(),
    });
    let way = match &what {
        What::Backup => hands.helper(),
        What::Restart { .. } => supervisor.or_else(|| hands.helper()),
        _ => supervisor,
    };
    // Where the helper says that there is nothing to start, it is not asked.
    let nothing = what == What::Backup && super::backup::known().await.unit == Some(false);
    let Some(way) = way.filter(|_| !nothing) else {
        return Err(err(StatusCode::NOT_FOUND, "nobody here can carry that out"));
    };
    // Held by the thread that waits, which goes on where the caller is gone.
    let Ok(turn) = hands.turn.clone().try_lock_owned() else {
        return Err(err(
            StatusCode::CONFLICT,
            "another order is just being carried out",
        ));
    };
    let word = word(&what);
    let came = tokio::task::spawn_blocking(move || {
        let _turn = turn;
        ask(&way, what)
    })
    .await
    .unwrap_or(Came::Silent);
    let (why, refusal) = match came {
        Came::Done => {
            *hands.refused.lock() = None;
            return Ok(());
        }
        Came::Refused(why) => refused(why),
        Came::Silent => (
            "silent",
            err(
                StatusCode::SERVICE_UNAVAILABLE,
                "whoever starts this gateway's programs took no order",
            ),
        ),
        // It has the order: the audit's line stays without an end.
        Came::Open => (
            "silent",
            err(
                StatusCode::GATEWAY_TIMEOUT,
                "whoever starts this gateway's programs has not answered yet",
            ),
        ),
    };
    *hands.refused.lock() = Some(OrderRefused {
        at: iso(OffsetDateTime::now_utc()),
        order: word,
        why,
    });
    Err(refusal)
}

/// What came of an order.
#[derive(Debug, PartialEq, Eq)]
enum Came {
    Done,
    Refused(Refused),
    /// Nobody took it, and nobody will: it is not there any more.
    Silent,
    /// Somebody took it and said nothing.
    Open,
}

fn ask(way: &Way, what: What) -> Came {
    ask_within(way, what, ANSWERS_WITHIN)
}

fn ask_within(way: &Way, what: What, within: Duration) -> Came {
    let id = uuid::Uuid::now_v7().to_string();
    let order = Order {
        id: id.clone(),
        what,
    };
    if let Err(e) = order.put(&way.orders) {
        tracing::error!("an order could not be put down: {e}");
        return Came::Silent;
    }
    let until = Instant::now() + within;
    loop {
        if let Some(answer) = Answer::to(&id, &way.answers) {
            return answer.refused.map_or(Came::Done, Came::Refused);
        }
        if Instant::now() >= until {
            return withdrawn(&way.orders);
        }
        std::thread::sleep(LOOKS_EVERY);
    }
}

/// Takes the order back, which nobody may carry out an hour later.
fn withdrawn(orders: &Path) -> Came {
    match std::fs::remove_file(orders.join(order::ORDER)) {
        Ok(()) => Came::Silent,
        Err(_) => Came::Open,
    }
}

/// Its word on the page, and the answer to whoever ordered.
fn refused(why: Refused) -> (&'static str, Refusal) {
    use StatusCode as S;
    let (word, status, text) = match why {
        Refused::Unknown => ("unknown", S::NOT_FOUND, "nobody here can carry that out"),
        Refused::Busy => (
            "busy",
            S::CONFLICT,
            "something else that stops this gateway is under way",
        ),
        Refused::Operator => (
            "operator",
            S::CONFLICT,
            "this server's operator decides that",
        ),
        Refused::Off => ("off", S::CONFLICT, "nobody here looks for releases"),
        Refused::Built => (
            "built",
            S::CONFLICT,
            "this gateway is not a release's own program",
        ),
        Refused::Barred => (
            "barred",
            S::CONFLICT,
            "that release cannot read the database any more",
        ),
        Refused::Failed => ("failed", S::CONFLICT, "that release did not run here"),
        Refused::Withdrawn => (
            "withdrawn",
            S::CONFLICT,
            "that release is not published any more",
        ),
        Refused::Gone => (
            "gone",
            S::CONFLICT,
            "that release's package is not here any more",
        ),
        Refused::Unreachable => (
            "unreachable",
            S::SERVICE_UNAVAILABLE,
            "GitHub could not be asked about that release",
        ),
        Refused::Games => (
            "games",
            S::CONFLICT,
            "a restart now would end somebody's game",
        ),
        Refused::Often => (
            "often",
            S::TOO_MANY_REQUESTS,
            "that was ordered too often within the hour",
        ),
        Refused::Disk => (
            "disk",
            S::SERVICE_UNAVAILABLE,
            "it could not be written down",
        ),
    };
    (word, err(status, text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_companions::order::Taken;

    fn way() -> (tempfile::TempDir, Way) {
        let dir = tempfile::tempdir().expect("a directory");
        let way = Way {
            orders: dir.path().join("in"),
            answers: dir.path().join("out"),
        };
        std::fs::create_dir(&way.orders).expect("one");
        std::fs::create_dir(&way.answers).expect("one");
        (dir, way)
    }

    #[test]
    fn a_helper_is_one_with_its_directories_and_an_absolute_path() {
        for unset in [None, Some(""), Some(" ")] {
            assert!(Hands::from_env(unset).expect("unset").helper().is_none());
        }
        assert!(Hands::from_env(Some("run/orders")).is_err());
        let (dir, _way) = way();
        let hands = Hands::from_env(dir.path().to_str()).expect("a path");
        assert!(hands.helper().is_some());
        let gone = dir.path().join("elsewhere");
        let hands = Hands::from_env(gone.to_str()).expect("a path");
        assert!(hands.helper().is_none(), "nobody set it up");
    }

    #[test]
    fn an_order_nobody_takes_is_taken_back() {
        let (_dir, way) = way();
        let came = ask_within(&way, What::Backup, Duration::from_millis(150));
        assert_eq!(came, Came::Silent);
        assert_eq!(Order::take(&way.orders), Taken::None);
    }

    #[test]
    fn an_answer_to_another_order_is_none() {
        let (_dir, way) = way();
        let (orders, answers) = (way.orders.clone(), way.answers.clone());
        let taker = std::thread::spawn(move || {
            loop {
                if let Taken::Order(order) = Order::take(&orders) {
                    let other = Answer {
                        id: "another".into(),
                        refused: None,
                    };
                    other.put(&answers).expect("an answer");
                    return order.what;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        let part = Restarts::Gateway;
        let came = ask_within(&way, What::Restart { part }, Duration::from_millis(600));
        assert_eq!(
            came,
            Came::Open,
            "it was taken, and nobody said how it went"
        );
        assert_eq!(taker.join().expect("taken"), What::Restart { part });
    }

    #[test]
    fn each_reason_has_a_word_of_its_own() {
        let all = [
            Refused::Unknown,
            Refused::Busy,
            Refused::Operator,
            Refused::Off,
            Refused::Built,
            Refused::Barred,
            Refused::Failed,
            Refused::Withdrawn,
            Refused::Gone,
            Refused::Unreachable,
            Refused::Games,
            Refused::Often,
            Refused::Disk,
        ];
        for why in all {
            // As the answer's file spells it.
            assert_eq!(
                serde_json::to_value(why).expect("a word"),
                refused(why).0,
                "{why:?}"
            );
        }
    }
}
