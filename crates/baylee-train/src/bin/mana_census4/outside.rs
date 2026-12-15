//! Where the Mana-AI does not decide a payment, and why (`Outside`), counted
//! over recorded games: a report, not a verdict (`cargo test ... outside_report
//! -- --ignored --nocapture`).
//!
//! The replay is the census's (every snapshot hash checked). At each seat's
//! first mana tap of a chain, the chain's end says what was paid for:
//! a spell cast (the client's path is asked, as `mana_ai::plan_for` asks it:
//! price from the card, way `Normal`, the planner's plan, then
//! `Engine::decide`), an activated ability (the net is never asked), or
//! neither (floating mana, a pass, a payment window).
//!
//! The price the client passes is rebuilt from what the client reads: a hand
//! card's price (`spell_price`) less delve, the engine's named way for a card
//! in a pile, a commander's printed cost plus its tax. A kicker card is
//! priced as unkicked (the client's mode plan is not rebuilt here).
//!
//! Environment: `OUTSIDE_LIVE` (a directory of `*.jsonl.gz` records),
//! `OUTSIDE_RUNS` (`:`-separated indexed run roots), `OUTSIDE_OUT` (report
//! path, `.md`; a `.json` of the tallies goes beside it), `OUTSIDE_MAX`
//! (games per source, for a smoke run).

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, ensure};
use baylee_ai::mana::{Engine, Outside, Payment, Question};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeKind, LegalActions, Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_gamehost::record::{Line, MindKind, Source};
use baylee_view::PlayerView;
use rayon::prelude::*;
use serde::Serialize;

use super::situation::source_ids;

/// One cell of the report.
#[derive(Default, Serialize, Clone)]
struct Tally {
    /// Chains of taps that ended in a spell cast.
    spells: u64,
    /// Chains of taps that ended in an activated ability.
    abilities: u64,
    /// Chains that ended in a pass, another action, or never.
    other_chains: u64,
    /// Taps made in a window that is not a priority (an owed cost).
    window_taps: u64,
    /// Casts with no tap before them (floating mana, a free cost).
    casts_without_taps: u64,
    /// Spells the net decided (assessed, and its pick played or the same).
    decided: u64,
    /// Of those, the net picked another payment than the planner.
    disagreed: u64,
    /// Spells outside, by reason.
    outside: BTreeMap<String, u64>,
    /// Kicker cards cast (priced as unkicked here).
    kicker_spells: u64,
    /// Spell cards by reason (and `decided`).
    cards: BTreeMap<String, BTreeMap<String, u64>>,
    /// Source cards of the abilities paid.
    abilities_by_card: BTreeMap<String, u64>,
    /// Where the `not_from_hand` spells were.
    zones: BTreeMap<String, u64>,
}

impl Tally {
    fn add(&mut self, other: &Self) {
        self.spells += other.spells;
        self.abilities += other.abilities;
        self.other_chains += other.other_chains;
        self.window_taps += other.window_taps;
        self.casts_without_taps += other.casts_without_taps;
        self.decided += other.decided;
        self.disagreed += other.disagreed;
        self.kicker_spells += other.kicker_spells;
        for (key, n) in &other.outside {
            *self.outside.entry(key.clone()).or_default() += n;
        }
        for (reason, cards) in &other.cards {
            let into = self.cards.entry(reason.clone()).or_default();
            for (card, n) in cards {
                *into.entry(card.clone()).or_default() += n;
            }
        }
        for (card, n) in &other.abilities_by_card {
            *self.abilities_by_card.entry(card.clone()).or_default() += n;
        }
        for (zone, n) in &other.zones {
            *self.zones.entry(zone.clone()).or_default() += n;
        }
    }
}

/// `(source, format, seat kind)` -> tally.
type Cells = BTreeMap<(String, String, String), Tally>;

#[derive(Default)]
struct Outcome {
    cells: Cells,
    games: BTreeMap<(String, String), u64>,
    failed: BTreeMap<(String, String), u64>,
}

