//! The Mana-AI at house chairs (`MANA-CLIENT-TESTPLAN.md` G7, G10, G11,
//! G12): with the switch on "Heuristik" the game is the game without it;
//! with "Mana-AI" it chooses the permanents, never the spell; a fork pays
//! with the planner; the house asks once a tap.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use baylee_ai::HeuristicAgent;
use baylee_ai::mana::{ManaSeat, Payment};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::preset::{AIProfile, SeatController};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use common::{COMMANDER, ME, Scene};

/// The four house decks of G7.
const DECKS: [&str; 4] = [
    include_str!("../../../data/decks/victory.txt"),
    include_str!("../../../data/decks/breya.txt"),
    include_str!("../../../data/decks/kenrith.txt"),
    include_str!("../../../data/decks/kess.txt"),
];

/// G7's table seed.
const SEED: u64 = 0x6707_5EED_0000_0004;

/// The turn G7 stops at when no one has won.
const TURNS: u32 = 60;

/// What a game was: each seat's actions, and the table's hash after each.
#[derive(Debug, PartialEq, Eq)]
struct Game {
    actions: Vec<Vec<PlayerAction>>,
    hashes: Vec<u64>,
}

/// Four house chairs, every one played by the test with `agents`, until the
/// game ends or turn [`TURNS`] begins.
fn play(agents: &[HeuristicAgent; 4]) -> Game {
    let decks: Vec<_> = DECKS
        .iter()
        .map(|text| baylee_cards::decks::house_deck(text).expect("a house deck"))
        .collect();
    let decks: Vec<_> = decks.iter().collect();
    let mut preset = baylee_cards::decks::preset_for_all(SEED, &decks);
    for spec in &mut preset.seats {
        spec.controller = SeatController::Ai(AIProfile::STEADY);
    }
    let mut session = Session::new(&preset).expect("a table");
    let seats: Vec<PlayerId> = (0..4).map(PlayerId::new).collect();
    for &seat in &seats {
        assert!(session.take_over(seat));
    }
    let mut game = Game {
        actions: vec![Vec::new(); 4],
        hashes: Vec::new(),
    };
    for _ in 0..200_000 {
        if matches!(session.pending(), Pending::GameOver(_)) {
            return game;
        }
        let Some((seat, pending, view)) = seats.iter().find_map(|&seat| {
            session
                .view_for_with_context(seat)
                .map(|(pending, view)| (seat, pending, view))
        }) else {
            panic!("seed {SEED:#x}: no one is asked: {:?}", session.pending());
        };
        if view.turn >= TURNS {
            return game;
        }
        let at = usize::from(seat.get());
        let action = agents[at].act(&view, &pending);
        game.actions[at].push(action.clone());
        if session.act(seat, action).is_err() {
            // The engine's refusal is the same in every run; the house's
            // own answer moves the table on.
            let house = session.house_action(seat).expect("the house answers");
            game.actions[at].push(house.clone());
            session.act(seat, house).expect("the house's answer stands");
        }
        game.hashes.push(session.snapshot_hash());
    }
    panic!("seed {SEED:#x}: the game did not end within the step budget");
}

/// Four agents, each seated with `mana` where it gives one.
fn agents(mana: impl Fn() -> Option<ManaSeat>) -> [HeuristicAgent; 4] {
    std::array::from_fn(|_| {
        let agent = HeuristicAgent::new(AIProfile::STEADY);
        match mana() {
            Some(seat) => agent.with_mana(seat),
            None => agent,
        }
    })
}

/// G7: with the switch on "Heuristik", on the built-in model and on the
/// contrary one, every seat plays the same actions and the table hashes the
/// same after each.
#[test]
fn heuristic_mode_changes_no_game() {
    let without = play(&agents(|| None));
    assert!(
        without.hashes.len() > 100,
        "seed {SEED:#x}: a game of {} actions",
        without.hashes.len()
    );
    let seats = std::cell::RefCell::new(Vec::new());
    let built_in = play(&agents(|| {
        let seat = ManaSeat::new(Payment::Heuristic, Some(0));
        seats.borrow_mut().push(seat.clone());
        Some(seat)
    }));
    assert_eq!(built_in, without, "seed {SEED:#x}: the built-in model");
    let contrary = play(&agents(|| {
        let seat = ManaSeat::on(common::contrary(), Payment::Heuristic, Some(0));
        seats.borrow_mut().push(seat.clone());
        Some(seat)
    }));
    assert_eq!(contrary, without, "seed {SEED:#x}: the contrary model");
    let asked: u32 = seats
        .borrow()
        .iter()
        .map(|seat| seat.engine(|engine| engine.ledger().counts().decisions))
        .sum();
    assert!(asked > 0, "seed {SEED:#x}: the Mana-AI was never asked");
}

