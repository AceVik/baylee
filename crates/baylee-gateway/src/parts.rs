//! One short table for whoever runs this gateway: which part of it does what,
//! where it comes from, and per missing part one sentence with the remedy. In
//! the log once it has settled and whenever a part changes, on the
//! administration page and in the console.
//!
//! The rows of what the supervisor starts come from it, word for word
//! (`baylee_companions::wire`); the gateway adds what is its own: the card
//! table, ranked hosting, the link to Baylee Central, its address, and who
//! comes in.

use crate::Shared;
use crate::authmode::Source;
use crate::offer::{self, Not};
use baylee_companions::parts::{Whose, plan};
use baylee_companions::wire::{Mode, Row, State, Update};
use std::fmt::Write as _;
use std::time::Duration;

/// How often the table is made to see whether something changed.
const LOOK_EVERY: Duration = Duration::from_secs(10);
/// Until then the log waits for parts that are still starting.
const SETTLES_WITHIN: Duration = Duration::from_secs(60);

fn row(part: &str, state: State, source: impl Into<String>, say: Option<String>) -> Row {
    Row {
        part: part.into(),
        state,
        source: source.into(),
        say,
        set: None,
    }
}

/// Every part as it stands now.
pub(crate) async fn rows(state: &Shared) -> Vec<Row> {
    let mut rows = started(state);
    rows.push(card_table(state).await);
    rows.push(ranked(state).await);
    rows.push(central(state));
    rows.push(address(state));
    rows.push(door(state));
    rows
}

/// How updates stand; `None` where nobody looks after them: the operator runs
/// the parts, and replaces the programs.
pub(crate) fn update(state: &Shared) -> Option<Update> {
    let told = state.supervised.as_ref()?.told();
    let update = told.borrow().update.clone();
    Some(update)
}

/// What became of the last look, download or installation, as a row of the
/// page: there is where an administrator learns that a release was given up.
pub(crate) fn updates(update: Update) -> Row {
    let mut say = update.remedy.or(update.result).unwrap_or_default();
    if update.closed {
        if !say.is_empty() {
            say.push_str("; ");
        }
        say.push_str(
            "it has waited two hours, so no new table is opened that a restart would end or that \
             a language model sits at",
        );
    }
    row(
        "updates",
        if update.mode == Mode::Off {
            State::Off
        } else {
            State::Running
        },
        format!("version {}", update.installed),
        Some(say).filter(|say| !say.is_empty()),
    )
}

/// What is started beside the gateway: the supervisor's rows, or, without
/// one, whose the parts are.
fn started(state: &Shared) -> Vec<Row> {
    if let Some(supervised) = &state.supervised {
        return supervised.told().borrow().parts.clone();
    }
    let connected = state.agents.lock().any_connected();
    plan(|name| std::env::var(name).ok())
        .into_iter()
        .map(|(part, whose)| match whose {
            Whose::His(name) => row(
                part.name,
                State::Yours,
                format!("run by you ({name} is set)"),
                (!connected).then(|| "it is not connected, so no game can start".into()),
            ),
            Whose::Off(name) => row(
                part.name,
                State::Off,
                format!("{name}=off"),
                Some(format!("no game can start; leave {name} unset")),
            ),
            // A gateway that would start one and has no supervisor: only a
            // build from before it, or a test.
            Whose::Ours => row(
                part.name,
                State::Missing,
                "",
                Some("start the gateway again".into()),
            ),
        })
        .collect()
}

async fn card_table(state: &Shared) -> Row {
    const PART: &str = "card-table";
    match crate::cardtable::console(state).await {
        None => row(
            PART,
            State::Missing,
            "the database",
            Some("it cannot be read, so decks are not checked".into()),
        ),
        Some(table) if table.empty() => {
            let (state, say) = if table.kept() {
                (State::Starting, "it is being filled in the background")
            } else {
                (State::Missing, "leave BAYLEE_CATALOG_UPDATES unset")
            };
            row(PART, state, "Scryfall", Some(say.into()))
        }
        Some(_) => row(PART, State::Running, "Scryfall", None),
    }
}

async fn ranked(state: &Shared) -> Row {
    const PART: &str = "ranked";
    let offer = offer::ranked(state).await;
    let engine = format!("engine {}", baylee_build::short());
    match offer {
        Ok(offer) => {
            let say = if offer.engine.is_none() {
                Some(
                    "matches run on this gateway alone: only an unchanged release has a second \
                     host"
                        .into(),
                )
            } else if let Some(newer) = update(state).and_then(|update| update.available) {
                Some(format!(
                    "version {newer} is out: until it is installed, gateways on it cannot share \
                     a match with this one"
                ))
            } else {
                state.ranked.alone().then(|| {
                    "the last match ran on this gateway alone: no other one had the same version \
                     and room"
                        .into()
                })
            };
            row(PART, State::Running, engine, say)
        }
        Err(Not::SwitchedOff) => row(PART, State::Off, "BAYLEE_RANKED_HOST=off", None),
        Err(
            why @ (Not::Held
            | Not::Maintenance
            | Not::CardTable
            | Not::NoAgent
            | Not::Update
            | Not::Engine(crate::engine::execution::NoRanked::NoRelease)),
        ) => row(PART, State::Starting, engine, Some(why.say())),
        Err(why) => Row {
            set: why.set(),
            ..row(PART, State::Missing, "", Some(why.say()))
        },
    }
}

