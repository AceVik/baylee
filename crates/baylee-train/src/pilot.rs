//! Pilot class per seat: who played each seat of a recorded game.
//!
//! A value critic must not learn "this move looks like a strong pilot's" for
//! "this move is good", so every game carries, per seat, the class of the
//! pilot that decided it (`seated_pilots` of convert4's ready markers):
//!
//! | class | who |
//! |---|---|
//! | `baylee` | a Baylee net seat |
//! | `house` | the rule-based house AI |
//! | `llm:<model>@<effort>` | a language model, exact declared model id and effort |
//! | `llm:mcp-unknown` | a language model on an MCP seat that declared no model (#596) |
//! | `human` | a person at a client |
//! | `unknown` | none of the above can be said |
//!
//! The source is the record's `declared_mind` lines (a seat's mind can change
//! mid-game, so the class is the one the seat decided as most often) and who
//! produced each input. `llm:` classes are spelled exactly as the
//! `model@effort` filter of `convert4 --live-bc-model` reads them
//! ([`filter_matches`]): `llm:` followed by a string that filter accepts, an
//! empty effort or model included.
//!
//! **What a record does not say.** A trained net declares nothing to the table
//! (the wire has no kind for it, `seat4/ranked.rs`), and an eval4 or PPO
//! record carries no `declared_mind` at all. For a seat that acted and
//! declared nothing, [`Fallback`] says what its source implies:
//!
//! * live records: a seat that declared nothing is `unknown`, whether it acted
//!   or not. The record carries no account, player name, seat kind or net
//!   label (its header's `execution.ai` names the server's house AI build);
//!   which export game a runner's `games.jsonl` row belongs to is not in it
//!   either. So a Baylee net seat and a person whose client declared nothing
//!   cannot be told apart, and neither is called `baylee` or `human`;
//!   `human` is only what a record declares;
//! * eval4 and PPO rows: the row's `actor_roles` (`learner` and `historical`
//!   are nets, `house` is the house); without them the row's focal seat and
//!   its teammates are `baylee`, and every other seat is `baylee` when the run
//!   has a net opponent (`opponent_policy`, `opponent_legacy_v3` or a
//!   collection contract's `opponent_model_identity`) and `house` otherwise.
//!   Inputs the house answered itself (`by: house`) are `house` either way.

use std::collections::BTreeMap;

use baylee_gamehost::record::{Line, MindKind, Source};
use serde_json::Value;

use crate::features4::MAX_SEATS;

/// Class of a Baylee net seat.
pub const BAYLEE: &str = "baylee";
/// Class of the rule-based house AI.
pub const HOUSE: &str = "house";
/// Class of a person.
pub const HUMAN: &str = "human";
/// Class of a seat nothing can be said of.
pub const UNKNOWN: &str = "unknown";
/// Class of a language-model seat that declared itself as an MCP controller without a model
/// (#596): a language model, which one is not said.
pub const MCP_UNKNOWN: &str = "llm:mcp-unknown";

/// The class of a language model: `llm:<model>@<effort>`. An empty effort or
/// model stays empty, so that the text after `llm:` is a `model@effort`
/// filter that selects exactly this model and effort ([`filter_matches`]).
#[must_use]
pub fn llm_class(model: &str, effort: &str) -> String {
    format!("llm:{model}@{effort}")
}

/// Whether a declared model and effort pass `--live-bc-model`'s filter: a bare
/// model id selects the model at any effort, `model@effort` selects both
/// exactly.
#[must_use]
pub fn filter_matches(filter: &str, model: &str, effort: &str) -> bool {
    match filter.split_once('@') {
        Some((wanted_model, wanted_effort)) => model == wanted_model && effort == wanted_effort,
        None => model == filter,
    }
}

/// What a source implies for a seat that acted and declared nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fallback {
    /// A live-server record: an undeclared seat is `unknown` (nothing in it tells a net
    /// seat from a person whose client declared nothing).
    Live,
    /// An eval4 or PPO row, read from its `games.jsonl` row and `run.json`.
    Eval {
        /// The evaluated (learner) seat.
        focal_seat: Option<u8>,
        /// Per seat, the role the row binds (`learner`, `historical`, `house`, ...).
        actor_roles: Option<Vec<(u8, String)>>,
        /// Whether the run's non-focal seats are nets.
        net_opponent: bool,
    },
}

