//! The AI-vs-AI harness: a whole game with nobody watching.
//!
//! It lives here rather than in `baylee-ai` because an agent needs a
//! [`PlayerView`](baylee_view::PlayerView) to act, and the host owns both
//! its construction and authorization of private AI scouting. The soak test below is the acceptance-deck smoke test: it is the
//! one place where every card in the decks is actually played.

use baylee_ai::{HeuristicAgent, pending_player};
use baylee_core::ids::PlayerId;
use baylee_core::preset::GamePreset;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::Engine;
use baylee_engine::state::CardLookup;
use baylee_engine::win::GameResult;
use std::fmt::Write as _;

/// Loop-detection key: the state hash alone misses engine-side fields
/// (pass counters, priority holder), so turn/phase/step join the key.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct LoopKey {
    state: u64,
    player: u8,
    turn: u32,
    phase: baylee_engine::turn::Phase,
    step: baylee_engine::turn::Step,
    pending: u64,
}

/// The open question, in full.
///
/// This was `discriminant(&pending)` — the *kind* of question — and that is
/// blind to the one place a game legitimately asks two different questions
/// over an unchanged board: a cast in progress. The wizard lives on
/// `Engine`, not in the `GameState` the hash is taken of, so "cast a spell
/// with kicker, decline the kicker" repeated a key it had not repeated a
/// situation of, and a game was called a loop at turn 34.
///
/// Making the key finer can only lose detections, never invent them, and
/// what it loses is a loop that varies its question — which the action cap
/// still catches, now reported as [`Halt::CapReached`] rather than
/// misfiled as a loop.
fn pending_fingerprint(pending: &Pending) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{pending:?}").hash(&mut h);
    h.finish()
}

/// Why a harness game stopped.
#[derive(Clone, Debug)]
pub enum Halt {
    /// The game ended by its own rules — somebody won, or it was a draw.
    Finished(GameResult),
    /// The same decision point came round a **third** time, exactly: a real
    /// loop, and the deterministic agents would spin on it forever. The
    /// third and not the second because one repetition is not a loop — see
    /// the detector itself for the question that reopens a priority round
    /// without moving the game.
    Repeated {
        /// The action number the state was first seen at.
        first_seen: usize,
    },
    /// The action cap ran out with the game still moving. Not the same
    /// thing as a loop at all: the game was going somewhere, just slowly.
    CapReached,
}

/// What one seat looked like when the game stopped.
#[derive(Clone, Copy, Debug)]
pub struct SeatSnapshot {
    /// Life total.
    pub life: i32,
    /// Cards in hand.
    pub hand: usize,
    /// Cards left in the library — a game that is going nowhere and a game
    /// about to end on an empty draw look identical without this.
    pub library: usize,
    /// Permanents controlled.
    pub permanents: usize,
    /// How many of those are creatures.
    pub creatures: usize,
}

/// What the agents actually did, counted over the whole game.
///
/// The end state says how a game finished and not how it was played, and
/// those turned out to be very different questions: every acceptance game
/// ends, and none of them ends in combat.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    /// Lands played.
    pub lands: usize,
    /// Spells cast.
    pub spells: usize,
    /// Abilities activated by hand (mana abilities not counted).
    pub abilities: usize,
    /// Attack declarations that named at least one creature.
    pub attacks: usize,
    /// Attack declarations that named none.
    pub attacks_declined: usize,
    /// Block declarations that named at least one blocker.
    pub blocks: usize,
    /// Block declarations that named none.
    pub blocks_declined: usize,
    /// Mana abilities activated.
    pub taps: usize,
    /// Actions the engine refused because the cost could not be paid.
    ///
    /// The agent compares a card's mana *value* against the pool's total,
    /// which is a comparison that ignores colour, so this is the count of
    /// times it tapped up and then could not pay after all.
    pub refused_cost: usize,
    /// Actions the engine refused for any other reason.
    pub refused_other: usize,
    /// Answers the agent built that broke the question they answered, and
    /// refitted to it before the engine saw them
    /// (`HeuristicAgent::fallbacks`). The engine refuses none of these, so
    /// `refused_other` cannot count them: each is a defect in a picker that
    /// only this number reports.
    pub fallbacks: usize,
}

/// A played harness game, with enough of the end state to say *why* it
/// stopped.
///
/// [`play_game`] answers `Option<GameResult>`, and a `None` there covers
/// two situations that want opposite fixes: a genuine loop, and a game
/// still making progress when the cap ran out. The soak asserts on a count
/// of those `None`s and so could never explain itself.
#[derive(Clone, Debug)]
pub struct Report {
    /// Why it stopped.
    pub halt: Halt,
    /// Actions taken.
    pub actions: usize,
    /// Turn number reached.
    pub turn: u32,
    /// Phase and step it stopped in, and the question that was open —
    /// `Debug` text, because this exists to be read by a person looking at
    /// a game that stopped somewhere it should not have.
    pub at: String,
    /// Every seat, in seat order.
    pub seats: Vec<SeatSnapshot>,
    /// What the agents did, in seat order.
    pub tally: Vec<Tally>,
    /// The last handful of question/answer pairs, newest last.
    /// Kept for finished games too, so a win can be audited.
    ///
    /// A repeat says *that* the game came round again and never *how*, and
    /// the how is one line: the question asked, and what was answered to
    /// it. Kept as a short ring rather than a full trace because it is
    /// carried by every game the soak plays and only ever read by the few
    /// that stop badly.
    pub trail: Vec<String>,
}

impl Report {
    /// Whether the game reached its own ending.
    #[must_use]
    pub const fn finished(&self) -> bool {
        matches!(self.halt, Halt::Finished(_))
    }

    /// Attaches the last few question/answer pairs.
    #[must_use]
    fn with_trail(mut self, trail: Vec<String>) -> Self {
        self.trail = trail;
        self
    }
}

