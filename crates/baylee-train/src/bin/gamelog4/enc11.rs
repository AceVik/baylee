//! What Encoder 11 shows at the decision where the evaluated seat cast a
//! named spell: the candidate's wanted side, the legal targets it counts on
//! each side, and the untargetable flags of the other seats' permanents.
//! The view is the one the live seat is asked with.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead as _, BufReader, BufWriter, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::Context as _;
use baylee_engine::choice::PlayerAction;
use baylee_train::convert4::{RolloutStepSidecar4, TeamHands};
use baylee_train::features4::pack_object_id;
use baylee_train::features11::{
    KEYWORD_COLUMNS, OPPONENT_COLUMN, OWN_COLUMN, READ_COLUMN, SIDE_COLUMN, TEAMMATE_COLUMN,
    UNTARGETABLE_COLUMN, encode_candidates11, encode_state11,
};
use baylee_train::sanity11;
use serde_json::{Value, json};

use crate::game::{Event, Game};
use crate::names::{self, Names};

/// Prints the Encoder 11 reading of every cast of `spell` in `turn`.
pub(super) fn check(run: &Path, game: u64, turn: u32, spell: &str) -> anyhow::Result<()> {
    let record = Game::load(run, game)?;
    let focal = usize::from(record.seat.get());
    let mut found = false;
    record.replay(false, |event| {
        let Event::Decision(decision) = event else {
            return Ok(());
        };
        let PlayerAction::CastSpell { card } = decision.action else {
            return Ok(());
        };
        if decision.views[focal].turn != turn {
            return Ok(());
        }
        let names = Names::of(decision.views);
        if names.name(*card) != spell {
            return Ok(());
        }
        found = true;
        let view = decision.asked.unwrap_or(&decision.views[focal]);
        let state = encode_state11(view, Some(decision.pending), None, &[None, None]);
        let candidates = encode_candidates11(&state, view, decision.pending);
        let wanted = format!("{:?}", decision.action);
        println!("{spell}, turn {turn}, viewer {}", names::seat(view.seat));
        let Some(candidate) = candidates
            .candidates
            .iter()
            .find(|c| c.action.as_ref().map(|a| format!("{a:?}")) == Some(wanted.clone()))
        else {
            println!("  no candidate for {wanted}");
            return Ok(());
        };
        let f = &candidate.feat;
        println!(
            "  read {} side {:+} own {:.3} teammate {:.3} opponent {:.3} (counts x8: {} {} {})",
            f[READ_COLUMN],
            f[SIDE_COLUMN],
            f[OWN_COLUMN],
            f[TEAMMATE_COLUMN],
            f[OPPONENT_COLUMN],
            (f[OWN_COLUMN] * 8.0).round(),
            (f[TEAMMATE_COLUMN] * 8.0).round(),
            (f[OPPONENT_COLUMN] * 8.0).round(),
        );
        println!(
            "  permanents of the other seats (name, controller, keywords, untargetable flag):"
        );
        for object in &view.battlefield {
            if object.controller == view.seat {
                continue;
            }
            let Some(row) = state
                .entity_object_ids
                .iter()
                .position(|id| *id == pack_object_id(object.id))
            else {
                continue;
            };
            let words: Vec<String> = KEYWORD_COLUMNS
                .iter()
                .filter(|k| object.keywords & k.bits() != 0)
                .map(|k| format!("{k:?}"))
                .collect();
            println!(
                "    {} ({}) [{}] untargetable={}",
                object.name,
                names::seat(object.controller),
                words.join(","),
                state.entity_feat[row][UNTARGETABLE_COLUMN]
            );
        }
        println!("  own permanents:");
        for object in view
            .battlefield
            .iter()
            .filter(|o| o.controller == view.seat)
        {
            println!("    {} keywords {:#x}", object.name, object.keywords);
        }
        Ok(())
    })?;
    anyhow::ensure!(found, "no cast of {spell} in turn {turn}");
    Ok(())
}

