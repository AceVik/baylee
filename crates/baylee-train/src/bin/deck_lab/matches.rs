//! A table has one opponent and shuffle seed. Each list plays both seats
//! against that opponent. Keep all four outcomes together for inference.

use anyhow::{Context as _, Result, ensure};
use baylee_account::ranked::Format;
use baylee_cards::decks::{LoadedDeck, preset_for};
use baylee_core::preset::{AIProfile, FormatId, HouseRules, SeatController};
use baylee_engine::choice::Pending;
use baylee_seat::{deckbuild::check::Rows, ranked::Frozen};
use serde::Serialize;
use std::path::Path;

mod alignment;
mod exposure;
#[cfg(test)]
mod house_history;
#[cfg(feature = "onnx")]
mod neural;
mod plan_probe;
pub(super) use plan_probe::Plans;
use plan_probe::{Coverage, Observations};

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Win,
    Loss,
    Draw,
    AnswerCap,
    Error(String),
}

#[cfg(any(feature = "onnx", test))]
impl Outcome {
    // Strict validation errors can carry the private action as their cause.
    // Keep only a known failure class and the public decision coordinates.
    fn neural_failure(seat: u8, seq: u64, error: &anyhow::Error) -> Self {
        let kind = match error.to_string().as_str() {
            "strict raw answer was not offered" => "answer not offered",
            "strict raw rejects a non-policy or unproven forced answer" => "unverified answer",
            _ => "neural step failed",
        };
        Self::Error(format!("{kind} at seat {seat}, decision {seq}"))
    }

    fn check_trace(&self) -> Result<()> {
        match self {
            Self::Win | Self::Draw | Self::Loss => Ok(()),
            Self::AnswerCap => anyhow::bail!("trace reached the answer cap"),
            Self::Error(error) => anyhow::bail!("trace failed: {error}"),
        }
    }
}

#[derive(Serialize)]
struct Game {
    outcome: Outcome,
    turn: u32,
    decisions: u64,
    #[cfg(test)]
    #[serde(skip)]
    history: Option<house_history::History>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    changed_names: Vec<exposure::Sighting>,
    #[serde(skip_serializing_if = "Option::is_none")]
    plan_probe: Option<Coverage>,
}

#[derive(Serialize, Default)]
struct Totals {
    wins: u64,
    draws: u64,
    losses: u64,
    caps: u64,
    errors: u64,
}

impl Totals {
    fn score(&mut self, game: &Game) -> Option<f64> {
        let (counter, points) = match &game.outcome {
            Outcome::Win => (&mut self.wins, Some(1.0)),
            Outcome::Draw => (&mut self.draws, Some(0.5)),
            Outcome::Loss => (&mut self.losses, Some(0.0)),
            Outcome::AnswerCap => (&mut self.caps, None),
            Outcome::Error(_) => (&mut self.errors, None),
        };
        *counter += 1;
        points
    }
}

#[derive(Serialize)]
struct Table {
    seed: u64,
    opponent_index: usize,
    // In each array, index 0 plays first seat and index 1 second seat.
    base_by_seat: [Game; 2],
    challenger_by_seat: [Game; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    control_by_seat: Option<[Game; 2]>,
    delta: Option<f64>,
}

#[derive(Serialize)]
struct MatchedAlternative {
    digest: [u8; 32],
    aligned_main_slots: Option<usize>,
    totals: Totals,
    challenger_minus_control: Option<f64>,
    lower_95: Option<f64>,
}

#[derive(Serialize)]
pub(super) struct Report {
    build: &'static str,
    format: &'static str,
    rules_revision: u16,
    pilot: &'static str,
    #[cfg(feature = "onnx")]
    model: Option<neural::Details>,
    opponent: &'static str,
    base_digest: [u8; 32],
    challenger_digest: [u8; 32],
    aligned_main_slots: Option<usize>,
    opponent_digests: Vec<[u8; 32]>,
    base: Totals,
    challenger: Totals,
    #[serde(skip_serializing_if = "Option::is_none")]
    control: Option<MatchedAlternative>,
    unclean_games: u64,
    paired_mean: Option<f64>,
    lower_95: Option<f64>,
    tables: Vec<Table>,
}

impl Report {
    /// Advisory only. A house proxy cannot demonstrate a trained player's gain.
    pub(super) fn favored(&self) -> bool {
        self.pilot == NEURAL
            && self.unclean_games == 0
            && self.lower_95.is_some_and(|lower| lower > 0.0)
            && self
                .control
                .as_ref()
                .is_none_or(|c| c.lower_95.is_some_and(|lower| lower > 0.0))
    }