impl Fallback {
    /// The fallback of one eval4 row of a run.
    #[must_use]
    pub fn eval(run: &Value, row: &Value) -> Self {
        let present = |value: &Value| !value.is_null();
        let net_opponent = present(&run["opponent_policy"])
            || run["opponent_legacy_v3"] == true
            || present(&run["collection_contract"]["opponent_model_identity"]);
        let actor_roles = row["actor_roles"].as_array().map(|roles| {
            roles
                .iter()
                .filter_map(|role| {
                    Some((
                        u8::try_from(role["seat"].as_u64()?).ok()?,
                        role["role"].as_str()?.to_owned(),
                    ))
                })
                .collect()
        });
        Self::Eval {
            focal_seat: row["focal_seat"]
                .as_u64()
                .and_then(|s| u8::try_from(s).ok()),
            actor_roles,
            net_opponent,
        }
    }
}

/// A seat's class as one decision shows it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Seen {
    /// A class the record names.
    Class(String),
    /// A seat that decided with no declared mind.
    Undeclared,
}

/// The class a declared mind names; `None` for a kind that declares nothing.
fn declared_class(kind: MindKind, model: &str, effort: &str) -> Option<String> {
    match kind {
        MindKind::Human => Some(HUMAN.to_owned()),
        MindKind::House => Some(HOUSE.to_owned()),
        MindKind::LlmApi | MindKind::LlmCli => Some(llm_class(model, effort)),
        // An MCP-paired controller declares no model of its own: not a known class.
        MindKind::Scripted => Some(UNKNOWN.to_owned()),
        // An MCP seat is a language model driven by a desktop client; before #596 it declared no
        // model, and "which model" is then not said (and not guessed): a class of its own.
        MindKind::Mcp if model.is_empty() => Some(MCP_UNKNOWN.to_owned()),
        MindKind::Mcp => Some(llm_class(model, effort)),
        MindKind::Undeclared => None,
    }
}

/// The deal a record was made from, as a ready marker's `deal` says it: the
/// preset's seed and its format (`standard` for the engine's freeform tables).
///
/// # Errors
/// A record whose first line is not a header the gamehost reads.
pub fn deal(record: &[u8]) -> Result<Value, String> {
    let line = record
        .split(|&b| b == b'\n')
        .find(|l| !l.is_empty())
        .ok_or("empty record")?;
    let Line::Header { preset, .. } =
        serde_json::from_slice::<Line>(line).map_err(|e| e.to_string())?
    else {
        return Err("first line is not a header".to_owned());
    };
    let format = match preset.format {
        baylee_core::preset::FormatId::Commander => "commander",
        baylee_core::preset::FormatId::Highlander => "highlander",
        baylee_core::preset::FormatId::Freeform => "standard",
        baylee_core::preset::FormatId::Custom => "custom",
    };
    Ok(serde_json::json!({"seed": preset.seed, "format": format}))
}

/// The class per seat of a record, one string per seat of its header.
///
/// # Errors
/// A record that is not a header followed by lines the gamehost reads.
pub fn seated_pilots(record: &[u8], fallback: &Fallback) -> Result<Vec<String>, String> {
    let mut lines = record.split(|&b| b == b'\n').filter(|l| !l.is_empty());
    let Some(Line::Header { preset, .. }) = lines
        .next()
        .map(|line| serde_json::from_slice::<Line>(line).map_err(|e| e.to_string()))
        .transpose()?
    else {
        return Err("first line is not a header".to_owned());
    };
    let seats = preset.seats.len().clamp(1, MAX_SEATS);
    let teams: Vec<Option<u8>> = preset.seats.iter().map(|seat| seat.team).collect();
    let mut declared: Vec<Option<Seen>> = vec![None; seats];
    let mut latest: Vec<Option<String>> = vec![None; seats];
    let mut counts: Vec<BTreeMap<Seen, u64>> = vec![BTreeMap::new(); seats];
    for line in lines {
        match serde_json::from_slice::<Line>(line).map_err(|e| e.to_string())? {
            Line::DeclaredMind { seat, mind, .. } => {
                if let Some(slot) = declared.get_mut(usize::from(seat)) {
                    let class = declared_class(mind.kind, &mind.model, &mind.effort);
                    // A socket that answers without saying what it is, after an
                    // earlier one had, voids what was declared before: unknown,
                    // not the old class and not (as a never-declaring net) baylee.
                    *slot = Some(match &class {
                        Some(class) => Seen::Class(class.clone()),
                        None if latest[usize::from(seat)].is_some() => {
                            Seen::Class(UNKNOWN.to_owned())
                        }
                        None => Seen::Undeclared,
                    });
                    if class.is_some() {
                        latest[usize::from(seat)] = class;
                    }
                }
            }
            Line::Input {
                seat, by, action, ..
            } => {
                if action.is_automation_setting() {
                    continue;
                }
                let Some(cell) = counts.get_mut(usize::from(seat)) else {
                    continue;
                };
                let seen = match by {
                    Source::House => Seen::Class(HOUSE.to_owned()),
                    Source::Seat => declared[usize::from(seat)]
                        .clone()
                        .unwrap_or(Seen::Undeclared),
                    // The house answered for an absent or slow seat: not the pilot.
                    Source::Clock | Source::StandIn => continue,
                };
                *cell.entry(seen).or_default() += 1;
            }
            _ => {}
        }
    }
    Ok((0..seats)
        .map(|seat| {
            // The class most decisions were made as; a tie goes to the class
            // that sorts first, so that the answer never depends on hash order.
            let dominant = counts[seat]
                .iter()
                .max_by_key(|(seen, n)| (**n, std::cmp::Reverse((*seen).clone())))
                .map(|(seen, _)| seen.clone());
            match dominant {
                Some(Seen::Class(class)) => class,
                // Never decided, or decided with no mind declared.
                _ => implied(fallback, seat, &teams, latest[seat].as_deref()),
            }
        })
        .collect())
}