/// What `enc11-sanity` found in a set of runs.
#[derive(Default)]
struct Account {
    games: usize,
    scanned: usize,
    decisions: u64,
    /// Games the replay or its hash check refused, by reason.
    refused: BTreeMap<String, usize>,
    /// Scanned games by how their hashes were checked.
    checks: BTreeMap<&'static str, usize>,
    /// Positions by kind.
    positions: BTreeMap<&'static str, usize>,
    /// Loop guards of the rows that no input could be bound to.
    unbound_guards: usize,
    /// Guards bound to an input the replay never turned into a decision frame.
    unmatched_guards: usize,
}

/// One game's rows and what it adds to the account.
struct Gathered {
    rows: Vec<(u64, u64, Value)>,
    account: Account,
}

/// Scans every game of the runs for the positions a critic's sanity tests are
/// made of (`baylee_train::sanity11`), with the replay `convert4 --value-only`
/// converts by, and writes one JSON line per position to `out`: the record's
/// identity (`run`, `game`, `game_key`, `record_sha256`, `shard`, `offset`,
/// `len`) followed by the position's own fields, among them `kind`,
/// `input_n`, `decision_index`, `step_cursor`, `seat_input`, `seat`,
/// `candidates` (the indices the test is about), `pass_index` and
/// `played_index`. A game whose record fails the replay or its hash check is
/// counted by reason and left out; the account is printed.
pub(super) fn sanity(
    runs: &[PathBuf],
    out: &Path,
    threads: usize,
    seat: Option<u8>,
) -> anyhow::Result<()> {
    let mut rows: Vec<(usize, u64, u64, Value)> = Vec::new();
    let mut account = Account::default();
    for (index, run) in runs.iter().enumerate() {
        let gathered = sanity_run(run, threads, seat)?;
        rows.extend(
            gathered
                .rows
                .into_iter()
                .map(|(game, input_n, row)| (index, game, input_n, row)),
        );
        let part = gathered.account;
        account.games += part.games;
        account.scanned += part.scanned;
        account.decisions += part.decisions;
        account.unbound_guards += part.unbound_guards;
        account.unmatched_guards += part.unmatched_guards;
        for (reason, n) in part.refused {
            *account.refused.entry(reason).or_default() += n;
        }
        for (check, n) in part.checks {
            *account.checks.entry(check).or_default() += n;
        }
        for (kind, n) in part.positions {
            *account.positions.entry(kind).or_default() += n;
        }
    }
    rows.sort_by_key(|(run, game, input_n, row)| {
        (
            *run,
            *game,
            *input_n,
            row["kind"].as_str().unwrap_or("").to_owned(),
        )
    });
    let mut file = BufWriter::new(File::create(out).with_context(|| out.display().to_string())?);
    for (_, _, _, row) in &rows {
        serde_json::to_writer(&mut file, row)?;
        file.write_all(b"\n")?;
    }
    file.flush()?;
    let refused: usize = account.refused.values().sum();
    eprintln!(
        "[enc11-sanity] {} games, {} scanned ({}), {} refused ({}); {} decision frames; positions: {}; \
         loop guards unbound {}, unmatched {}; {} rows -> {}",
        account.games,
        account.scanned,
        describe(account.checks.iter().map(|(k, n)| ((*k).to_owned(), *n))),
        refused,
        describe(account.refused.iter().map(|(k, n)| (k.clone(), *n))),
        account.decisions,
        describe(account.positions.iter().map(|(k, n)| ((*k).to_owned(), *n))),
        account.unbound_guards,
        account.unmatched_guards,
        rows.len(),
        out.display()
    );
    Ok(())
}

fn describe(counts: impl Iterator<Item = (String, usize)>) -> String {
    let text: Vec<String> = counts.map(|(name, n)| format!("{name} {n}")).collect();
    if text.is_empty() {
        "none".to_owned()
    } else {
        text.join(", ")
    }
}

/// A reason without what differs between games: digits as `N`, cut at a
/// brace or a line break and at 100 characters.
fn reason_class(reason: &str) -> String {
    let head = reason.split(['{', '\n']).next().unwrap_or("").trim();
    let mut out = String::new();
    let mut digits = false;
    for c in head.chars() {
        if c.is_ascii_digit() {
            if !digits {
                out.push('N');
            }
            digits = true;
        } else {
            digits = false;
            out.push(c);
        }
    }
    out.chars().take(100).collect()
}