fn format_name(format: baylee_core::preset::FormatId) -> &'static str {
    use baylee_core::preset::FormatId;
    match format {
        FormatId::Commander => "Commander",
        FormatId::Highlander => "Highlander",
        FormatId::Freeform | FormatId::Custom => "Standard (Freeform)",
    }
}

const fn tapped(action: &PlayerAction) -> Option<ObjectId> {
    match action {
        PlayerAction::ActivateManaAbility { source }
        | PlayerAction::ActivateAbility { source, .. } => Some(*source),
        _ => None,
    }
}

enum End {
    Cast(ObjectId),
    Ability(ObjectId),
    Other,
}

/// The seat's chain of taps from `start`: its end, the index of its last line.
fn chain(lines: &[Line], start: usize, seat: u8, sources: &BTreeSet<ObjectId>) -> (End, usize) {
    for (index, line) in lines.iter().enumerate().skip(start) {
        let Line::Input {
            seat: by, action, ..
        } = line
        else {
            continue;
        };
        if *by != seat || action.is_automation_setting() {
            continue;
        }
        match action {
            PlayerAction::CastSpell { card } => return (End::Cast(*card), index),
            PlayerAction::PassPriority => return (End::Other, index),
            PlayerAction::ChooseColor { .. } | PlayerAction::ChooseManaAbility { .. } => {}
            _ => match tapped(action) {
                Some(id) if sources.contains(&id) => {}
                Some(id) => return (End::Ability(id), index),
                None => return (End::Other, index),
            },
        }
    }
    (End::Other, lines.len())
}

/// The price the client asks the net about, as `mana_run::spell_cost` reads it.
fn client_cost(
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    caster: PlayerId,
) -> Option<ManaCost> {
    if let Some(hand) = view.hand.iter().find(|hand| hand.id == card) {
        let (price, _) = baylee_ai::mana::price_of(view, legal, hand)?;
        return Some(baylee_ai::less_delve(view, card, hand.card, price));
    }
    if let Some(cost) = legal
        .cast_ways
        .iter()
        .filter(|(id, _)| *id == card)
        .map(|(_, way)| way.cost)
        .min_by_key(ManaCost::cmc)
    {
        return Some(cost);
    }
    let commander = view
        .seat(caster)?
        .commanders
        .iter()
        .find(|c| c.object == card)?;
    let identity = commander.card?;
    let def = baylee_cards::by_index(identity.index)?;
    let face = def
        .faces
        .get(usize::from(identity.face))
        .or(def.faces.first())?;
    Some(baylee_ai::spell_price(
        view,
        card,
        Some(identity),
        legal,
        CastModeKind::Normal,
        face.mana_cost.with_more_generic(2 * commander.casts),
    ))
}

fn card_name(view: &PlayerView, card: ObjectId, caster: PlayerId) -> String {
    view.hand
        .iter()
        .find(|hand| hand.id == card)
        .map(|hand| hand.name.clone())
        .or_else(|| view.object(card).map(|o| o.name.to_string()))
        .or_else(|| {
            view.seat(caster)?
                .commanders
                .iter()
                .find(|c| c.object == card)
                .map(|c| c.name.clone())
        })
        .unwrap_or_else(|| "?".to_owned())
}

