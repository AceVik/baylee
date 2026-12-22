//! A table has one opponent and shuffle seed. Each list plays both seats
//! against that opponent. Keep all four outcomes together for inference.

use anyhow::{Context as _, Result, ensure};
use baylee_account::ranked::Format;
use baylee_cards::decks::preset_for;
use baylee_core::preset::{AIProfile, FormatId, HouseRules, SeatController};
use baylee_engine::choice::Pending;
use baylee_gamehost::Session;
use baylee_seat::{deckbuild::check::Rows, ranked::Frozen};
use serde::Serialize;
use std::path::Path;

#[cfg(feature = "onnx")]
mod neural;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Win,
    Loss,
    Draw,
    AnswerCap,
    Error(String),
}

#[derive(Serialize)]
struct Game {
    outcome: Outcome,
    turn: u32,
    decisions: u64,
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
    delta: Option<f64>,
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
    opponent_digests: Vec<[u8; 32]>,
    base: Totals,
    challenger: Totals,
    unclean_games: u64,
    paired_mean: Option<f64>,
    lower_95: Option<f64>,
    tables: Vec<Table>,
}

impl Report {
    /// Advisory only. A house proxy cannot demonstrate a trained player's gain.
    pub(super) fn favored(&self) -> bool {
        self.pilot == NEURAL && self.lower_95.is_some_and(|lower| lower > 0.0)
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
        arms: [&Frozen; 2],
        seat: u8,
        format: Format,
        seed: u64,
        table: u32,
    ) -> Result<Game> {
        let [a, b] = if seat == 0 { arms } else { [arms[1], arms[0]] };
        let mut preset = preset_for(seed, &a.loaded, &b.loaded);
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
        let mut session = Session::new(&preset).context("could not deal the deck comparison")?;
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
                    session.pump_at_most(1);
                }
                #[cfg(feature = "onnx")]
                Self::Net(net) => {
                    if let Err(error) = neural::step(net, &mut session, seat) {
                        break Outcome::Error(format!("{error:#}"));
                    }
                }
            }
        };
        Ok(Game {
            outcome,
            turn: session.state().turn.number,
            decisions: session.decision_seq(),
        })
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

#[allow(
    clippy::too_many_arguments,
    reason = "explicitly opt in to catalog drift per comparison"
)]
pub(super) fn evaluate(
    base: &Rows,
    challenger: &Rows,
    opponents: &[Rows],
    format: Format,
    seed: u64,
    tables: u32,
    model: Option<&Path>,
    catalog_drift: bool,
) -> Result<Report> {
    ensure!(
        tables > 0 && !opponents.is_empty(),
        "a comparison needs tables and opponents"
    );
    ensure!(
        seed.checked_add(u64::from(tables - 1)).is_some(),
        "table seeds overflow"
    );
    let freeze = |deck: &Rows| {
        Frozen::from_rows(
            &deck.name,
            format.as_str(),
            format,
            &deck.main,
            &deck.sideboard,
            &deck.commanders,
        )
    };
    let base = freeze(base)?;
    let challenger = freeze(challenger)?;
    let opponents = opponents.iter().map(freeze).collect::<Result<Vec<_>>>()?;
    let mut pilot = Pilot::load(model, catalog_drift)?;
    let mut report = Report {
        build: baylee_build::short(),
        format: format.as_str(),
        rules_revision: HouseRules::ranked().rules_revision,
        pilot: if model.is_some() {
            NEURAL
        } else {
            "house_expert_proxy"
        },
        #[cfg(feature = "onnx")]
        model: None,
        opponent: "house_expert",
        base_digest: base.digest,
        challenger_digest: challenger.digest,
        opponent_digests: opponents.iter().map(|d| d.digest).collect(),
        base: Totals::default(),
        challenger: Totals::default(),
        unclean_games: 0,
        paired_mean: None,
        lower_95: None,
        tables: vec![],
    };
    let mut sum = Some(0.0);
    for i in 0..tables {
        let seed = seed + u64::from(i);
        let opponent_index = i as usize % opponents.len();
        let opponent = &opponents[opponent_index];
        let mut both = |deck: &Frozen, counts: &mut Totals| -> Result<_> {
            let play = |seat| pilot.game([deck, opponent], seat, format, seed, i);
            let [first, second] = [0, 1].map(play);
            let games = [first?, second?];
            let [a, b] = games.each_ref().map(|g| counts.score(g));
            Ok((games, a.zip(b).map(|(a, b)| a.midpoint(b))))
        };
        let (base_by_seat, before) = both(&base, &mut report.base)?;
        let (challenger_by_seat, after) = both(&challenger, &mut report.challenger)?;
        let delta = before.zip(after).map(|(b, c)| c - b);
        sum = sum.zip(delta).map(|(total, d)| total + d);
        report.tables.push(Table {
            seed,
            opponent_index,
            base_by_seat,
            challenger_by_seat,
            delta,
        });
        eprintln!(
            "paired table {}/{} complete, seed {seed}, score difference {delta:?}",
            i + 1,
            tables
        );
    }
    report.unclean_games =
        report.base.errors + report.challenger.errors + report.base.caps + report.challenger.caps;
    #[cfg(feature = "onnx")]
    if let Pilot::Net(net) = pilot {
        report.model = Some(neural::details(&net));
    }
    (report.paired_mean, report.lower_95) = estimate(sum, tables);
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
            &[opponent],
            Format::Standard,
            17,
            1,
            None,
            false,
        )?;
        assert_eq!(report.tables.len(), 1);
        assert_eq!(report.tables[0].seed, 17);
        assert_eq!(report.unclean_games, 0);
        assert_eq!(report.base.wins, 2);
        assert_eq!(report.challenger.wins, 2);
        assert_eq!(report.paired_mean, Some(0.0));
        report.lower_95 = Some(0.8);
        assert!(
            !report.favored(),
            "a proxy cannot authorize a recommendation"
        );
        Ok(())
    }

    #[test]
    fn unfinished_games_invalidate_the_comparison() {
        let mut totals = Totals::default();
        for outcome in [Outcome::AnswerCap, Outcome::Error("refusal".into())] {
            let score = totals.score(&Game {
                outcome,
                turn: 8,
                decisions: 123,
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