fn sanity_run(run: &Path, threads: usize, seat: Option<u8>) -> anyhow::Result<Gathered> {
    let run_json: Value = serde_json::from_slice(
        &std::fs::read(run.join("run.json"))
            .with_context(|| format!("reading {}/run.json", run.display()))?,
    )?;
    let hands = TeamHands::from_run(&run_json);
    let games: Vec<Value> = BufReader::new(
        File::open(run.join("games.jsonl"))
            .with_context(|| format!("opening {}/games.jsonl", run.display()))?,
    )
    .lines()
    .map(|line| Ok(serde_json::from_str(&line?)?))
    .collect::<anyhow::Result<_>>()?;
    let next = AtomicUsize::new(0);
    let gathered = Mutex::new(Gathered {
        rows: Vec::new(),
        account: Account {
            games: games.len(),
            ..Account::default()
        },
    });
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(row) = games.get(index) else { break };
                    let mut local = Gathered {
                        rows: Vec::new(),
                        account: Account::default(),
                    };
                    scan_game(run, row, hands, seat, &mut local);
                    let mut all = gathered.lock().expect("gathered lock");
                    all.rows.append(&mut local.rows);
                    let (a, b) = (&mut all.account, local.account);
                    a.scanned += b.scanned;
                    a.decisions += b.decisions;
                    a.unbound_guards += b.unbound_guards;
                    a.unmatched_guards += b.unmatched_guards;
                    for (reason, n) in b.refused {
                        *a.refused.entry(reason).or_default() += n;
                    }
                    for (check, n) in b.checks {
                        *a.checks.entry(check).or_default() += n;
                    }
                    for (kind, n) in b.positions {
                        *a.positions.entry(kind).or_default() += n;
                    }
                }
            });
        }
    });
    Ok(gathered.into_inner().expect("gathered lock"))
}

/// One game of a run: its positions into `into`, or its refusal.
fn scan_game(run: &Path, row: &Value, hands: TeamHands, seat: Option<u8>, into: &mut Gathered) {
    let refuse = |into: &mut Gathered, reason: &str| {
        *into
            .account
            .refused
            .entry(reason_class(reason))
            .or_default() += 1;
    };
    let record = match crate::game::record_bytes(run, row) {
        Ok(record) => record,
        Err(error) => return refuse(into, &format!("record: {error:#}")),
    };
    let sidecar: Option<Vec<RolloutStepSidecar4>> = row
        .get("rollout_sidecar")
        .and_then(|sidecar| serde_json::from_value(sidecar.clone()).ok());
    let events = row["fallback_events"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let (guards, unbound) = sanity11::guards_of(events);
    let focal = seat.or_else(|| {
        row["focal_seat"]
            .as_u64()
            .and_then(|s| u8::try_from(s).ok())
    });
    let game_id = u32::try_from(row["i"].as_u64().unwrap_or(0)).unwrap_or(0);
    let found =
        match sanity11::scan_record(&record, game_id, sidecar.as_deref(), hands, focal, &guards) {
            Ok(found) => found,
            Err(reason) => return refuse(into, &reason),
        };
    into.account.scanned += 1;
    into.account.decisions += found.decisions;
    into.account.unbound_guards += unbound;
    into.account.unmatched_guards += found.unmatched_guards;
    *into.account.checks.entry(found.check.name()).or_default() += 1;
    for position in found.positions {
        *into.account.positions.entry(position.kind).or_default() += 1;
        let mut value = serde_json::to_value(&position).expect("a position serialises");
        let object = value.as_object_mut().expect("a position is an object");
        for (key, from) in [
            ("run", json!(run.display().to_string())),
            ("game", row["i"].clone()),
            ("game_key", row["game"].clone()),
            ("record_sha256", row["record_sha256"].clone()),
            ("shard", row["shard"].clone()),
            ("offset", row["offset"].clone()),
            ("len", row["len"].clone()),
        ] {
            object.insert(key.to_owned(), from);
        }
        into.rows
            .push((row["i"].as_u64().unwrap_or(0), position.input_n, value));
    }
}