    pub(super) fn same_pilot(&self, other: &Self) -> bool {
        #[cfg(feature = "onnx")]
        if self.pilot == NEURAL {
            return self
                .model
                .as_ref()
                .zip(other.model.as_ref())
                .is_some_and(|(a, b)| a.same_export(b));
        }
        self.pilot == other.pilot
    }
}

const NEURAL: &str = "strict_raw_k2";
const CAP: u64 = 5000;

enum Pilot {
    House,
    #[cfg(feature = "onnx")]
    Net(Box<baylee_train::netplay4::NetPlayer4>),
}

impl Pilot {
    fn load(model: Option<&Path>, catalog_drift: bool) -> Result<Self> {
        ensure!(
            model.is_some() || !catalog_drift,
            "--catalog-drift requires --model"
        );
        match model {
            None => Ok(Self::House),
            #[cfg(feature = "onnx")]
            Some(path) => neural::load(path, catalog_drift),
            #[cfg(not(feature = "onnx"))]
            Some(_) => anyhow::bail!("--model requires the onnx feature"),
        }
    }

    fn game(
        &mut self,
        arms: [&LoadedDeck; 2],
        seat: u8,
        format: Format,
        seed: u64,
        table: u32,
        mut observations: Observations<'_>,
    ) -> Result<Game> {
        let [a, b] = if seat == 0 { arms } else { [arms[1], arms[0]] };
        let mut preset = preset_for(seed, a, b);
        let (kind, life) = match format {
            Format::Standard => (FormatId::Freeform, 20),
            Format::Highlander => (FormatId::Highlander, 20),
            Format::Commander => (FormatId::Commander, 40),
        };
        preset.house_rules = HouseRules::ranked();
        preset.format = kind;
        for chair in &mut preset.seats {
            chair.controller = SeatController::Ai(AIProfile::EXPERT);
            chair.starting_life = Some(life);
        }
        let mut session = observations
            .deal(&preset)
            .context("could not deal the deck comparison")?;
        // The game id supplies the house policy seed, separate from the shuffle.
        session.describe(format!("deck-lab-{table}"), vec!["0".into(), "1".into()]);
        session.set_fair_scouting(true);
        session.discard_frames();
        #[cfg(feature = "onnx")]
        if let Self::Net(net) = self {
            ensure!(
                session.take_over(baylee_core::ids::PlayerId::new(seat)),
                "seat unavailable"
            );
            net.reseed(u64::from(table));
            net.init_game(&preset);
        }
        // Also bound steps that do not advance decision_seq (settings, stalled pump).
        let mut budget = CAP;
        let outcome = loop {
            if let Pending::GameOver(result) = session.pending() {
                break match session.winning_seats(*result).as_slice() {
                    [] => Outcome::Draw,
                    [winner] if winner.get() == seat => Outcome::Win,
                    [_] => Outcome::Loss,
                    _ => anyhow::bail!("unexpected team result in duel"),
                };
            }
            if budget == 0 || session.decision_seq() >= CAP {
                break Outcome::AnswerCap;
            }
            budget -= 1;
            match self {
                Self::House => {
                    if !session.needs_pump() {
                        break Outcome::Error("no active seat at a house table".into());
                    }
                    if observations.active() {
                        let view = session.observe_view(baylee_core::ids::PlayerId::new(seat));
                        observations.note(&view);
                    }
                    session.pump_at_most(1);
                }
                #[cfg(feature = "onnx")]
                Self::Net(net) => {
                    if let Err(error) = neural::step(net, &mut session, seat, &mut observations) {
                        break Outcome::neural_failure(seat, session.decision_seq(), &error);
                    }
                }
            }
        };
        #[cfg(feature = "onnx")]
        if let Some(writer) = observations.trace {
            outcome.check_trace()?;
            let (plan, coverage) = observations.probe.as_mut().context("missing plan")?;
            coverage.trace =
                Some(writer.finish(coverage.neural_decisions, &session.take_record(), plan)?);
        }
        let game = Game {
            outcome,
            turn: session.state().turn.number,
            decisions: session.decision_seq(),
            #[cfg(test)]
            history: None,
            changed_names: observations.names,
            plan_probe: observations.probe.map(|(_, coverage)| coverage),
        };
        #[cfg(test)]
        let game =
            game.finish_history(seat, observations.record_house, || session.take_record())?;
        Ok(game)
    }
}

// Score differences are bounded by [-1, 1]. Treating the two seats as
// independent would shrink the interval. This one-sided Hoeffding bound
// covers one prespecified comparison over independent shuffles conditional
// on this opponent schedule; it does not certify a winner across searches.
fn estimate(sum: Option<f64>, tables: u32) -> (Option<f64>, Option<f64>) {
    let n = f64::from(tables);
    let mean = sum.map(|total| total / n);
    (
        mean,
        mean.map(|m| (m - (2.0 * 20_f64.ln() / n).sqrt()).max(-1.0)),
    )
}

impl Report {
    fn new(
        format: Format,
        neural: bool,
        base: &Frozen,
        challenger: &Frozen,
        aligned_main_slots: Option<usize>,
        opponents: &[Frozen],
        alternative: Option<(&Frozen, &mut LoadedDeck)>,
    ) -> Self {
        Self {
            build: baylee_build::short(),
            format: format.as_str(),
            rules_revision: HouseRules::ranked().rules_revision,
            pilot: if neural { NEURAL } else { "house_expert_proxy" },
            #[cfg(feature = "onnx")]
            model: None,
            opponent: "house_expert",
            base_digest: base.digest,
            challenger_digest: challenger.digest,
            aligned_main_slots,
            opponent_digests: opponents.iter().map(|d| d.digest).collect(),
            base: Totals::default(),
            challenger: Totals::default(),
            control: alternative.map(|(deck, alt)| MatchedAlternative {
                digest: deck.digest,
                aligned_main_slots: alignment::align(&base.loaded.main, &mut alt.main),
                totals: Totals::default(),
                challenger_minus_control: None,
                lower_95: None,
            }),
            unclean_games: 0,
            paired_mean: None,
            lower_95: None,
            tables: vec![],
        }
    }

