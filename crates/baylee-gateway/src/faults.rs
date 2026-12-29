//! What goes wrong here, by its kind: a request this gateway answers with an
//! error of its own, and each warning and error of its log.
//!
//! A kind is made of words that stand in the program, never of what was sent:
//! for a request its method, the route as the router knows it and the status,
//! with the fixed text the refusal was made of; for a line of the log where it
//! was said and its words up to the first value. Requests, errors and warnings
//! have [`MOST`] kinds a day each, and one part of the program [`A_PART`] of
//! them; what comes beyond is one more. So nobody outside can fill the table, nor
//! have warnings hide an error. The sums of a day are in the store for 90 days
//! (`baylee_db::manage::faults`).

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::sync::LazyLock;

use axum::http::{Method, StatusCode};
use baylee_db::manage::faults::{self as store, Counted, LONGEST};
use parking_lot::Mutex;
use time::{Date, OffsetDateTime};

use crate::logring;

/// How many kinds of request, of error and of warning a day has at most each.
const MOST: usize = 100;
/// How many of them one part of the program has.
const A_PART: usize = 20;
/// The words of what comes beyond that, of one part and of all.
const OTHERS: &str = "…";
const BEYOND: &str = "more_kinds_than_are_told_apart";
/// What a request no route takes is said to have asked for.
const NO_ROUTE: &str = "(no route)";
/// The longest text of a line that is part of its kind.
const WORDS: usize = 120;

tokio::task_local! {
    /// The fixed text of the last refusal made while a request was answered.
    static WHY: Cell<Option<&'static str>>;
}

/// What came since the store was last told, by day, hour and kind.
#[derive(Default)]
struct Tally {
    came: BTreeMap<(Date, u8, String), Came>,
    /// The kinds of the day, told or not.
    day: Option<Date>,
    kinds: BTreeSet<String>,
}

struct Came {
    times: i32,
    first_at: OffsetDateTime,
    last_at: OffsetDateTime,
}

impl Tally {
    /// The kind `what` is counted as: itself, as long as there is room for it.
    fn kind(&mut self, what: String) -> String {
        if self.kinds.contains(&what) {
            return what;
        }
        // `error baylee_x::y its words`, `GET /route 500 its words`.
        let mut pieces = what.splitn(3, ' ');
        let first = pieces.next().unwrap_or_default();
        let part = pieces.next().unwrap_or_default();
        let logged = matches!(first, "error" | "warn");
        let begins = |with: &str| {
            let from = (Bound::Included(with.to_owned()), Bound::Unbounded);
            let kinds = self.kinds.range(from);
            kinds.take_while(|kind| kind.starts_with(with)).count()
        };
        let of_part = if logged {
            begins(&format!("{first} {part} "))
        } else {
            0
        };
        let of_all = if logged {
            begins(&format!("{first} "))
        } else {
            self.kinds.len() - begins("error ") - begins("warn ")
        };
        let what = if of_part >= A_PART {
            format!("{first} {part} {OTHERS}")
        } else if of_all < MOST {
            what
        } else if logged {
            format!("{first} {BEYOND}")
        } else {
            format!("OTHER {NO_ROUTE} 500 {BEYOND}")
        };
        self.kinds.insert(what.clone());
        what
    }

    fn add(&mut self, what: String, now: OffsetDateTime) {
        if self.day != Some(now.date()) {
            self.day = Some(now.date());
            self.kinds.clear();
        }
        let what = self.kind(what);
        let came = self.came.entry((now.date(), now.hour(), what));
        let came = came.or_insert(Came {
            times: 0,
            first_at: now,
            last_at: now,
        });
        came.times = came.times.saturating_add(1);
        came.last_at = came.last_at.max(now);
    }

    fn put_back(&mut self, came: Vec<Counted>) {
        for of in came {
            let slot = self.came.entry((of.day, of.hour, of.what));
            let slot = slot.or_insert(Came {
                times: 0,
                first_at: of.first_at,
                last_at: of.last_at,
            });
            slot.times = slot.times.saturating_add(of.times);
            slot.first_at = slot.first_at.min(of.first_at);
            slot.last_at = slot.last_at.max(of.last_at);
        }
    }

    fn taken(&mut self) -> Vec<Counted> {
        std::mem::take(&mut self.came)
            .into_iter()
            .map(|((day, hour, what), came)| Counted {
                what,
                day,
                hour,
                times: came.times,
                first_at: came.first_at,
                last_at: came.last_at,
            })
            .collect()
    }
}

static TALLY: LazyLock<Mutex<Tally>> = LazyLock::new(Mutex::default);

/// Remembers the fixed text of a refusal, for the request it answers.
pub(crate) fn refused(status: StatusCode, why: &'static str) {
    if status.is_server_error() {
        // Made outside a request, by the background: nobody asks why.
        let _ = WHY.try_with(|of| of.set(Some(why)));
    }
}