/// Asks the client's path about the spell `card`; `None` tally key is "decided".
fn ask(
    engine: &mut Engine,
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    format: u8,
    cell: &mut Tally,
) {
    let caster = view.decision_player.unwrap_or(view.seat);
    let name = card_name(view, card, caster);
    cell.spells += 1;
    if view
        .hand
        .iter()
        .find(|hand| hand.id == card)
        .and_then(|hand| baylee_cards::by_index(hand.card.index))
        .is_some_and(|def| def.faces[0].kicked_targets.is_some())
    {
        cell.kicker_spells += 1;
    }
    let Some(pool) = view.seat(caster).map(|seat| seat.mana_pool) else {
        return;
    };
    let cost = client_cost(view, legal, card, caster);
    let heuristic = cost.as_ref().and_then(|cost| {
        baylee_ai::plan_for_spell(cost, &pool, view, legal, card, CastModeKind::Normal)
    });
    let price = cost.unwrap_or(ManaCost::ZERO);
    let question = Question {
        view,
        legal,
        spell: card,
        way: CastModeKind::Normal,
        cost: &price,
        format: Some(format),
    };
    let _ = engine.ledger().take_counts();
    let mut replan = |admit: &dyn Fn(ObjectId) -> bool| {
        baylee_ai::plan_for_spell_among(
            &price,
            &pool,
            view,
            legal,
            card,
            CastModeKind::Normal,
            admit,
        )
    };
    engine.decide(Payment::Net, &question, heuristic, &mut replan);
    let counts = engine.ledger().take_counts();
    let why: Vec<Outside> = Outside::ALL
        .into_iter()
        .filter(|why| counts.outside_of(*why) > 0)
        .collect();
    let key = if let Some(why) = why.first() {
        if *why == Outside::NotFromHand {
            *cell.zones.entry(zone_of(view, card, caster)).or_default() += 1;
        }
        *cell.outside.entry(why.name().to_owned()).or_default() += 1;
        why.name().to_owned()
    } else {
        cell.decided += 1;
        if counts.disagreements > 0 {
            cell.disagreed += 1;
        }
        "decided".to_owned()
    };
    *cell.cards.entry(key).or_default().entry(name).or_default() += 1;
}

/// Where a spell that is not in the hand is.
fn zone_of(view: &PlayerView, card: ObjectId, caster: PlayerId) -> String {
    let held =
        |zones: &Vec<Vec<baylee_view::PublicObject>>| zones.iter().flatten().any(|o| o.id == card);
    if view
        .seat(caster)
        .is_some_and(|seat| seat.commanders.iter().any(|c| c.object == card))
        && view
            .object(card)
            .is_none_or(|o| !view.stack.iter().any(|s| s.id == o.id))
    {
        "command zone".to_owned()
    } else if held(&view.graveyards) {
        "graveyard".to_owned()
    } else if held(&view.exile) {
        "exile".to_owned()
    } else if view.library_tops.iter().any(|o| o.id == card) {
        "library top".to_owned()
    } else {
        "elsewhere (stack, battlefield, unknown)".to_owned()
    }
}

fn seat_kind(by: Source, mind: Option<MindKind>) -> &'static str {
    match (by, mind) {
        (Source::House | Source::StandIn | Source::Clock, _) => "house",
        (Source::Seat, Some(MindKind::Human)) => "human",
        (Source::Seat, Some(MindKind::House)) => "house",
        (Source::Seat, Some(MindKind::LlmApi | MindKind::LlmCli)) => "llm",
        (Source::Seat, Some(_)) => "other",
        (Source::Seat, None) => "undeclared",
    }
}

