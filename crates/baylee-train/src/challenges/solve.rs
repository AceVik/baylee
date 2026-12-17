use anyhow::{Context, Result, ensure};
use baylee_ai::{HeuristicAgent, intelligence::DeckIntel, mana::Payment};
use baylee_core::{
    ids::PlayerId,
    preset::{AIProfile, GamePreset},
};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_view::PlayerView;

use super::Limits;
mod finisher;

#[derive(Clone, Copy)]
pub(super) enum Solver {
    Tactic(u8),
    Burn {
        profile: AIProfile,
        seed: u64,
    },
    Combat {
        profile: AIProfile,
        seed: u64,
    },
    House {
        profile: AIProfile,
        seed: u64,
        reserve_burn: bool,
    },
}

pub(super) fn strategies(kind: super::Kind) -> Vec<Solver> {
    match kind {
        super::Kind::Daily => (0..3).map(Solver::Tactic).collect(),
        super::Kind::Weekly => (0..16)
            .flat_map(|seed| {
                [AIProfile::CASUAL, AIProfile::STEADY, AIProfile::EXPERT]
                    .into_iter()
                    .flat_map(move |profile| {
                        [
                            Solver::House {
                                profile,
                                seed,
                                reserve_burn: false,
                            },
                            Solver::Burn { profile, seed },
                            Solver::Combat { profile, seed },
                            Solver::House {
                                profile,
                                seed,
                                reserve_burn: true,
                            },
                        ]
                    })
            })
            .collect(),
    }
}

pub(super) struct Run {
    pub session: Session,
    pub record: Vec<u8>,
    pub trace: super::semantic::Trace,
    /// Whose payment the house played, seated again at the replay.
    payment: Option<Payment>,
    actions: Vec<PlayerAction>,
}

#[derive(Default, Debug)]
pub(super) struct Statistics {
    nonwinning: u32,
    turn_cap: u32,
    answer_cap: u32,
    slice_cap: u32,
    longest_turn: u32,
    lowest_opponent_life: Option<i32>,
}

impl Statistics {
    fn observe(&mut self, session: &Session) {
        self.longest_turn = self.longest_turn.max(session.state().turn.number);
        let life = session.state().players[1].life;
        self.lowest_opponent_life = Some(
            self.lowest_opponent_life
                .map_or(life, |prior| prior.min(life)),
        );
    }
}

fn session(preset: &GamePreset, payment: Option<Payment>) -> Result<Session> {
    let mut session =
        Session::new_recorded(preset, baylee_build::short()).context("challenge session")?;
    super::mana::seat(&mut session, payment);
    session.describe(uuid::Uuid::now_v7().to_string(), Vec::new());
    session.discard_frames();
    Ok(session)
}

pub(super) fn run(
    preset: &GamePreset,
    solver: Solver,
    limits: Limits,
    stats: &mut Statistics,
    payment: Option<Payment>,
) -> Result<Option<Run>> {
    let mut session = session(preset, payment)?;
    let (profile, seed) = match solver {
        Solver::Tactic(_) => (AIProfile::EXPERT, 71),
        Solver::House { profile, seed, .. }
        | Solver::Burn { profile, seed }
        | Solver::Combat { profile, seed } => (profile, seed),
    };
    let agent = HeuristicAgent::new(profile).with_seed(seed);
    let deck = DeckIntel::new(
        preset.seats[0].deck.iter().map(|card| card.card).collect(),
        Vec::new(),
    );
    let mut tactic = Tactic::new(preset, solver);
    let mut finisher = finisher::Finisher::default();
    let reserve_burn = matches!(
        solver,
        Solver::House {
            reserve_burn: true,
            ..
        }
    );
    let (mut actions, mut record) = (Vec::new(), Vec::new());
    let mut trace = super::semantic::Trace::default();
    // Engine pumping and opponent answers do not spend the human-answer budget.
    // Observe each slice for the certificate, while bounding pathological autonomous work.
    let slices = limits.answers.saturating_mul(128).min(1_000_000);
    for _ in 0..slices {
        session.pump_at_most(1);
        trace.observe(&session);
        stats.observe(&session);
        record.extend(session.take_record());
        if let Pending::GameOver(result) = session.pending() {
            stats.nonwinning += u32::from(session.winning_seats(*result) != [PlayerId::new(0)]);
            return Ok(
                (session.winning_seats(*result) == [PlayerId::new(0)]).then_some(Run {
                    session,
                    record,
                    trace,
                    payment,
                    actions,
                }),
            );
        }
        if session.state().turn.number > limits.turns {
            stats.turn_cap += 1;
            return Ok(None);
        }
        if session.needs_pump() {
            continue;
        }
        let Some((pending, view)) = session.view_for(PlayerId::new(0)) else {
            continue;
        };
        if actions.len() >= usize::try_from(limits.answers).unwrap_or(usize::MAX) {
            stats.answer_cap += 1;
            return Ok(None);
        }
        let note = session.question_note(PlayerId::new(0));
        let mut question = pending.clone();
        if reserve_burn {
            finisher.reserve(&view, &mut question);
        }
        if matches!(solver, Solver::Combat { .. }) {
            finisher::Finisher::preserve_combat_finish(&view, &mut question);
        }
        let mut action = match solver {
            Solver::Tactic(route) => tactic.answer(route, &view, &pending),
            Solver::House {
                reserve_burn: true, ..
            } => finisher.answer(&view, &pending, false),
            Solver::Burn { .. } => finisher.answer(&view, &pending, true),
            Solver::Combat { .. }
            | Solver::House {
                reserve_burn: false,
                ..
            } => None,
        }
        .unwrap_or_else(|| {
            baylee_ai::noted::answer_as_seated(
                &agent,
                view.clone(),
                &question,
                note.as_ref(),
                Some(&deck),
            )
        });
        if reserve_burn {
            finisher::Finisher::preserve_burn_finish(&view, &pending, &mut action);
        }
        ensure!(
            agent.fallbacks() == 0,
            "solver needed an unsupported-choice fallback"
        );
        session
            .act_slice(PlayerId::new(0), action.clone(), 0)
            .map_err(|error| anyhow::anyhow!("certification answer refused: {error}"))?;
        actions.push(action);
        trace.observe(&session);
        record.extend(session.take_record());
    }
    stats.slice_cap += 1;
    Ok(None)
}