/// Answers a request with `work`, and counts it where that is an error of the
/// gateway's own. `route` is the router's word for it, never the path asked for.
pub(crate) async fn watched(
    method: Method,
    route: impl FnOnce() -> Option<String>,
    work: impl Future<Output = axum::response::Response>,
) -> axum::response::Response {
    WHY.scope(Cell::new(None), async move {
        let answer = work.await;
        if answer.status().is_server_error() {
            let why = WHY.with(Cell::get);
            let what = request(&method, route().as_deref(), answer.status(), why);
            TALLY.lock().add(what, OffsetDateTime::now_utc());
        }
        answer
    })
    .await
}

fn request(
    method: &Method,
    route: Option<&str>,
    status: StatusCode,
    why: Option<&'static str>,
) -> String {
    // A method is any word a client likes.
    let method = match method.as_str() {
        known @ ("GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS") => known,
        _ => "OTHER",
    };
    let mut what = format!("{method} {} {}", route.unwrap_or(NO_ROUTE), status.as_u16());
    if let Some(why) = why {
        what.push(' ');
        what.push_str(why);
    }
    cut(&what, LONGEST)
}

/// Counts a line of the log by its [`fixed`] words.
pub(crate) fn said(level: u8, part: &str, words: &str) {
    let word = if level == logring::ERROR {
        "error"
    } else {
        "warn"
    };
    let what = cut(&format!("{word} {part} {words}"), LONGEST);
    TALLY.lock().add(what, OffsetDateTime::now_utc());
}

/// The words of `message` that are the same each time: up to the first colon
/// that ends a word, without those that hold a number.
pub(crate) fn fixed(message: &str) -> String {
    let mut fixed: Vec<&str> = Vec::new();
    for word in message.split_whitespace() {
        let ends = word.len() > 1 && word.ends_with(':');
        let bare = word.trim_matches(':');
        if bare.is_empty() {
            continue;
        }
        // An apostrophe between two letters quotes nothing: `the host's`.
        let quotes = |(at, _): (usize, &str)| {
            let letter = |c: Option<char>| c.is_some_and(char::is_alphabetic);
            !(letter(bare[..at].chars().next_back()) && letter(bare[at + 1..].chars().next()))
        };
        let value = bare.contains(|c: char| c.is_ascii_digit() || "\"`…".contains(c))
            || bare.match_indices('\'').any(quotes);
        fixed.push(if value { "…" } else { bare });
        if ends {
            break;
        }
    }
    fixed.dedup();
    cut(&fixed.join(" "), WORDS)
}

/// A kind, as an answer tells it.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct Fault {
    /// @description Whether it is a request this gateway failed to answer, or a
    /// line of its log.
    /// @openapi enum: [request, error, warn]
    kind: &'static str,
    /// @description The request's method and route, as the router names it, or
    /// the part of the program that wrote the line.
    place: String,
    /// @description The status a request was answered with.
    status: Option<u16>,
    /// @description The words that are always the same, with `…` for each value;
    /// may be empty.
    text: String,
}

impl Fault {
    /// The kind that is kept as `what`.
    pub(crate) fn read(what: &str) -> Self {
        let (first, rest) = what.split_once(' ').unwrap_or((what, ""));
        let kind = match first {
            "error" => "error",
            "warn" => "warn",
            _ => {
                // A route holds no space but the one no route has.
                let (route, rest) = rest
                    .strip_prefix(NO_ROUTE)
                    .map(|rest| (NO_ROUTE, rest.trim_start()))
                    .or_else(|| rest.split_once(' '))
                    .unwrap_or((rest, ""));
                let (status, text) = rest.split_once(' ').unwrap_or((rest, ""));
                return Self {
                    kind: "request",
                    place: format!("{first} {route}"),
                    status: status.parse().ok(),
                    text: text.to_owned(),
                };
            }
        };
        let (place, text) = rest.split_once(' ').unwrap_or((rest, ""));
        Self {
            kind,
            place: place.to_owned(),
            status: None,
            text: text.to_owned(),
        }
    }
}