/// The class a source implies for a seat the record declares nothing of.
fn implied(
    fallback: &Fallback,
    seat: usize,
    teams: &[Option<u8>],
    last_declared: Option<&str>,
) -> String {
    match fallback {
        // A live record names nothing but declared minds: a net seat and a person at a
        // client that declared nothing look the same, so an undeclared seat is unknown.
        Fallback::Live => last_declared.unwrap_or(UNKNOWN).to_owned(),
        Fallback::Eval {
            focal_seat,
            actor_roles,
            net_opponent,
        } => {
            let seat_u8 = u8::try_from(seat).unwrap_or(u8::MAX);
            if let Some(roles) = actor_roles {
                return match roles.iter().find(|(s, _)| *s == seat_u8) {
                    Some((_, role)) if matches!(role.as_str(), "learner" | "historical") => {
                        BAYLEE.to_owned()
                    }
                    Some((_, role)) if role == "house" => HOUSE.to_owned(),
                    _ => UNKNOWN.to_owned(),
                };
            }
            let Some(focal) = focal_seat.map(usize::from) else {
                return UNKNOWN.to_owned();
            };
            let teammate = seat == focal
                || teams
                    .get(focal)
                    .copied()
                    .flatten()
                    .is_some_and(|team| teams.get(seat).copied().flatten() == Some(team));
            if teammate || *net_opponent {
                BAYLEE.to_owned()
            } else {
                HOUSE.to_owned()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A two-seat header (a real table, so that the gamehost reads it) and the
    /// lines after it, as record bytes.
    fn record(teams: [Option<u8>; 2], lines: &[Value]) -> Vec<u8> {
        let a = crate::housedeck::HouseDeck::named("allytifact").unwrap();
        let b = crate::housedeck::HouseDeck::named("victory").unwrap();
        let preset = crate::selfplay::table(5, &a, &b, [baylee_core::preset::AIProfile::SHARP; 2]);
        let mut preset = serde_json::to_value(&preset).unwrap();
        for (seat, team) in teams.into_iter().enumerate() {
            preset["seats"][seat]["team"] = json!(team);
        }
        let header = json!({"kind": "header", "record": baylee_gamehost::record::RECORD_VERSION,
            "build": "b", "preset": preset, "hash": "0"});
        let mut out = header.to_string().into_bytes();
        for line in lines {
            out.push(b'\n');
            out.extend(line.to_string().into_bytes());
        }
        out
    }

    fn mind(seat: u8, mind: &Value) -> Value {
        json!({"kind": "declared_mind", "n": 0, "at": 0, "seat": seat, "mind": mind})
    }

    fn input(n: u64, seat: u8, by: &str) -> Value {
        json!({"kind": "input", "n": n, "at": 0, "seat": seat, "by": by,
            "action": "PassPriority", "hash": "0"})
    }

    /// The header-and-lines helper must produce what the gamehost reads, or
    /// every test below would pass on an error.
    #[test]
    fn the_test_record_reads() {
        let bytes = record([None, None], &[input(1, 0, "seat")]);
        assert!(seated_pilots(&bytes, &Fallback::Live).is_ok());
    }

    #[test]
    fn declared_minds_name_their_class() {
        let bytes = record(
            [None, None],
            &[
                mind(
                    0,
                    &json!({"kind": "llm_cli", "model": "gpt-6.1-terra", "effort": "low", "provider": "codex"}),
                ),
                mind(1, &json!({"kind": "house", "level": "expert"})),
                input(1, 0, "seat"),
                input(2, 1, "seat"),
            ],
        );
        assert_eq!(
            seated_pilots(&bytes, &Fallback::Live).unwrap(),
            ["llm:gpt-6.1-terra@low", "house"]
        );
        let human = record(
            [None, None],
            &[
                mind(0, &json!({"kind": "human"})),
                mind(1, &json!({"kind": "scripted"})),
                input(1, 0, "seat"),
                input(2, 1, "seat"),
            ],
        );
        assert_eq!(
            seated_pilots(&human, &Fallback::Live).unwrap(),
            ["human", "unknown"]
        );
    }

    /// #596: an MCP seat without a model is a language model of no stated model; with one it is that model.
    #[test]
    fn an_mcp_seat_without_a_model_has_its_own_llm_class() {
        let bytes = record(
            [None, None],
            &[
                mind(0, &json!({"kind": "mcp"})),
                mind(1, &json!({"kind": "mcp", "model": "gpt-6.1-terra", "effort": "low"})),
                input(1, 0, "seat"),
                input(2, 1, "seat"),
            ],
        );
        assert_eq!(
            seated_pilots(&bytes, &Fallback::Live).unwrap(),
            ["llm:mcp-unknown", "llm:gpt-6.1-terra@low"]
        );
    }

    /// Live records: a net and a person can both declare nothing, so a seat without a
    /// declaration is `unknown`, acting or not, and `human` only where the record says so;
    /// what a seat declared stays its class.
    #[test]
    fn a_live_seat_that_declared_nothing_is_unknown() {
        let bytes = record(
            [None, None],
            &[
                mind(1, &json!({"kind": "house", "level": "casual"})),
                input(1, 0, "seat"),
                input(2, 1, "seat"),
            ],
        );
        assert_eq!(
            seated_pilots(&bytes, &Fallback::Live).unwrap(),
            ["unknown", "house"]
        );
        let idle = record(
            [None, None],
            &[input(1, 0, "seat"), mind(1, &json!({"kind": "human"}))],
        );
        assert_eq!(
            seated_pilots(&idle, &Fallback::Live).unwrap(),
            ["unknown", "human"]
        );
        // A seat whose declaration "no longer holds" is unknown, not the old
        // class and not a net.
        let lost = record(
            [None, None],
            &[
                mind(0, &json!({"kind": "human"})),
                mind(0, &json!({"kind": "undeclared"})),
                input(1, 0, "seat"),
                input(2, 1, "seat"),
            ],
        );
        assert_eq!(
            seated_pilots(&lost, &Fallback::Live).unwrap(),
            ["unknown", "unknown"]
        );
    }

    /// The class is the one most decisions were made as.
    #[test]
    fn the_dominant_class_wins_and_the_clock_is_no_pilot() {
        let bytes = record(
            [None, None],
            &[
                mind(0, &json!({"kind": "human"})),
                input(1, 0, "seat"),
                mind(
                    0,
                    &json!({"kind": "llm_api", "model": "m", "effort": "high"}),
                ),
                input(2, 0, "seat"),
                input(3, 0, "seat"),
                input(4, 0, "clock"),
                input(5, 0, "clock"),
                input(6, 0, "clock"),
                input(7, 1, "house"),
            ],
        );
        assert_eq!(
            seated_pilots(&bytes, &Fallback::Live).unwrap(),
            ["llm:m@high", "house"]
        );
    }

    /// An llm class is a string `--live-bc-model` reads back as the same
    /// model and effort, and no other.
    #[test]
    fn llm_classes_round_trip_through_the_model_filter() {
        for (model, effort) in [
            ("gpt-6.1-terra", "low"),
            ("gpt-6.1-terra", ""),
            ("", "medium"),
            ("claude-opus-5-5", "low"),
        ] {
            let class = llm_class(model, effort);
            let filter = class.strip_prefix("llm:").unwrap();
            assert!(filter_matches(filter, model, effort), "{class}");
            assert!(!filter_matches(filter, model, "other"), "{class}");
            assert!(!filter_matches(filter, "other", effort), "{class}");
        }
        // A bare model id selects the model at any effort, as the flag does.
        assert!(filter_matches("gpt-6-astra", "gpt-6-astra", "low"));
        assert!(!filter_matches("gpt-6-astra@low", "gpt-6-astra", "medium"));
    }

    fn eval(run: &Value, row: &Value) -> Fallback {
        Fallback::eval(run, row)
    }

    #[test]
    fn eval_rows_name_the_learner_and_the_house_opponent() {
        let bytes = record(
            [None, None],
            &[
                input(1, 0, "house"),
                input(2, 1, "seat"),
                input(3, 0, "house"),
            ],
        );
        // A measurement row: the focal seat is the net, the other seat the house.
        let measured = eval(&json!({}), &json!({"focal_seat": 1, "actor_roles": null}));
        assert_eq!(
            seated_pilots(&bytes, &measured).unwrap(),
            ["house", "baylee"]
        );
        // The same game with a net opponent: both seats are nets, except the
        // inputs the house answered itself.
        let selfplay = eval(
            &json!({"opponent_policy": "/models/ref"}),
            &json!({"focal_seat": 1}),
        );
        assert_eq!(
            seated_pilots(&bytes, &selfplay).unwrap(),
            ["house", "baylee"]
        );
        let both_net = record([None, None], &[input(1, 0, "seat"), input(2, 1, "seat")]);
        assert_eq!(
            seated_pilots(&both_net, &selfplay).unwrap(),
            ["baylee", "baylee"]
        );
        assert_eq!(
            seated_pilots(&both_net, &eval(&json!({}), &json!({"focal_seat": 0}))).unwrap(),
            ["baylee", "house"]
        );
        // A collection's contract names a net opponent too.
        let contract =
            json!({"collection_contract": {"opponent_model_identity": {"encoder_version": 10}}});
        assert_eq!(
            seated_pilots(&both_net, &eval(&contract, &json!({"focal_seat": 1}))).unwrap(),
            ["baylee", "baylee"]
        );
    }

    #[test]
    fn actor_roles_decide_where_the_row_has_them() {
        let bytes = record([None, None], &[input(1, 0, "seat"), input(2, 1, "seat")]);
        let row = json!({"focal_seat": 1, "actor_roles": [
            {"seat": 0, "role": "house"}, {"seat": 1, "role": "learner"}]});
        assert_eq!(
            seated_pilots(&bytes, &eval(&json!({}), &row)).unwrap(),
            ["house", "baylee"]
        );
        let row = json!({"actor_roles": [
            {"seat": 0, "role": "historical"}, {"seat": 1, "role": "mystery"}]});
        assert_eq!(
            seated_pilots(&bytes, &eval(&json!({}), &row)).unwrap(),
            ["baylee", "unknown"]
        );
        // Neither roles nor a focal seat: nothing to say of a seat that declared nothing.
        assert_eq!(
            seated_pilots(&bytes, &eval(&json!({}), &json!({}))).unwrap(),
            ["unknown", "unknown"]
        );
    }

    /// The focal seat's teammates are nets too.
    #[test]
    fn teammates_of_the_focal_seat_are_nets() {
        let bytes = record(
            [Some(1), Some(1)],
            &[input(1, 0, "seat"), input(2, 1, "seat")],
        );
        let row = json!({"focal_seat": 0});
        assert_eq!(
            seated_pilots(&bytes, &eval(&json!({}), &row)).unwrap(),
            ["baylee", "baylee"]
        );
    }

    #[test]
    fn a_declared_mind_beats_the_row() {
        let bytes = record(
            [None, None],
            &[
                mind(
                    1,
                    &json!({"kind": "llm_cli", "model": "m", "effort": "low"}),
                ),
                input(1, 0, "seat"),
                input(2, 1, "seat"),
            ],
        );
        let row = json!({"focal_seat": 0});
        assert_eq!(
            seated_pilots(&bytes, &eval(&json!({}), &row)).unwrap(),
            ["baylee", "llm:m@low"]
        );
    }

    #[test]
    fn a_record_names_its_deal() {
        let record = record([None, None], &[]);
        let named = deal(&record).unwrap();
        assert_eq!(named["seed"], 5);
        assert_eq!(named["format"], "commander");
        assert!(deal(b"").is_err());
    }

    #[test]
    fn a_record_without_a_header_is_an_error() {
        assert!(seated_pilots(b"", &Fallback::Live).is_err());
        assert!(seated_pilots(b"{\"kind\":\"end\"}", &Fallback::Live).is_err());
    }
}