fn game(source: &str, lines: &[Line], out: &mut Outcome) -> anyhow::Result<()> {
    let Some(Line::Header {
        preset,
        hash,
        record,
        ..
    }) = lines.first()
    else {
        anyhow::bail!("no header");
    };
    ensure!(
        *record == baylee_gamehost::record::RECORD_VERSION,
        "unsupported record version {record}"
    );
    let mut session = Session::new(preset).context("session could not be built")?;
    check_hash(&session, hash).context("snapshot mismatch at the header")?;
    for seat in 0..preset.seats.len() {
        session.take_over(PlayerId::new(u8::try_from(seat)?));
    }
    let format = format_name(preset.format);
    let format_byte = preset.format as u8;
    let mut cells = Cells::new();
    let mut engine = Engine::embedded();
    let mut chain_until = [0_usize; 8];
    let mut minds: [Option<MindKind>; 8] = [None; 8];
    for (index, line) in lines.iter().enumerate().skip(1) {
        if let Line::DeclaredMind { seat, mind, .. } = line
            && let Some(slot) = minds.get_mut(usize::from(*seat))
        {
            *slot = Some(mind.kind);
            continue;
        }
        let Line::Input {
            n,
            at,
            seat,
            by,
            action,
            hash,
            ..
        } = line
        else {
            continue;
        };
        ensure!(usize::from(*seat) < chain_until.len(), "invalid seat");
        let player = PlayerId::new(*seat);
        let in_chain = index <= chain_until[usize::from(*seat)];
        let kind = seat_kind(*by, minds[usize::from(*seat)]);
        let key = (source.to_owned(), format.to_owned(), kind.to_owned());
        if !in_chain && matches!(action, PlayerAction::CastSpell { .. }) {
            cells.entry(key.clone()).or_default().casts_without_taps += 1;
        }
        if !in_chain
            && matches!(
                action,
                PlayerAction::ActivateManaAbility { .. } | PlayerAction::ActivateAbility { .. }
            )
        {
            match session.view_for_with_context(player) {
                Some((Pending::Priority { legal, .. }, view)) => {
                    let sources = source_ids(&view, &legal);
                    if tapped(action).is_some_and(|id| sources.contains(&id)) {
                        let (end, last) = chain(lines, index, *seat, &sources);
                        chain_until[usize::from(*seat)] = last;
                        let cell = cells.entry(key).or_default();
                        match end {
                            End::Cast(card) => {
                                ask(&mut engine, &view, &legal, card, format_byte, cell);
                            }
                            End::Ability(id) => {
                                cell.abilities += 1;
                                let caster = view.decision_player.unwrap_or(view.seat);
                                *cell
                                    .abilities_by_card
                                    .entry(card_name(&view, id, caster))
                                    .or_default() += 1;
                            }
                            End::Other => cell.other_chains += 1,
                        }
                    }
                }
                Some(_) => cells.entry(key).or_default().window_taps += 1,
                None => {}
            }
        }
        session.tell_time(*at);
        session
            .act_slice(player, action.clone(), 0)
            .map_err(|error| anyhow::anyhow!("input {n} refused: {error}"))?;
        check_hash(&session, hash).with_context(|| format!("diverged after an input"))?;
    }
    for (key, cell) in cells {
        out.cells.entry(key).or_default().add(&cell);
    }
    *out.games
        .entry((source.to_owned(), format.to_owned()))
        .or_default() += 1;
    Ok(())
}

fn check_hash(session: &Session, expected: &str) -> anyhow::Result<()> {
    let actual = format!("{:016x}", session.snapshot_hash());
    ensure!(expected == actual, "snapshot mismatch");
    Ok(())
}

fn merge(into: &mut Outcome, from: Outcome) {
    for (key, cell) in from.cells {
        into.cells.entry(key).or_default().add(&cell);
    }
    for (key, n) in from.games {
        *into.games.entry(key).or_default() += n;
    }
    for (key, n) in from.failed {
        *into.failed.entry(key).or_default() += n;
    }
}

fn parse(bytes: &[u8]) -> anyhow::Result<Vec<Line>> {
    bytes
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).context("record line"))
        .collect()
}

/// A failure's class: no path, no counts, only what went wrong and in which build.
fn failure_class(error: &anyhow::Error, lines: Option<&[Line]>) -> (String, String) {
    let build = match lines.and_then(|l| l.first()) {
        Some(Line::Header { build, record, .. }) => format!("record v{record}, {build}"),
        _ => "no header".to_owned(),
    };
    let text = format!("{error:#}");
    let class = if text.contains("unsupported record version") {
        "record version".to_owned()
    } else if text.contains("snapshot mismatch at the header") {
        "header hash differs (engine or catalogue changed since the build)".to_owned()
    } else if text.contains("diverged") {
        "diverged mid-game".to_owned()
    } else if text.contains("refused") {
        "input refused".to_owned()
    } else {
        text.chars().take(80).collect()
    };
    (class, build)
}

fn run_one(source: &str, bytes: anyhow::Result<Vec<Line>>) -> Outcome {
    let mut out = Outcome::default();
    match bytes {
        Ok(lines) => {
            if let Err(error) = game(source, &lines, &mut out) {
                out = Outcome::default();
                let (class, build) = failure_class(&error, Some(&lines));
                *out.failed
                    .entry((source.to_owned(), format!("{class} | {build}")))
                    .or_default() += 1;
            }
        }
        Err(error) => {
            let (class, build) = failure_class(&error, None);
            *out.failed
                .entry((source.to_owned(), format!("{class} | {build}")))
                .or_default() += 1;
        }
    }
    out
}