fn cut(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

/// Adds what came to the store. What it does not take is there the next time.
pub(crate) async fn write(state: &crate::Shared) -> Result<(), sea_orm::DbErr> {
    use sea_orm::TransactionTrait as _;
    let came = TALLY.lock().taken();
    if came.is_empty() {
        return Ok(());
    }
    let build = cut(baylee_build::short(), 80);
    let wrote = async {
        let all = state.db.begin().await?;
        store::add(&all, &build, &came).await?;
        all.commit().await
    };
    let wrote = wrote.await;
    if wrote.is_err() {
        TALLY.lock().put_back(came);
    }
    wrote
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_s_kind_is_its_words_without_its_values() {
        for (message, kind) in [
            ("game 7f3c was kept, seat 2", "game … was kept, seat …"),
            ("the store: relation \"x\" is gone", "the store"),
            ("late by 12 34 ms", "late by … ms"),
            ("a … b", "a … b"),
            ("past the host's guard", "past the host's guard"),
            ("no deck 'elves' of ada'", "no deck … of …"),
            (": odd", "odd"),
            ("", ""),
        ] {
            assert_eq!(fixed(message), kind, "{message}");
        }
    }

    #[test]
    fn a_request_s_kind_holds_nothing_a_client_chose() {
        let of = |method: &str, route, why| {
            let method = Method::from_bytes(method.as_bytes()).unwrap();
            request(&method, route, StatusCode::SERVICE_UNAVAILABLE, why)
        };
        assert_eq!(
            of("POST", Some("/lobby/games/{id}"), Some("no engine")),
            "POST /lobby/games/{id} 503 no engine"
        );
        assert_eq!(of("ADA", None, None), "OTHER (no route) 503");
    }

    #[test]
    fn a_kind_is_read_as_it_was_written() {
        let of = |what: &str| {
            let of = Fault::read(what);
            (of.kind, of.place, of.status, of.text)
        };
        assert_eq!(
            of("POST /lobby/games/{id} 503 no engine"),
            (
                "request",
                "POST /lobby/games/{id}".into(),
                Some(503),
                "no engine".into()
            )
        );
        assert_eq!(
            of("OTHER (no route) 500"),
            (
                "request",
                "OTHER (no route)".into(),
                Some(500),
                String::new()
            )
        );
        assert_eq!(
            of("warn baylee_gateway::keep game … was kept"),
            (
                "warn",
                "baylee_gateway::keep".into(),
                None,
                "game … was kept".into()
            )
        );
        let beyond = of(&format!("warn {BEYOND}"));
        assert_eq!((beyond.0, &*beyond.1), ("warn", BEYOND));
    }

    #[tokio::test]
    async fn a_refusal_is_told_by_its_own_words() {
        let answer = |status: StatusCode| async move {
            let (status, _) = crate::err(status, "faults-a is away");
            axum::response::IntoResponse::into_response(status)
        };
        for status in [StatusCode::BAD_GATEWAY, StatusCode::NOT_FOUND] {
            watched(Method::GET, || Some("/faults-a".into()), answer(status)).await;
        }
        let told: Vec<String> = {
            let tally = TALLY.lock();
            let kinds = tally.came.keys().map(|(_, _, what)| what.clone());
            kinds.filter(|what| what.contains("faults-a")).collect()
        };
        assert_eq!(told, ["GET /faults-a 502 faults-a is away"]);
        // Outside a request it is nobody's.
        refused(StatusCode::BAD_GATEWAY, "nobody asked");
    }

    #[test]
    fn a_day_has_so_many_kinds_and_loses_no_count() {
        let mut tally = Tally::default();
        let now = OffsetDateTime::from_unix_timestamp(1_800_000_000).unwrap();
        for n in 0..MOST + 40 {
            tally.add(format!("GET /kind/{n} 500"), now);
        }
        tally.add("GET /kind/3 500".into(), now + time::Duration::minutes(1));
        // One part warns in as many words as it likes, and then every other.
        for n in 0..MOST * 5 {
            tally.add(format!("warn baylee_a word{n}"), now);
        }
        for n in 0..MOST {
            tally.add(format!("warn baylee_b{n} a word"), now);
        }
        tally.add("error baylee_a the only one".into(), now);
        let came = tally.taken();
        let times = |what: &str| came.iter().find(|of| of.what == what).map(|of| of.times);
        let beyond = format!("OTHER {NO_ROUTE} 500 {BEYOND}");
        assert_eq!(
            (times("GET /kind/3 500"), times(&beyond)),
            (Some(2), Some(40))
        );
        assert_eq!(times("warn baylee_a …"), Some(480));
        assert_eq!(times("warn baylee_b7 a word"), Some(1));
        assert_eq!(times(&format!("warn {BEYOND}")), Some(21));
        assert_eq!(times("error baylee_a the only one"), Some(1));
        assert_eq!(came.len(), MOST + 1 + MOST + 1 + 1);

        // The store was away; and the next day has its own kinds.
        tally.put_back(came);
        tally.add("GET /kind/3 500".into(), now);
        let next = now + time::Duration::days(1);
        tally.add("kind 999".into(), next);
        let came = tally.taken();
        let day = |of: &&Counted| of.day == next.date();
        assert_eq!(came.iter().find(day).unwrap().what, "kind 999");
        let third = came.iter().find(|of| of.what == "GET /kind/3 500").unwrap();
        assert_eq!((third.times, third.first_at), (3, now));
        assert!(tally.taken().is_empty());
    }
}