fn central(state: &Shared) -> Row {
    const PART: &str = "central";
    if state.connected() {
        let source = if state.central.fixed_by_file() {
            "BAYLEE_CENTRAL_CONFIG_FILE"
        } else {
            "a gateway token"
        };
        return row(PART, State::Running, source, None);
    }
    row(
        PART,
        State::Missing,
        "",
        Some(format!(
            "for Baylee accounts and ranked: register your gateway on {} and put its \
             token into {}",
            state.central.website().trim_start_matches("https://"),
            crate::central::token_file().map_or_else(
                || "a file named by BAYLEE_CENTRAL_TOKEN_FILE".into(),
                |path| path.display().to_string()
            )
        )),
    )
}

fn address(state: &Shared) -> Row {
    const PART: &str = "address";
    let Some(bridge) = state.central.get() else {
        return row(
            PART,
            State::Missing,
            "",
            Some(
                "others reach this gateway once an HTTPS address of yours leads to it, or on \
                 your own network with BAYLEE_BIND=0.0.0.0"
                    .into(),
            ),
        );
    };
    match bridge.address_nobody_reaches() {
        Some(address) => {
            let say = Not::NoAddress(address.clone()).say();
            row(PART, State::Missing, address, Some(say))
        }
        None => row(
            PART,
            State::Yours,
            bridge
                .registered_address()
                .unwrap_or_else(|| "your proxy".into()),
            None,
        ),
    }
}

fn door(state: &Shared) -> Row {
    const PART: &str = "who-comes-in";
    let mode = state.auth_mode();
    let source = match state.auth_mode.source() {
        Source::Environment => "BAYLEE_AUTH_MODE",
        Source::Console => "chosen in the console",
        Source::Default => "nobody chose",
    };
    let nobody = mode.central() && !mode.guests() && !state.connected();
    let say = if nobody {
        "nobody: it takes Baylee accounts and is not linked to Baylee Central"
    } else {
        match (mode.guests(), mode.central()) {
            (true, true) => "guests and Baylee accounts",
            (true, false) if state.auth_mode.source() == Source::Default => {
                "guests; once it is linked to Baylee Central, Baylee accounts instead"
            }
            (true, false) => "guests",
            _ => "Baylee accounts",
        }
    };
    row(
        PART,
        if nobody {
            State::Missing
        } else {
            State::Running
        },
        source,
        Some(say.into()),
    )
}

/// The table as text, one line a part.
fn table(rows: &[Row], update: Option<&Update>) -> String {
    let word = |state: State| match state {
        State::Starting => "starting",
        State::Running => "running",
        State::Missing => "MISSING",
        State::Off => "off",
        State::Yours => "yours",
    };
    let part = rows.iter().map(|row| row.part.len()).max().unwrap_or(0);
    let mut text = String::new();
    for row in rows {
        let _ = write!(text, "\n  {:part$}  {:8}", row.part, word(row.state));
        for more in [
            Some(&row.source).filter(|source| !source.is_empty()),
            row.say.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            // What came over the pipe stays on its line.
            let more = more.replace(char::is_control, " ");
            let _ = write!(text, "  {more}");
        }
        if let Some(set) = &row.set {
            let set = set.lines().collect::<Vec<_>>().join(" and ");
            let _ = write!(text, ": set {}", set.replace(char::is_control, " "));
        }
    }
    if let Some(update) = update {
        let _ = write!(
            text,
            "\n  {:part$}  {}",
            "updates",
            crate::manage::updates::sentence(update)
        );
    }
    text
}

/// Writes the table into the log once every part has come to rest or
/// [`SETTLES_WITHIN`] is over, and again when a part changes.
pub(crate) fn start(state: Shared) {
    tokio::spawn(async move {
        let began = tokio::time::Instant::now();
        let mut shown: Vec<(String, State)> = Vec::new();
        loop {
            let rows = rows(&state).await;
            let now: Vec<_> = rows
                .iter()
                .map(|row| (row.part.clone(), row.state))
                .collect();
            let settled = rows.iter().all(|row| row.state != State::Starting)
                || began.elapsed() >= SETTLES_WITHIN;
            if settled && now != shown {
                tracing::info!("this gateway:{}", table(&rows, update(&state).as_ref()));
                shown = now;
            }
            tokio::time::sleep(LOOK_EVERY).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_one_line_whatever_it_says() {
        let rows = [
            row("agent", State::Running, "release 0.5.4", None),
            row(
                "ranked",
                State::Missing,
                "",
                Some("do this\nand forge a line".into()),
            ),
            Row {
                set: Some("ONE=1\nTWO=2".into()),
                ..row(
                    "address",
                    State::Missing,
                    "",
                    Some("nobody comes in".into()),
                )
            },
        ];
        let text = table(&rows, None);
        assert_eq!(text.lines().count(), 4, "{text}");
        assert!(
            text.ends_with("nobody comes in: set ONE=1 and TWO=2"),
            "{text}"
        );
        assert!(
            text.contains("MISSING   do this and forge a line"),
            "{text}"
        );
    }
}