fn live(dir: &Path, max: usize) -> anyhow::Result<Outcome> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "gz"))
        .collect();
    files.sort();
    files.truncate(max);
    let parts: Vec<Outcome> = files
        .par_iter()
        .map(|path| {
            let lines = (|| {
                let file = std::fs::File::open(path)?;
                let mut bytes = Vec::new();
                flate2::read::GzDecoder::new(file)
                    .take(512 * 1024 * 1024)
                    .read_to_end(&mut bytes)?;
                parse(&bytes)
            })();
            run_one("live", lines)
        })
        .collect();
    let mut out = Outcome::default();
    for part in parts {
        merge(&mut out, part);
    }
    Ok(out)
}

fn gate(roots: &[PathBuf], max: usize) -> anyhow::Result<Outcome> {
    let mut out = Outcome::default();
    for root in roots {
        for directory in super::records::directories(root)? {
            let entries = super::records::entries(&directory)?;
            let entries = &entries[..entries.len().min(max)];
            let label = format!(
                "gate {}",
                directory
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
            );
            let parts: Vec<Outcome> = entries
                .par_iter()
                .map(|entry| run_one(&label, super::records::record(&directory, entry)))
                .collect();
            for part in parts {
                merge(&mut out, part);
            }
        }
    }
    Ok(out)
}

const REASONS: [&str; 12] = [
    "not_normal_cast",
    "not_from_hand",
    "variable_cost",
    "cost_differs",
    "classes",
    "tap_outside_classes",
    "search_cut",
    "no_payment",
    "no_heuristic_plan",
    "unrealised",
    "no_model",
    "format_unknown",
];

fn pct(n: u64, of: u64) -> String {
    if of == 0 {
        "-".to_owned()
    } else {
        format!("{:.1}%", 100.0 * n as f64 / of as f64)
    }
}

fn cell_text(n: u64, of: u64) -> String {
    format!("{n} ({})", pct(n, of))
}

fn top(cards: Option<&BTreeMap<String, u64>>, n: usize) -> String {
    let Some(cards) = cards else {
        return "none\n".to_owned();
    };
    let mut sorted: Vec<_> = cards.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let total: u64 = cards.values().sum();
    let mut text = format!("{} distinct cards, {total} payments\n\n", cards.len());
    for (card, count) in sorted.into_iter().take(n) {
        text.push_str(&format!("- {card}: {count}\n"));
    }
    text
}