/// The permanent an action taps for mana.
fn tapped(action: &PlayerAction) -> Option<ObjectId> {
    match action {
        PlayerAction::ActivateManaAbility { source }
        | PlayerAction::ActivateAbility { source, .. } => Some(*source),
        _ => None,
    }
}

/// `agent` plays `ME` on `scene` until it casts a spell: the actions up to
/// and with the cast.
fn to_the_cast(scene: &mut Scene, agent: &HeuristicAgent) -> Vec<PlayerAction> {
    let mut actions = Vec::new();
    for _ in 0..32 {
        let (pending, view) = scene
            .session
            .view_for_with_context(ME)
            .expect("ME is asked");
        let action = agent.act(&view, &pending);
        actions.push(action.clone());
        if matches!(action, PlayerAction::CastSpell { .. }) {
            return actions;
        }
        assert!(
            tapped(&action).is_some(),
            "{}: {action:?} is neither a tap nor a cast",
            scene.name
        );
        scene.session.act(ME, action).expect("the answer stands");
    }
    panic!("{}: no spell cast", scene.name);
}

/// G10: with "Mana-AI" and the contrary model the house taps a permanent
/// of the pick, and casts the spell it casts without the Mana-AI.
#[test]
fn net_mode_taps_the_pick_and_casts_the_same_spell() {
    let mut scene = common::s0();
    let seat = ManaSeat::on(common::contrary(), Payment::Net, Some(COMMANDER));
    let agent = HeuristicAgent::new(AIProfile::STEADY).with_mana(seat.clone());
    let actions = to_the_cast(&mut scene, &agent);
    let picked = seat.engine(|engine| {
        let read = engine.assessment();
        assert!(
            read.disagrees(),
            "S0: the contrary model must disagree with the planner"
        );
        common::permanents(&common::walk(&scene), &read.candidates[read.pick])
    });
    let first = tapped(&actions[0]).expect("the first action taps");
    assert!(
        picked.contains(&first),
        "{first:?} is not in the pick {picked:?}"
    );
    let mut plain = common::s0();
    let without = to_the_cast(&mut plain, &HeuristicAgent::new(AIProfile::STEADY));
    assert_eq!(actions.last(), without.last(), "the same spell is cast");
    assert_ne!(
        tapped(&without[0]),
        Some(first),
        "without the Mana-AI the house taps another Forest"
    );
}

/// G12: a spell paid with three taps asks the Mana-AI at least once and at
/// most once a tap (the house plans again after each).
#[test]
fn the_house_asks_once_a_tap_at_most() {
    let mut scene = Scene::new(
        "three taps",
        &["Eternal Witness"],
        &["Forest", "Forest", "Island", "Forest"],
    );
    let seat = ManaSeat::new(Payment::Net, Some(COMMANDER));
    let agent = HeuristicAgent::new(AIProfile::STEADY).with_mana(seat.clone());
    let actions = to_the_cast(&mut scene, &agent);
    let taps = actions
        .iter()
        .filter(|action| tapped(action).is_some())
        .count();
    assert_eq!(taps, 3, "{actions:?}");
    let decisions = seat.engine(|engine| engine.ledger().counts().decisions);
    assert!(
        (1..=3).contains(&decisions),
        "{decisions} decisions for {taps} taps"
    );
}

/// G11: an agent forked for a search pays with the planner alone.
#[test]
fn forks_search_with_the_planner() {
    let seat = ManaSeat::new(Payment::Net, Some(COMMANDER));
    let agent = HeuristicAgent::new(AIProfile::STEADY).with_mana(seat);
    assert!(agent.mana().is_some());
    assert!(agent.simulated(1).mana().is_none());
    assert!(agent.clone().without_mana().mana().is_none());
}