    fn summarize(&mut self, mut sum: Option<f64>, against_control: Option<f64>, tables: u32) {
        self.unclean_games =
            self.base.errors + self.challenger.errors + self.base.caps + self.challenger.caps;
        if let Some(control) = &mut self.control {
            self.unclean_games += control.totals.errors + control.totals.caps;
            if self.unclean_games == 0 {
                (control.challenger_minus_control, control.lower_95) =
                    estimate(against_control, tables);
            } else {
                sum = None;
            }
        }
        (self.paired_mean, self.lower_95) = estimate(sum, tables);
    }
}

fn freeze(format: Format, deck: &Rows) -> Result<Frozen> {
    Frozen::from_rows(
        &deck.name,
        format.as_str(),
        format,
        &deck.main,
        &deck.sideboard,
        &deck.commanders,
    )
}

fn check_schedule(opponents: &[Rows], seed: u64, tables: u32) -> Result<()> {
    ensure!(
        tables > 0 && !opponents.is_empty(),
        "a comparison needs tables and opponents"
    );
    ensure!(
        seed.checked_add(u64::from(tables - 1)).is_some(),
        "table seeds overflow"
    );
    Ok(())
}

struct Pairing<'a> {
    pilot: &'a mut Pilot,
    opponent: &'a LoadedDeck,
    table: u32,
    seed: u64,
    format: Format,
    #[cfg(test)]
    record_house: bool,
    #[cfg(feature = "onnx")]
    export: Option<&'a TraceExport<'a>>,
}

impl Pairing<'_> {
    fn both(
        &mut self,
        deck: &LoadedDeck,
        counts: &mut Totals,
        names: &[exposure::Sighting],
        plan: Option<(&crate::Plan, &str, [u8; 32])>,
    ) -> Result<([Game; 2], Option<f64>)> {
        #[cfg(test)]
        if self.record_house {
            ensure!(matches!(self.pilot, Pilot::House) && names.is_empty() && plan.is_none());
            #[cfg(feature = "onnx")]
            ensure!(self.export.is_none());
        }
        let arms = [deck, self.opponent];
        let mut play = |seat| {
            let observations = Observations::new(names, plan.map(|p| p.0));
            #[cfg(test)]
            let observations = Observations {
                record_house: self.record_house,
                ..observations
            };
            #[cfg(feature = "onnx")]
            let observations = if let (Some(export), Some((p, arm, digest))) = (self.export, plan) {
                use plan_probe::trace::{Header, Writer, fingerprint};
                let header = Header {
                    arm,
                    table: self.table,
                    seat,
                    format: self.format.as_str(),
                    rules_revision: HouseRules::ranked().rules_revision,
                    deck_digest: digest,
                    export_sha256: &export.model,
                    plan_sha256: fingerprint(&p.report())?,
                };
                Observations {
                    trace: Some(Writer::open(export.dir, &header, export.replay)?),
                    ..observations
                }
            } else {
                observations
            };
            self.pilot
                .game(arms, seat, self.format, self.seed, self.table, observations)
        };
        let games = [play(0)?, play(1)?];
        let [a, b] = games.each_ref().map(|g| counts.score(g));
        Ok((games, a.zip(b).map(|(a, b)| a.midpoint(b))))
    }
}