fn report(out: &Outcome) -> String {
    let mut md = String::from("# Where the Mana-AI does not decide a payment\n\n");
    md.push_str(
        "Counts only. Replay: current engine, every snapshot hash checked; a game that does not \
         replay to its end is dropped whole. A payment is a seat's chain of mana taps from its \
         first tap to the action that ends it. Spell payments are asked of the client's path \
         (`Engine::decide`, way Normal, the planner's plan); ability payments are never asked.\n\n",
    );
    let mut combos: BTreeSet<(String, String)> = BTreeSet::new();
    for (source, format, _) in out.cells.keys() {
        combos.insert((source.clone(), format.clone()));
    }
    for (source, format) in combos {
        let kinds: Vec<&str> = {
            let mut k: Vec<&str> = out
                .cells
                .keys()
                .filter(|(s, f, _)| *s == source && *f == format)
                .map(|(_, _, k)| k.as_str())
                .collect();
            k.sort_unstable();
            k
        };
        let mut all = Tally::default();
        for kind in &kinds {
            all.add(&out.cells[&(source.clone(), format.clone(), (*kind).to_owned())]);
        }
        md.push_str(&format!(
            "## {format}, {source} ({} games replayed)\n\n",
            out.games
                .get(&(source.clone(), format.clone()))
                .unwrap_or(&0)
        ));
        let mut columns: Vec<(&str, &Tally)> = vec![("all seats", &all)];
        for kind in &kinds {
            columns.push((
                kind,
                &out.cells[&(source.clone(), format.clone(), (*kind).to_owned())],
            ));
        }
        md.push_str("| |");
        for (name, _) in &columns {
            md.push_str(&format!(" {name} |"));
        }
        md.push_str("\n|---|");
        for _ in &columns {
            md.push_str("---:|");
        }
        md.push('\n');
        let row = |md: &mut String, label: &str, f: &dyn Fn(&Tally) -> String| {
            md.push_str(&format!("| {label} |"));
            for (_, t) in &columns {
                md.push_str(&format!(" {} |", f(t)));
            }
            md.push('\n');
        };
        row(&mut md, "payments (spells + abilities)", &|t| {
            (t.spells + t.abilities).to_string()
        });
        row(
            &mut md,
            "abilities (net not asked), share of payments",
            &|t| cell_text(t.abilities, t.spells + t.abilities),
        );
        row(&mut md, "spells, share of payments", &|t| {
            cell_text(t.spells, t.spells + t.abilities)
        });
        row(
            &mut md,
            "spells decided by the net, share of spells",
            &|t| cell_text(t.decided, t.spells),
        );
        row(&mut md, "  of which the net picked another payment", &|t| {
            cell_text(t.disagreed, t.spells)
        });
        for reason in REASONS {
            let any = columns
                .iter()
                .any(|(_, t)| t.outside.get(reason).is_some_and(|n| *n > 0));
            if any {
                row(
                    &mut md,
                    &format!("outside `{reason}`, share of spells"),
                    &|t| cell_text(t.outside.get(reason).copied().unwrap_or(0), t.spells),
                );
            }
        }
        row(
            &mut md,
            "other tap chains (pass, other action, open)",
            &|t| t.other_chains.to_string(),
        );
        row(&mut md, "taps in a payment window (owed cost)", &|t| {
            t.window_taps.to_string()
        });
        row(&mut md, "casts with no tap before (floating, free)", &|t| {
            t.casts_without_taps.to_string()
        });
        row(&mut md, "kicker cards cast (priced as unkicked)", &|t| {
            t.kicker_spells.to_string()
        });
        md.push('\n');
        for reason in ["not_from_hand", "variable_cost", "cost_differs"] {
            md.push_str(&format!("Top 15 cards, `{reason}`: "));
            md.push_str(&top(all.cards.get(reason), 15));
            md.push('\n');
        }
        md.push_str("`not_from_hand` by zone: ");
        md.push_str(&top(Some(&all.zones), 15));
        md.push('\n');
        md.push_str("Top 15 source cards of ability payments: ");
        md.push_str(&top(Some(&all.abilities_by_card), 15));
        md.push('\n');
    }
    md.push_str("## Records that did not replay\n\n");
    if out.failed.is_empty() {
        md.push_str("none\n");
    }
    for ((source, why), n) in &out.failed {
        md.push_str(&format!("- {source}: {n} x {why}\n"));
    }
    md
}

#[test]
#[ignore = "a report: OUTSIDE_LIVE=dir OUTSIDE_RUNS=a:b OUTSIDE_OUT=x.md cargo test ... outside_report -- --ignored --nocapture"]
fn outside_report() {
    let max = std::env::var("OUTSIDE_MAX")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(usize::MAX);
    let mut out = Outcome::default();
    if let Ok(dir) = std::env::var("OUTSIDE_LIVE") {
        merge(&mut out, live(Path::new(&dir), max).expect("live records"));
    }
    if let Ok(runs) = std::env::var("OUTSIDE_RUNS") {
        let roots: Vec<PathBuf> = runs.split(':').map(PathBuf::from).collect();
        merge(&mut out, gate(&roots, max).expect("gate records"));
    }
    let md = report(&out);
    println!("{md}");
    if let Ok(path) = std::env::var("OUTSIDE_OUT") {
        let path = PathBuf::from(path);
        std::fs::write(&path, &md).expect("report written");
        let json: Vec<_> = out
            .cells
            .iter()
            .map(|((s, f, k), t)| serde_json::json!({"source": s, "format": f, "seat": k, "tally": t}))
            .collect();
        std::fs::write(
            path.with_extension("json"),
            serde_json::to_vec_pretty(&json).expect("json"),
        )
        .expect("json written");
    }
}