/// Plays a full game between the agents at the table. Returns the result,
/// or `None` when the game did not reach one — see [`play_report`] for
/// which of the two ways that happens.
///
/// # Panics
/// As [`play_report`].
pub fn play_game<L: CardLookup>(
    lookup: L,
    preset: &GamePreset,
    agents: &[HeuristicAgent],
    max_actions: usize,
) -> Option<GameResult> {
    match play_report(lookup, preset, agents, max_actions).halt {
        Halt::Finished(result) => Some(result),
        Halt::Repeated { .. } | Halt::CapReached => None,
    }
}

/// Plays a full game and reports how it ended.
///
/// One agent per seat, in seat order. It took a `[HeuristicAgent; 2]` for
/// as long as the harness only ever played duels — which meant the room a
/// host opens for three or four chairs (`docs/protocol/rooms.md` §Rooms)
/// shipped without anything ever self-playing it, and a rule that only
/// bites with more than one opponent had nowhere to fail.
///
/// An AI action the engine refuses is counted (`Tally::refused_cost` /
/// `refused_other`) and the game carries on from whatever the engine
/// published — a cast that fails late legality checks ("not enough legal
/// targets", discovered only in the wizard) is AI mis-evaluation rather
/// than an engine bug, and the engine has already put itself back on its
/// feet. The exception is an **ability the engine offered**: `LegalActions`
/// enumerated it, so refusing it is an engine bug and panics.
///
/// That last check is a **tripwire**, and its reach is whatever the agent
/// is willing to press. The paragraph it replaces claimed every refusal but
/// a late legality miss panicked; none of them did, they were counted into
/// a tally nothing asserted on. Neither of the two offer/apply
/// disagreements found by hand was sitting in that tally either:
/// reintroducing the land bug leaves this sweep green, because
/// `HeuristicAgent` never activates those lands inside the action cap and
/// no acceptance deck holds one. The systematic version is
/// `baylee-engine`'s `offer_tests`, which presses every ability the engine
/// draws whether or not anything would want to.
///
/// # Panics
/// When the engine refuses an ability it had just offered, or when
/// `agents` does not have one agent per seat.
#[allow(clippy::too_many_lines)] // one loop owns the counters, failure accounting and trace
pub fn play_report<L: CardLookup>(
    lookup: L,
    preset: &GamePreset,
    agents: &[HeuristicAgent],
    max_actions: usize,
) -> Report {
    assert_eq!(
        agents.len(),
        preset.seats.len(),
        "one agent per seat: {} agents for {} seats",
        agents.len(),
        preset.seats.len()
    );
    let mut engine = Engine::new(preset, lookup).expect("preset builds");
    let decks = crate::scouting::decks(preset);
    // The caller's agents are seated as they were built. This used to
    // overwrite every one of them with `preset.seed` — the stream that dealt
    // the hands — which is the leak #87 is about, and an offline fixture that
    // wants its chairs to differ says so itself with `with_seed`.
    let seats: Vec<_> = agents.iter().cloned().map(crate::SeatKind::Ai).collect();
    // The first index a key was seen at, and how many times it has come
    // round. Both, because the report wants the first and the halt wants the
    // count — see the comment on the check below.
    let mut seen: std::collections::HashMap<LoopKey, (usize, u32)> =
        std::collections::HashMap::new();
    let mut tally = vec![Tally::default(); preset.seats.len()];
    let mut trail: Vec<String> = Vec::with_capacity(TRAIL);
    // A trail that only lives in the returned `Report` cannot explain a
    // **panic**: the unwind takes the `Vec` with it, and a run that catches
    // the unwind has already lost the thing it was catching for. That is
    // what #167 cost — a reproduced crash whose last twenty actions existed
    // only inside a frame that was gone. With `BAYLEE_HARNESS_TRACE` set the
    // same line is written to stderr as it is recorded, so the run that dies
    // leaves its trail behind it. It is read once rather than per action,
    // and it changes no decision: a traced game and an untraced one play the
    // same moves.
    let trace = std::env::var_os("BAYLEE_HARNESS_TRACE").is_some();
    for i in 0..max_actions {
        let pending = engine.pending().clone();
        if let Pending::GameOver(result) = pending {
            return report(&engine, Halt::Finished(result), i, tally).with_trail(trail);
        }
        let player_for_hash = engine.decision_actor().or_else(|| pending_player(&pending));
        let key = LoopKey {
            state: engine.state().snapshot_hash(),
            player: player_for_hash.map_or(255, PlayerId::get),
            turn: engine.state().turn.number,
            phase: engine.state().turn.phase,
            step: engine.state().turn.step,
            pending: pending_fingerprint(&pending),
        };
        // Exact repetition: an infinite combo loop (real MTG boards allow
        // these; the deterministic agent would spin on one forever).
        //
        // The **third** sighting and not the second, because one repetition
        // is not a loop. A question that interposes itself between the last
        // pass of a priority round and the end of the step reopens that round
        // with the game in exactly the state it was in when the round began,
        // and `snapshot_hash` covers the rules state and not the engine's
        // queue of offers waiting to be made — so the two rounds hash alike.
        // A **declined miracle** is that shape and it is the commonest one
        // there is: the offer is consumed, nothing goes on the stack,
        // everybody passes again, and the step ends.
        //
        // Two of the four acceptance games were being called loops on
        // exactly that, stopped at turn 6 and turn 13 in games that go on to
        // be won on turn 7 and turn 56 — and the trail each of them printed
        // showed the step advancing three actions after the halt, which is
        // what a loop never does. A real one comes round a third time within
        // a handful of actions, so this costs a genuine detection nothing
        // but a few more samples.
        let entry = seen.entry(key).or_insert((i, 0));
        entry.1 += 1;
        if entry.1 >= 3 {
            let first_seen = entry.0;
            return report(&engine, Halt::Repeated { first_seen }, i, tally).with_trail(trail);
        }
        // `GameOver` is the only pending nobody answers, and it returned
        // above.
        let player = player_for_hash.expect("a decision point has a seat");
        // Build the ordinary view separately from the private scouting channel.
        let view = crate::view::player_view(
            engine.state(),
            player,
            i as u64,
            Some(&pending),
            &crate::view::SeatContext {
                awaiting: crate::view::awaiting_for(&engine, player),
                controls: &crate::view::player_controls(&engine),
                decision_player: pending.asked(),
                controlled_players: engine.controlled_players(player),
                deciding: crate::view::deciding(&engine),
                held: engine.automation(player).hold.suppresses(),
                owed: crate::view::owed_payment(&engine),
                library_reveal_blocked: engine.library_reveal_blocked(),
                inspected_cards: engine.inspected_cards(),
                decision_remaining_ms: None,
                policy_acts: &[],
                ballots: engine.ballots(),
                held_choices: &engine.held_choices(),
            },
            &[],
        );
        // A table builds the note of every question it sends a seat
        // (`view::decision_note`), human seats' included, so every question
        // of a sweep builds it for every seat as well: a question whose note
        // breaks is found here before a table meets it. Only the seat that
        // answers may be told.
        for seat in engine.state().players.iter().map(|p| p.id) {
            let note = crate::view::decision_note(&engine, seat);
            debug_assert!(
                note.is_none() || engine.decision_actor() == Some(seat),
                "{seat:?} was told about a question it does not answer"
            );
        }
        let crate::SeatKind::Ai(agent) = &seats[usize::from(player.get())] else {
            unreachable!()
        };
        let context = engine.decision_context();
        let scouting = agent.scouting_request(&pending).and_then(|request| {
            crate::scouting::request(&seats, &decks, engine.state(), player, request)
        });
        let fallbacks = agent.fallbacks();
        let action = scouting.as_ref().map_or_else(
            || agent.act_with_context(&view, &pending, &context),
            |report| agent.act_with_scouting(&view, &pending, &context, report),
        );
        tally[player.get() as usize].fallbacks += agent.fallbacks().saturating_sub(fallbacks);
        if trail.len() == TRAIL {
            trail.remove(0);
        }
        trail.push(format!("{i}: {} → {action:?}", short(&pending)));
        if trace {
            eprintln!("{}", annotate(trail.last().expect("just pushed"), &engine));
        }
        // Counted before it is applied, and only for the shapes that say
        // something about how the game is being *played*: an answer to a
        // trigger is not a decision anybody watches for.
        let t = &mut tally[player.get() as usize];
        match &action {
            PlayerAction::PlayLand { .. } => t.lands += 1,
            PlayerAction::CastSpell { .. } => t.spells += 1,
            PlayerAction::ActivateAbility { .. } => t.abilities += 1,
            PlayerAction::ActivateManaAbility { .. } => t.taps += 1,
            PlayerAction::DeclareAttackers { attackers } => {
                if attackers.is_empty() {
                    t.attacks_declined += 1;
                } else {
                    t.attacks += 1;
                }
            }
            PlayerAction::DeclareBlockers { blockers } => {
                if blockers.is_empty() {
                    t.blocks_declined += 1;
                } else {
                    t.blocks += 1;
                }
            }
            _ => {}
        }
        // The one refusal that is never the agent's fault, remembered before
        // the action is consumed. `LegalActions::abilities` is an
        // *enumeration*: the engine listed this exact pair as something the
        // seat may do right now, so refusing it is the two-probes
        // disagreement — the offer and the activation answering different
        // questions about the same permanent.
        //
        // A cast is deliberately not held to this. `castable` is a
        // shallower promise: modes, X and per-mode targets are only chosen
        // inside the wizard, so "not enough legal targets" can be discovered
        // there without either side being wrong. An activation chooses none
        // of those before it starts.
        let offered = match (&pending, &action) {
            (
                Pending::Priority { legal, .. },
                PlayerAction::ActivateAbility {
                    source,
                    ability_index,
                },
            ) if legal.abilities.contains(&(*source, *ability_index)) => {
                Some((*source, *ability_index))
            }
            _ => None,
        };
        if let Err(err) = engine.apply(player, action) {
            if let Some(pair) = offered {
                panic!("the engine offered {pair:?} and then refused it: {err}");
            }
            // Late legality/payment misses are AI mis-evaluation, not engine
            // bugs, and the engine has already recovered: a cast that fails
            // mid-wizard drops the wizard and re-publishes a decision point
            // (see `advance_cast_wizard`). So the game continues from
            // whatever it published — abandoning it here threw away a game
            // the engine had already put back on its feet, which is why a
            // deck change could take the soak from 3/4 finished to 1/4.
            //
            // If the agent really is stuck, the state repeats exactly and the
            // loop detector above ends the game on the next pass.
            if let Some(line) = trail.last_mut() {
                let _ = write!(line, " (refused: {err})");
                if trace {
                    eprintln!("refused: {err}");
                }
            }
            if format!("{err}").contains("cannot pay") {
                tally[player.get() as usize].refused_cost += 1;
                // A declaration whose tax is out of reach is asked again
                // unchanged. A table then declares nobody
                // (`Session::refusal_fallback`), and so does this.
                if let Pending::ChooseAttackers { .. } | Pending::ChooseBlockers { .. } = &pending
                    && let Some(nobody) = baylee_engine::choice::timeout_answer(&pending)
                {
                    // Required attackers can make the empty answer illegal
                    // too. Then the loop detector ends the game.
                    let _ = engine.apply(player, nobody);
                }
                continue;
            }
            tally[player.get() as usize].refused_other += 1;
            if let Pending::Priority { .. } = &pending {
                engine
                    .apply(player, PlayerAction::PassPriority)
                    .expect("passing is always legal");
            }
        }
    }
    report(&engine, Halt::CapReached, max_actions, tally).with_trail(trail)
}