#[cfg(feature = "onnx")]
struct TraceExport<'a> {
    dir: &'a Path,
    model: String,
    replay: bool,
}

#[cfg(feature = "onnx")]
fn trace_export<'a>(pilot: &Pilot, plans: Option<&'a Plans>) -> Result<Option<TraceExport<'a>>> {
    match (pilot, plans.and_then(|p| p.trace.as_ref())) {
        (Pilot::Net(net), Some((dir, mode))) => {
            let replay = *mode == crate::ProbeMode::Replay;
            ensure!(
                !replay || net.model_identity().encoder_version == 11,
                "replay requires Encoder 11"
            );
            Ok(Some(TraceExport {
                dir,
                replay,
                // Match the report's JSON representation, including map order.
                model: plan_probe::trace::fingerprint(&serde_json::json!([
                    NEURAL,
                    net.model_identity(),
                    net.catalog_binding()
                ]))?,
            }))
        }
        (_, Some(_)) => anyhow::bail!("tracing requires a neural pilot"),
        (_, None) => Ok(None),
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "explicitly opt in to catalog drift per comparison"
)]
pub(super) fn evaluate(
    base: &Rows,
    challenger: &Rows,
    control: Option<&Rows>,
    opponents: &[Rows],
    format: Format,
    seed: u64,
    tables: u32,
    model: Option<&Path>,
    catalog_drift: bool,
    plans: Option<&Plans>,
) -> Result<Report> {
    check_schedule(opponents, seed, tables)?;
    let base = freeze(format, base)?;
    let challenger = freeze(format, challenger)?;
    let mut trial = challenger.loaded.clone();
    let aligned_main_slots = alignment::align(&base.loaded.main, &mut trial.main);
    let control = control.map(|deck| freeze(format, deck)).transpose()?;
    let mut alternative = control.as_ref().map(|deck| deck.loaded.clone());
    if let Some(plans) = plans {
        plans.check_registrations(&base.loaded, &trial, alternative.as_ref())?;
    }
    let opponents = opponents
        .iter()
        .map(|deck| freeze(format, deck))
        .collect::<Result<Vec<_>>>()?;
    let mut pilot = Pilot::load(model, catalog_drift)?;
    #[cfg(feature = "onnx")]
    let export = trace_export(&pilot, plans)?;
    let mut report = Report::new(
        format,
        model.is_some(),
        &base,
        &challenger,
        aligned_main_slots,
        &opponents,
        control.as_ref().zip(alternative.as_mut()),
    );
    let removed = exposure::excess(&base.loaded, &trial);
    let added = exposure::excess(&trial, &base.loaded);
    let other = alternative
        .as_ref()
        .map_or_default(|d| exposure::excess(d, &base.loaded));
    let mut sum = Some(0.0);
    let mut against_control = Some(0.0);
    for i in 0..tables {
        let seed = seed + u64::from(i);
        let opponent_index = i as usize % opponents.len();
        let mut pairing = Pairing {
            pilot: &mut pilot,
            opponent: &opponents[opponent_index].loaded,
            table: i,
            format,
            seed,
            #[cfg(test)]
            record_house: false,
            #[cfg(feature = "onnx")]
            export: export.as_ref(),
        };
        let (base_by_seat, before) = pairing.both(
            &base.loaded,
            &mut report.base,
            &removed,
            plans.map(|p| (&p.base, "base", base.digest)),
        )?;
        let (challenger_by_seat, after) = pairing.both(
            &trial,
            &mut report.challenger,
            &added,
            plans.map(|p| (&p.challenger, "challenger", challenger.digest)),
        )?;
        let control_by_seat =
            if let Some((deck, control)) = alternative.as_ref().zip(report.control.as_mut()) {
                let (games, score) = pairing.both(
                    deck,
                    &mut control.totals,
                    &other,
                    plans
                        .and_then(|p| p.control.as_ref())
                        .map(|p| (p, "control", control.digest)),
                )?;
                let diff = score.zip(after).map(|(c, a)| a - c);
                against_control = against_control.zip(diff).map(|(total, d)| total + d);
                Some(games)
            } else {
                None
            };
        let delta = before.zip(after).map(|(b, c)| c - b);
        sum = sum.zip(delta).map(|(total, d)| total + d);
        report.tables.push(Table {
            seed,
            opponent_index,
            base_by_seat,
            challenger_by_seat,
            control_by_seat,
            delta,
        });
        eprintln!(
            "paired table {}/{} complete, seed {seed}, score difference {delta:?}",
            i + 1,
            tables
        );
    }
    report.summarize(sum, against_control, tables);
    #[cfg(feature = "onnx")]
    if let Pilot::Net(net) = pilot {
        report.model = Some(neural::details(&net));
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seat_swap_uses_the_same_deal_for_both_lists() -> Result<()> {
        let deck = Rows {
            name: "Bears".into(),
            main: vec!["24 Forest".into(), "36 Grizzly Bears".into()],
            ..Rows::default()
        };
        let opponent = Rows {
            name: "Lands".into(),
            main: vec!["60 Mountain".into()],
            ..Rows::default()
        };
        let mut report = evaluate(
            &deck,
            &deck,
            Some(&deck),
            &[opponent],
            Format::Standard,
            17,
            1,
            None,
            false,
            None,
        )?;
        assert_eq!(report.tables.len(), 1);
        assert_eq!(report.aligned_main_slots, Some(60));
        assert_eq!(report.tables[0].seed, 17);
        assert_eq!(report.unclean_games, 0);
        assert_eq!(report.base.wins, 2);
        assert_eq!(report.challenger.wins, 2);
        let control = report.control.as_ref().unwrap();
        assert_eq!(control.totals.wins, 2);
        assert_eq!(control.challenger_minus_control, Some(0.0));
        assert_eq!(control.aligned_main_slots, Some(60));
        assert!(report.tables[0].control_by_seat.is_some());
        assert_eq!(report.paired_mean, Some(0.0));
        report.lower_95 = Some(0.8);
        assert!(
            !report.favored(),
            "a proxy cannot authorize a recommendation"
        );
        report.pilot = NEURAL;
        assert!(!report.favored(), "must also beat the control");
        report.control.as_mut().unwrap().lower_95 = Some(0.1);
        assert!(report.favored());
        report.unclean_games = 1;
        assert!(!report.favored());
        Ok(())
    }

    #[test]
    fn private_actions_never_enter_a_failure_report() {
        let errors = [
            anyhow::anyhow!("sensitive hand").context("strict raw answer was not offered"),
            anyhow::anyhow!("sensitive hand"),
        ];
        for error in errors {
            let outcome = Outcome::neural_failure(1, 382, &error);
            let report = serde_json::to_string(&outcome).unwrap();
            let diagnostic = outcome.check_trace().unwrap_err().to_string();
            for text in [report, diagnostic] {
                assert!(text.contains("seat 1, decision 382"));
                assert!(!text.contains("sensitive hand"));
            }
        }
    }

    #[test]
    fn unfinished_games_invalidate_the_comparison() {
        let mut totals = Totals::default();
        for outcome in [Outcome::AnswerCap, Outcome::Error("refusal".into())] {
            assert!(outcome.check_trace().is_err());
            let score = totals.score(&Game {
                outcome,
                turn: 8,
                decisions: 123,
                history: None,
                changed_names: vec![],
                plan_probe: None,
            });
            assert_eq!(estimate(score, 64), (None, None));
        }
        assert_eq!((totals.caps, totals.errors, totals.losses), (1, 1, 0));
        assert!(estimate(Some(1.0), 1).1.unwrap() < 0.0);
        assert!(estimate(Some(64.0), 64).1.unwrap() > 0.0);
    }

    #[test]
    fn a_requested_model_never_falls_back_to_the_house() {
        assert!(Pilot::load(None, true).is_err());
        assert!(Pilot::load(Some(Path::new("nonexistent_model")), false).is_err());
    }
}