/// Replays the run on a fresh table and resumes its record.
///
/// The Mana-AI the live host seats (`mana::payment`: the embedded net by
/// default, `BAYLEE_MANA_PAYMENT`) is seated for the fresh play (`session`)
/// and, before the first recorded input is replayed, at the resume
/// (`Session::resume_prepared`, as the engine-server's startup does). A run
/// is thus a function of the preset, the actions and that Mana-AI, and the
/// record it resumes is the one the host replays: the same taps, the same
/// board. The certificate is valid only for that payment mode and model sum
/// (`mana::Identity`).
pub(super) fn verify_fresh(preset: &GamePreset, run: &Run) -> Result<()> {
    let mut fresh = session(preset, run.payment)?;
    let mut record = Vec::new();
    for action in &run.actions {
        fresh.pump_at_most(128);
        record.extend(fresh.take_record());
        fresh
            .act_slice(PlayerId::new(0), action.clone(), 0)
            .map_err(anyhow::Error::msg)?;
        record.extend(fresh.take_record());
    }
    fresh.pump_at_most(128);
    record.extend(fresh.take_record());
    ensure!(
        matches!(fresh.pending(), Pending::GameOver(_)),
        "fresh run did not finish"
    );
    ensure!(
        fresh.snapshot_hash() == run.session.snapshot_hash() && record == run.record,
        "fresh opponent execution diverged"
    );
    let resumed = Session::resume_prepared(&record, |table| super::mana::seat(table, run.payment))
        .map_err(|error| anyhow::anyhow!("policy reconstruction failed: {error:?}"))?;
    ensure!(
        resumed.snapshot_hash() == fresh.snapshot_hash(),
        "resumed verification diverged"
    );
    Ok(())
}

struct Tactic {
    next: usize,
    target: u8,
    plan: Vec<(&'static str, u8)>,
}

impl Tactic {
    fn new(preset: &GamePreset, solver: Solver) -> Self {
        let mut plan = Vec::new();
        if let Solver::Tactic(route) = solver {
            // Only public opening information is used by this tactical probe.
            let life = preset.seats[1].starting_life.unwrap_or(20);
            match route {
                0 => match life {
                    5 => plan.extend([("Lightning Bolt", 0), ("Shock", 0)]),
                    7 => plan.extend([("Lightning Bolt", 0), ("Shock", 0), ("Shock", 0)]),
                    _ => {
                        plan.extend([("Lightning Bolt", 0), ("Lightning Bolt", 0), ("Shock", 0)]);
                        if life > 8 {
                            plan.push(("Shock", 0));
                        }
                    }
                },
                1 => {
                    plan.extend([("Giant Growth", 1), ("Fling", 0)]);
                    if life > 5 {
                        plan.push(("Lightning Bolt", 0));
                    }
                    if life > 8 {
                        plan.push(("Shock", 0));
                    }
                }
                _ => {
                    for at in 0..preset.seats[1].starting_battlefield.len() {
                        plan.push((if at < 2 { "Lightning Bolt" } else { "Shock" }, 2));
                    }
                    plan.push(("Giant Growth", 1));
                }
            }
        }
        Self {
            next: 0,
            target: 0,
            plan,
        }
    }

    fn answer(&mut self, route: u8, view: &PlayerView, pending: &Pending) -> Option<PlayerAction> {
        match pending {
            Pending::Mulligan { .. } => Some(PlayerAction::MulliganKeep),
            Pending::Priority { legal, .. } if view.owed.is_none() => {
                if view.active == view.seat
                    && view.stack.is_empty()
                    && let Some((name, target)) = self.plan.get(self.next)
                    && let Some(card) = view.hand.iter().find(|card| {
                        card.name == *name
                            && legal
                                .castable
                                .iter()
                                .chain(&legal.payable)
                                .any(|id| *id == card.id)
                    })
                {
                    self.next += 1;
                    self.target = *target;
                    return Some(PlayerAction::CastSpell { card: card.id });
                }
                Some(PlayerAction::PassPriority)
            }
            Pending::ChooseTargets {
                options,
                player_options,
                ..
            } => {
                if self.target == 0 && player_options.contains(&PlayerId::new(1)) {
                    return Some(PlayerAction::ChooseTargets {
                        objects: Vec::new(),
                        players: vec![PlayerId::new(1)],
                    });
                }
                let owner = PlayerId::new(u8::from(self.target == 2));
                let object = options.iter().find(|id| {
                    view.object(**id).is_some_and(|object| {
                        object.controller == owner && object.name.as_ref() == "Grizzly Bears"
                    })
                })?;
                Some(PlayerAction::ChooseObjects {
                    objects: vec![*object],
                })
            }
            Pending::ChooseCards {
                options,
                min: 1,
                max: 1,
                ..
            } if route == 1 => {
                let object = options
                    .iter()
                    .filter_map(|id| view.object(*id))
                    .max_by_key(|object| object.power)?;
                Some(PlayerAction::ChooseObjects {
                    objects: vec![object.id],
                })
            }
            Pending::ChooseAttackers { .. } if route != 2 => Some(PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            }),
            _ => None,
        }
    }
}