/// How many question/answer pairs a [`Report`] keeps.
const TRAIL: usize = 24;

/// One question, short enough to put on a line.
fn short(pending: &Pending) -> String {
    // The variant, not the whole payload: a `Priority` carries every legal
    // action, and printing those is a page per line.
    match pending {
        Pending::Priority { player, .. } => format!("Priority({})", player.get()),
        other => format!("{other:?}").chars().take(200).collect(),
    }
}

/// A traced line with every `ObjectId` it mentions given its card's name.
///
/// The trail is written in `{action:?}`, and an id is the one thing a
/// person cannot look up after the fact — least of all after a panic, where
/// there is no state left to ask. The printed name is `base.name` rather
/// than the projected one because a trace has to work on an object mid-flight,
/// and a clone's layer projection is not what a reader is trying to find.
fn annotate<L: CardLookup>(line: &str, engine: &Engine<L>) -> String {
    const OPEN: &str = "ObjectId(";
    let state = engine.state();
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(OPEN) {
        let (head, tail) = rest.split_at(at + OPEN.len());
        out.push_str(head);
        let Some(end) = tail.find(')') else {
            rest = tail;
            continue;
        };
        let body = &tail[..end];
        out.push_str(body);
        if let Some(name) = body
            .split_once('#')
            .and_then(|(slot, generation)| {
                Some(baylee_core::ids::ObjectId::new(
                    slot.parse().ok()?,
                    generation.parse().ok()?,
                ))
            })
            .and_then(|id| state.object(id))
            .map(|o| (state.names.get(o.base.name), o.controller))
        {
            let (card, controller) = name;
            out.push(' ');
            out.push_str(card);
            // The controller and not just the name, because half of what a
            // trail is read for is *whose* permanent it was: "an opponent's
            // spell targets this" is a rules condition, and a line naming
            // only the card cannot say whether it held. That is not a
            // hypothetical: #167's trail was read twice, once without this
            // and once with, and the first reading had the seats crossed.
            out.push_str("@p");
            out.push_str(&controller.get().to_string());
        }
        out.push(')');
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    out
}

/// The end state, as one line per seat.
fn report<L: CardLookup>(
    engine: &Engine<L>,
    halt: Halt,
    actions: usize,
    tally: Vec<Tally>,
) -> Report {
    use baylee_core::types::TypeSet;
    use baylee_engine::zone::ZoneLocation;

    let state = engine.state();
    let battlefield = state.zones.list(ZoneLocation::Battlefield);
    let seats = (0..state.players.len())
        .map(|i| {
            let seat = PlayerId::new(u8::try_from(i).expect("a table fits in a u8"));
            let mine = || {
                battlefield
                    .iter()
                    .filter_map(|id| state.object(*id))
                    .filter(move |o| o.controller == seat)
            };
            SeatSnapshot {
                life: state.players[i].life,
                hand: state.zones.list(ZoneLocation::Hand(seat)).len(),
                library: state.zones.list(ZoneLocation::Library(seat)).len(),
                permanents: mine().count(),
                creatures: mine()
                    .filter(|o| o.characteristics().types.contains(TypeSet::CREATURE))
                    .count(),
            }
        })
        .collect();
    Report {
        halt,
        actions,
        turn: state.turn.number,
        at: format!(
            "{:?}/{:?} {}",
            state.turn.phase,
            state.turn.step,
            short(engine.pending())
        ),
        seats,
        tally,
        trail: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::RegistryLookup;
    use baylee_core::preset::AIProfile;

    /// `preset` at the rules revision this run plays: 0, as training does, or
    /// what `BAYLEE_TEST_RULES_REVISION` says.
    fn of_this_run(mut preset: GamePreset) -> GamePreset {
        preset.house_rules.rules_revision = crate::test_revision::rules_revision();
        preset
    }

    fn forest_preset() -> GamePreset {
        let forest = baylee_cards::decks::by_name("Forest").unwrap();
        of_this_run(baylee_cards::decks::probe_preset(42, forest).unwrap())
    }

    fn two_agents() -> Vec<HeuristicAgent> {
        vec![
            HeuristicAgent::new(AIProfile::default()),
            HeuristicAgent::new(AIProfile::default()),
        ]
    }

    #[test]
    #[should_panic(expected = "one agent per seat")]
    fn an_agent_missing_for_a_seat_is_refused_up_front() {
        let agents = vec![HeuristicAgent::new(AIProfile::default())];
        let _ = play_report(RegistryLookup, &forest_preset(), &agents, 10);
    }

    #[test]
    fn a_zero_action_cap_reports_the_opening_position_untouched() {
        let r = play_report(RegistryLookup, &forest_preset(), &two_agents(), 0);
        assert!(matches!(r.halt, Halt::CapReached));
        assert!(!r.finished());
        assert_eq!(r.actions, 0);
        assert!(r.trail.is_empty());
        assert_eq!(r.seats.len(), 2);
        assert_eq!(r.tally.len(), 2);
        assert!(r.tally.iter().all(|t| t.lands + t.spells + t.taps == 0));
        assert!(r.seats.iter().all(|s| s.life > 0 && s.library > 0));
    }

    #[test]
    fn a_short_cap_keeps_a_bounded_trail_and_reports_the_cap() {
        let r = play_report(RegistryLookup, &forest_preset(), &two_agents(), 5);
        // Either the cap ran out or the game was stopped sooner; never more.
        assert!(r.actions <= 5);
        assert!(r.trail.len() <= TRAIL);
        if matches!(r.halt, Halt::CapReached) {
            assert_eq!(r.actions, 5);
            assert!(!r.trail.is_empty());
        }
        assert!(
            r.trail.iter().all(|l| l.contains(" → ")),
            "every trail line is a question and its answer: {:?}",
            r.trail
        );
    }

    #[test]
    fn the_trail_never_outgrows_its_ring_however_long_the_game() {
        let r = play_report(RegistryLookup, &forest_preset(), &two_agents(), 400);
        assert!(r.trail.len() <= TRAIL, "{}", r.trail.len());
    }

    #[test]
    fn the_same_preset_and_agents_play_the_same_game() {
        let a = play_report(RegistryLookup, &forest_preset(), &two_agents(), 300);
        let b = play_report(RegistryLookup, &forest_preset(), &two_agents(), 300);
        assert_eq!(a.actions, b.actions);
        assert_eq!(a.turn, b.turn);
        assert_eq!(a.at, b.at);
        assert_eq!(a.trail, b.trail);
        assert_eq!(a.seats.len(), b.seats.len());
        for (x, y) in a.seats.iter().zip(&b.seats) {
            assert_eq!(
                (x.life, x.hand, x.library, x.permanents, x.creatures),
                (y.life, y.hand, y.library, y.permanents, y.creatures)
            );
        }
    }

    #[test]
    fn play_game_agrees_with_play_report_on_whether_it_finished() {
        let result = play_game(RegistryLookup, &forest_preset(), &two_agents(), 0);
        assert!(result.is_none(), "no actions, no result");
    }

    fn acceptance_text() -> String {
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/acceptance-decks.txt"
        ))
        .expect("acceptance deck file")
    }

    #[test]
    fn every_profile_is_blind_to_an_opponents_hidden_cards() {
        let island = baylee_cards::decks::by_name("Island").unwrap();
        let mut preset = forest_preset();
        let entry = preset.seats[1].deck[0];
        preset.seats[1].starting_hand = Some(vec![entry; 7]);
        let a = Engine::new(&preset, RegistryLookup).unwrap();
        let island_preset = baylee_cards::decks::probe_preset(42, island).unwrap();
        let island_entry = island_preset.seats[1].starting_hand.as_ref().unwrap()[0];
        let island_print = island_preset.prints[usize::from(island_entry.print.get())].clone();
        let print = baylee_core::ids::PrintRef::new(u16::try_from(preset.prints.len()).unwrap());
        preset.prints.push(island_print);
        let opponent = &mut preset.seats[1];
        for card in opponent
            .deck
            .iter_mut()
            .chain(opponent.starting_hand.iter_mut().flatten())
        {
            card.card = island;
            card.print = print;
            card.rule_print = None;
        }
        baylee_cards::print_rules::hydrate_reference(&mut preset).unwrap();
        let b = Engine::new(&preset, RegistryLookup).unwrap();
        let me = PlayerId::new(0);
        let view = |engine: &Engine<RegistryLookup>| {
            crate::view::player_view(
                engine.state(),
                me,
                7,
                Some(engine.pending()),
                &crate::view::SeatContext {
                    awaiting: pending_player(engine.pending()),
                    owed: crate::view::owed_payment(engine),
                    library_reveal_blocked: engine.library_reveal_blocked(),
                    inspected_cards: engine.inspected_cards(),
                    ballots: engine.ballots(),
                    held_choices: &engine.held_choices(),
                    ..Default::default()
                },
                &[],
            )
        };
        let va = view(&a);
        let vb = view(&b);
        assert_eq!(
            va, vb,
            "changing a hidden library and hand cannot change the view"
        );
        for (_, profile) in AIProfile::NAMED {
            let agent = HeuristicAgent::new(profile);
            assert_eq!(agent.act(&va, a.pending()), agent.act(&vb, b.pending()));
        }
    }

    /// The sweep is only worth its runtime if the card really is where
    /// `probe_preset` claims to put it. A `starting_hand` the engine quietly
    /// ignored would leave the sweep passing for hundreds of cards it never
    /// touched — the exact failure mode the probe exists to avoid — so this
    /// asserts the arrangement rather than trusting it.
    #[test]
    fn a_probe_game_starts_with_its_card_in_hand_and_in_play() {
        use baylee_engine::zone::Zone;

        let forest = baylee_cards::decks::by_name("Forest").expect("Forest is registered");
        let bolt_like = baylee_cards::all()
            .find(|d| {
                d.is_implemented()
                    && d.faces.first().is_some_and(|f| {
                        f.types.contains(baylee_core::types::TypeSet::INSTANT)
                            || f.types.contains(baylee_core::types::TypeSet::SORCERY)
                    })
            })
            .map(|d| d.index);

        // A permanent: in hand *and* on the battlefield.
        let preset =
            of_this_run(baylee_cards::decks::probe_preset(9, forest).expect("probe builds"));
        let engine = Engine::new(&preset, RegistryLookup).expect("preset builds");
        let count_in = |zone: Zone, card| {
            engine
                .state()
                .arena
                .iter()
                .filter(|(_, o)| o.zone == zone && o.card.is_some_and(|c| c.index == card))
                .count()
        };
        assert!(
            count_in(Zone::Battlefield, forest) >= 1,
            "a permanent probe must start on the battlefield"
        );
        assert!(
            count_in(Zone::Hand, forest) >= 1,
            "a probe must start with its card in hand"
        );

        // A spell: in hand only — putting an instant on the battlefield
        // would be an illegal board, not a stronger test.
        if let Some(spell) = bolt_like {
            let preset =
                of_this_run(baylee_cards::decks::probe_preset(9, spell).expect("probe builds"));
            let engine = Engine::new(&preset, RegistryLookup).expect("preset builds");
            let on_field = engine
                .state()
                .arena
                .iter()
                .filter(|(_, o)| {
                    o.zone == Zone::Battlefield && o.card.is_some_and(|c| c.index == spell)
                })
                .count();
            let in_hand = engine
                .state()
                .arena
                .iter()
                .filter(|(_, o)| o.zone == Zone::Hand && o.card.is_some_and(|c| c.index == spell))
                .count();
            assert_eq!(on_field, 0, "an instant or sorcery cannot start in play");
            assert!(
                in_hand >= 1,
                "a spell probe must start with its card in hand"
            );
        }
    }

    /// Every card the deckbuilder offers as playable is put into a real
    /// game at least once.
    ///
    /// The acceptance soak above plays two hand-curated decks, which was the
    /// whole pool's worth of coverage while the pool *was* those two decks.
    /// It stopped being that the moment `codegen` learned to write finished
    /// cards: several hundred cards became `Implemented` — and therefore
    /// offered by `GET /pool` as playable — without anything ever having
    /// played them.
    ///
    /// So: one mirror match per implemented card, through
    /// [`probe_preset`](baylee_cards::decks::probe_preset) — which puts the
    /// card in the opening hand and, if it is a permanent, on the
    /// battlefield, so the game cannot fail to reach it. A plain four-of in
    /// sixty cards would often never be drawn inside a short game, and a
    /// sweep that never draws its subject passes for the wrong reason.
    ///
    /// The bar is deliberately low — no panic, no engine-invariant
    /// violation — because that is the class of bug a generated card can
    /// introduce and a per-card assertion never could. And no house answer
    /// the engine refused or would have: an answer the agent had to refit
    /// to its question (`Tally::fallbacks`) is the house AI's defect this
    /// sweep is the widest net for, which is how "up to four" over eleven
    /// Illusions would have been found here (measured on 2026-09-30: none
    /// refitted or refused over 2336 cards). Cards are collected
    /// rather than asserted one at a time, so a run names *every* offender
    /// instead of stopping at the first.
    ///
    /// `shard` is `(k, n)`: the sweep plays every `n`th card starting at the
    /// `k`th, so `(0, 1)` is the whole pool.
    fn play_every_implemented_card(cap: usize, (k, n): (usize, usize)) -> Vec<String> {
        let cards: Vec<&'static baylee_cards_dsl::CardDef> = baylee_cards::all()
            .filter(|d| d.is_fully_read())
            .skip(k)
            .step_by(n)
            .collect();
        // The games share nothing — the registry is a static, the engine
        // keeps no process-global mutable state (the one `OnceLock` in it
        // holds an empty default), and every seed is the probe preset's own,
        // taken per card rather than per run — so the threads take the next
        // card as they come free, and what a card plays does not depend on
        // which thread played it. Fixed chunks per thread left the threads
        // that drew the cheap stretches idle while one played a costly one.
        // The offenders are sorted back into card order however the threads
        // finish.
        //
        // It is worth the threads because this is the longest test in the
        // rules gate by a factor of ten (38.5 s against 3.8 s, measured
        // 2026-09-09), and it is the only per-card guard over generated
        // cards — the pool's weakest surface. Making it cheap is what keeps
        // it running on every commit instead of joining its own `#[ignore]`d
        // twin below.
        let threads = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut found: Vec<(usize, String)> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..threads.min(cards.len()).max(1))
                .map(|_| {
                    scope.spawn(|| {
                        let mut found = Vec::new();
                        loop {
                            let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(def) = cards.get(at) else {
                                break found;
                            };
                            if let Some(offence) = probe_card(def, cap) {
                                found.push((at, offence));
                            }
                        }
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|handle| handle.join().expect("a probe thread does not panic"))
                .collect()
        });
        found.sort_unstable_by_key(|(at, _)| *at);
        found.into_iter().map(|(_, offence)| offence).collect()
    }

    /// The rules revisions the sweep plays every card at: the newest, as a new
    /// table does, and 0, as every old record does. At 0 alone it was green while
    /// the house named one card for "discard two cards", which only revision 1 and
    /// later ask. `BAYLEE_TEST_RULES_REVISION` names one to play alone.
    fn revisions() -> Vec<u16> {
        crate::test_revision::said_rules_revision().map_or_else(
            || vec![baylee_core::preset::RULES_REVISION, 0],
            |one| vec![one],
        )
    }

    /// Plays one game with `def` at each of [`revisions`] and says how it broke
    /// the first it broke, if it did.
    fn probe_card(def: &baylee_cards_dsl::CardDef, cap: usize) -> Option<String> {
        let mut revisions = revisions().into_iter();
        revisions.find_map(|revision| probe_card_at(def, cap, revision))
    }

    /// Plays one game with `def` and says how it broke the game, if it did.
    ///
    /// The `catch_unwind` is what makes a thread safe to join: a card that
    /// panics is the finding, so the panic must not travel out of the
    /// thread and take the other cards' results with it.
    fn probe_card_at(def: &baylee_cards_dsl::CardDef, cap: usize, revision: u16) -> Option<String> {
        // No basics registered: nothing to pad with.
        let mut preset = baylee_cards::decks::probe_preset(9, def.index)?;
        preset.house_rules.rules_revision = revision;
        let agents = [
            HeuristicAgent::new(AIProfile::default()),
            HeuristicAgent::new(AIProfile::default()),
        ];
        let played = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            play_report(RegistryLookup, &preset, &agents, cap)
        }));
        let Ok(report) = played else {
            return Some(format!("{} at rules revision {revision}", def.name()));
        };
        let refitted: usize = report.tally.iter().map(|t| t.fallbacks).sum();
        let refused: usize = report
            .tally
            .iter()
            .map(|t| t.refused_cost + t.refused_other)
            .sum();
        (refitted + refused > 0).then(|| {
            format!(
                "{} at rules revision {revision}: {refitted} house answers broke \
                 their questions and {refused} were refused, last {:?}",
                def.name(),
                report.trail.last()
            )
        })
    }

    /// The sweep as eight tests, each playing every eighth card. As one test
    /// it ran 1119 s on CI's four-core runner and held the first of the two
    /// test partitions at 39 min against 19 for the second (run 40884505445,
    /// 29.10.2026). As shards, nextest's count partitions split them between
    /// the two jobs and run them side by side, and taking every eighth card
    /// spreads a costly stretch of one set over all eight.
    macro_rules! survives_a_game {
        ($($name:ident: $k:literal),* $(,)?) => {$(
            #[test]
            fn $name() {
                // A low cap: this runs once per card, and what it is looking
                // for shows up in the first turns (an ability the engine
                // cannot resolve, a filter that panics, a cost it cannot
                // pay). Whether the game *finishes* is the acceptance soak's
                // question, not this one.
                let offenders = play_every_implemented_card(300, ($k, 8));
                assert!(
                    offenders.is_empty(),
                    "these cards are offered as playable and break a game, or the \
                     house's answers in it: {offenders:?}"
                );
            }
        )*};
    }
    survives_a_game!(
        every_implemented_card_survives_a_game_1: 0,
        every_implemented_card_survives_a_game_2: 1,
        every_implemented_card_survives_a_game_3: 2,
        every_implemented_card_survives_a_game_4: 3,
        every_implemented_card_survives_a_game_5: 4,
        every_implemented_card_survives_a_game_6: 5,
        every_implemented_card_survives_a_game_7: 6,
        every_implemented_card_survives_a_game_8: 7,
    );

    /// The same sweep with a real action budget, so a card that only breaks
    /// once the board fills up is still caught. Slow by construction —
    /// `cargo test -p baylee-gamehost -- --ignored`.
    #[test]
    #[ignore = "one full game per card; minutes, not seconds"]
    fn every_implemented_card_survives_a_whole_game() {
        let offenders = play_every_implemented_card(20_000, (0, 1));
        assert!(
            offenders.is_empty(),
            "these cards are offered as playable and break a game, or the house's \
             answers in it: {offenders:?}"
        );
    }

    /// A room is 2–4 chairs (`docs/protocol/rooms.md` §Rooms), and until
    /// the harness took a slice of agents nothing ever self-played one.
    /// Rules that only bite with more than one opponent — "each
    /// opponent", the range an effect reaches — had no test that could
    /// see them.
    #[test]
    fn a_table_of_more_than_two_plays_itself() {
        let text = acceptance_text();
        let allytifact =
            baylee_cards::decks::load_acceptance(&text, "Allytifact").expect("Allytifact loads");
        let victory =
            baylee_cards::decks::load_acceptance(&text, "Victory").expect("Victory loads");
        for seats in [3usize, 4] {
            let decks: Vec<&baylee_cards::decks::LoadedDeck> = (0..seats)
                .map(|i| if i % 2 == 0 { &allytifact } else { &victory })
                .collect();
            let preset = of_this_run(baylee_cards::decks::preset_for_all(11, &decks));
            assert_eq!(preset.seats.len(), seats);
            let agents: Vec<HeuristicAgent> = (0..seats)
                .map(|_| HeuristicAgent::new(AIProfile::default()))
                .collect();
            // No panic, and no house answer refitted to its question or
            // refused; a four-way game need not finish inside the cap.
            let r = play_report(RegistryLookup, &preset, &agents, 20_000);
            assert_eq!(
                r.tally
                    .iter()
                    .map(|t| (t.fallbacks, t.refused_cost + t.refused_other))
                    .fold((0, 0), |(a, b), (c, d)| (a + c, b + d)),
                (0, 0),
                "{seats} seats: answers refitted and answers refused, last {:?}",
                r.trail
            );
        }
    }

    /// M3 soak: heuristic self-play over the acceptance decks must never
    /// panic and should terminate within the action cap.
    ///
    /// It moved here with `play_game` when the agents stopped taking an
    /// `&Engine`. That is the interesting part of this test now: every one
    /// of these games is played through the same filtered view a networked
    /// client gets, so a card that only works when you can see the whole
    /// state stops working here first.
    #[test]
    fn self_play_acceptance_decks_terminates_without_panics() {
        let text = acceptance_text();
        let allytifact =
            baylee_cards::decks::load_acceptance(&text, "Allytifact").expect("Allytifact loads");
        let victory =
            baylee_cards::decks::load_acceptance(&text, "Victory").expect("Victory loads");
        let agents = [
            HeuristicAgent::new(AIProfile::default()),
            HeuristicAgent::new(AIProfile::default()),
        ];
        let mut finished = 0;
        let mut attacks = 0;
        let mut fallbacks = 0;
        let mut refused = 0;
        let mut lines = Vec::new();
        for seed in [1u64, 7, 42, 1337] {
            let (a, b) = if seed % 2 == 0 {
                (&allytifact, &victory)
            } else {
                (&victory, &allytifact)
            };
            let preset = of_this_run(baylee_cards::decks::preset_for(seed, a, b));
            let r = play_report(RegistryLookup, &preset, &agents, 20_000);
            if r.finished() {
                finished += 1;
            }
            attacks += r.tally.iter().map(|t| t.attacks).sum::<usize>();
            fallbacks += r.tally.iter().map(|t| t.fallbacks).sum::<usize>();
            refused += r
                .tally
                .iter()
                .map(|t| t.refused_cost + t.refused_other)
                .sum::<usize>();
            let seats: Vec<String> = r
                .seats
                .iter()
                .zip(&r.tally)
                .map(|(s, t)| {
                    format!(
                        "{}life h{} l{} b{}/{}c · {}land {}spell {}abil {}atk/{} {}blk/{} · {}tap {}refused-cost {}refused-other {}fallback",
                        s.life,
                        s.hand,
                        s.library,
                        s.permanents,
                        s.creatures,
                        t.lands,
                        t.spells,
                        t.abilities,
                        t.attacks,
                        t.attacks_declined,
                        t.blocks,
                        t.blocks_declined,
                        t.taps,
                        t.refused_cost,
                        t.refused_other,
                        t.fallbacks,
                    )
                })
                .collect();
            lines.push(format!(
                "seed {seed}: {:?} after {} actions on turn {} at {}\n    {}",
                r.halt,
                r.actions,
                r.turn,
                r.at,
                seats.join("\n    ")
            ));
            for step in &r.trail {
                lines.push(format!("      {step}"));
            }
        }
        // The report rather than the count, because "2/4" says nothing about
        // whether the other two looped or were still playing when the cap ran
        // out, and those want opposite fixes.
        let report = lines.join("\n");
        assert!(
            // All four, and it was three. The two that did not finish were
            // not games that failed to end — they were games the harness's
            // own repeat detector stopped on a priority round a declined
            // miracle had reopened, three actions before the step advanced.
            // With that fixed both are won, on turn 7 and on turn 56. A
            // floor under the measured value is what let those two sit
            // unexamined, so this one is the measurement.
            finished >= 4,
            "self-play games should finish (got {finished}/4)\n{report}"
        );
        // The bar used to be two of four and every one of them was reached
        // by decking the opponent out over 180 turns: nobody tapped a land,
        // nobody cast a creature, and both seats declared an empty attack
        // ninety times each. A count of finished games could not see that,
        // so this asks the question that could.
        assert!(
            attacks > 0,
            "nobody attacked in any of the four games\n{report}"
        );
        // Every answer the agents built is one its question takes: an
        // answer refitted to its question (`HeuristicAgent::fallbacks`) is a
        // defect in a picker, and the engine never sees it to refuse it.
        // And the engine refused none of the answers it did see.
        assert_eq!(
            (fallbacks, refused),
            (0, 0),
            "answers refitted to their questions, and answers refused\n{report}"
        );
        println!("{report}");
    }

    /// A cracked fetchland has to *find*.
    ///
    /// `Tally::abilities` counts the activation and a zero `refused_cost`
    /// says the engine accepted it — neither of them says a land arrived.
    /// The step in between is the agent's own answer to the search
    /// (`Pending::ChooseCards`), and an answer of "nothing" would sacrifice
    /// the land for no land at all. On a report that reads exactly like
    /// mana screw, which is the one symptom the soak is least able to tell
    /// apart from bad luck.
    ///
    /// So: an empty opening hand and a library of one basic. No land drop
    /// is possible, and every land that reaches this seat's battlefield
    /// came out of the library.
    #[test]
    fn cracking_a_fetchland_puts_a_land_onto_the_battlefield() {
        use baylee_engine::zone::ZoneLocation;

        let mesa = baylee_cards::decks::by_name("Arid Mesa").expect("Arid Mesa is registered");
        let mountain = baylee_cards::decks::by_name("Mountain").expect("Mountain is registered");
        // The probe preset already puts the Mesa on the battlefield and
        // builds a print table for everything it uses; the deck it pads
        // with is what gets replaced, not the scaffolding.
        let mut preset =
            of_this_run(baylee_cards::decks::probe_preset(9, mesa).expect("the probe deck builds"));
        let basic = *preset.seats[0]
            .deck
            .iter()
            .find(|e| e.card == mountain)
            .expect("a colourless card's probe deck pads with every basic");
        for seat in &mut preset.seats {
            seat.deck = vec![basic; 40];
            seat.starting_hand = Some(vec![]);
        }
        let mut engine = Engine::new(&preset, RegistryLookup).expect("preset builds");
        let agent = HeuristicAgent::new(AIProfile::default());
        let me = PlayerId::new(0);
        let mine = |engine: &Engine<RegistryLookup>, card| {
            let state = engine.state();
            state
                .zones
                .list(ZoneLocation::Battlefield)
                .iter()
                .filter_map(|id| state.object(*id))
                .filter(|o| o.controller == me && o.card.is_some_and(|c| c.index == card))
                .count()
        };
        assert_eq!(mine(&engine, mesa), 1, "the Mesa starts on the battlefield");
        // What the battlefield held when the Mesa was cracked. The
        // sacrifice is a *cost*, so by the time the activation is applied
        // the land is already gone and only the find is still outstanding —
        // and nothing can be played while the ability is on the stack. So a
        // count that moves from here moved because the search found.
        let mut cracked: Option<usize> = None;
        for i in 0..200u64 {
            let pending = engine.pending().clone();
            if matches!(pending, Pending::GameOver(_)) {
                break;
            }
            let player = pending_player(&pending).expect("a decision point has a seat");
            let view = crate::view::player_view(
                engine.state(),
                player,
                i,
                Some(&pending),
                &crate::view::SeatContext {
                    awaiting: crate::view::awaiting_for(&engine, player),
                    controls: &crate::view::player_controls(&engine),
                    decision_player: pending.asked(),
                    controlled_players: engine.controlled_players(player),
                    deciding: crate::view::deciding(&engine),
                    held: engine.automation(player).hold.suppresses(),
                    owed: crate::view::owed_payment(&engine),
                    library_reveal_blocked: engine.library_reveal_blocked(),
                    inspected_cards: engine.inspected_cards(),
                    decision_remaining_ms: None,
                    policy_acts: &[],
                    ballots: engine.ballots(),
                    held_choices: &engine.held_choices(),
                },
                &[],
            );
            let action = agent.act(&view, &pending);
            let activating = player == me
                && cracked.is_none()
                && matches!(action, PlayerAction::ActivateAbility { .. });
            let before = mine(&engine, mountain);
            if engine.apply(player, action).is_err() && matches!(pending, Pending::Priority { .. })
            {
                engine
                    .apply(player, PlayerAction::PassPriority)
                    .expect("passing is always legal");
            }
            if activating {
                cracked = Some(before);
            }
            if cracked.is_some_and(|before| mine(&engine, mountain) > before) {
                break;
            }
        }
        let before = cracked.expect("the agent never cracked the fetchland");
        assert_eq!(
            mine(&engine, mountain),
            before + 1,
            "the fetchland was cracked and the search found nothing"
        );
        assert_eq!(mine(&engine, mesa), 0, "a cracked fetchland is sacrificed");
    }
}
