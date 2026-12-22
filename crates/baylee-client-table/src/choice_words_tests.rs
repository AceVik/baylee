//! A choice made while something resolves or enters, asked by a real engine
//! and read as the chooser's rows: the words come from the view the host
//! sends, not from a fixture that already agrees with them.

use super::*;
use crate::activation_payment_tests::sync;
use baylee_client_core::i18n::Lang;
use baylee_core::preset::{DeckEntry, SeatGraveyard};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::Engine;
use baylee_engine::turn::Step;
use baylee_gamehost::RegistryLookup;

const ME: PlayerId = PlayerId::new(0);

fn entry(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("`{name}`")),
        print: baylee_core::ids::PrintRef::new(0),
    }
}

/// A main phase of seat 0's own turn.
fn main_phase(board: &[&str], hand: &[&str], graveyard: &[&str]) -> Engine<RegistryLookup> {
    let entries = |names: &[&str]| names.iter().map(|name| entry(name)).collect::<Vec<_>>();
    let mut preset =
        baylee_cards::decks::probe_preset(41, entry("Forest").card).expect("a probe table");
    for seat in &mut preset.seats {
        seat.starting_hand = Some(Vec::new());
        seat.starting_battlefield.clear();
    }
    preset.seats[0].starting_battlefield = entries(board);
    preset.seats[0].starting_hand = Some(entries(hand));
    if !graveyard.is_empty() {
        preset
            .house_rules
            .scenario
            .get_or_insert_with(Default::default)
            .starting_graveyards
            .push(SeatGraveyard {
                seat: 0,
                cards: entries(graveyard),
            });
    }
    let mut engine = Engine::new(&preset, RegistryLookup).expect("a table");
    for _ in 0..200 {
        let pending = engine.pending().clone();
        let player = pending.asked().expect("someone is asked");
        if matches!(pending, Pending::Priority { .. })
            && player == ME
            && engine.state().turn.active == ME
            && engine.state().turn.step == Step::Main
        {
            return engine;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            other => panic!("unexpected fixture question: {other:?}"),
        };
        engine.apply(player, action).expect("an offered answer");
    }
    panic!("no main phase");
}

/// Answers everything on the way to the next question asked as modes.
fn until_the_choice(engine: &mut Engine<RegistryLookup>) {
    for _ in 0..40 {
        let pending = engine.pending().clone();
        let player = pending.asked().expect("someone is asked");
        let action = match pending {
            Pending::ChooseCastMode { .. } => return,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::YesNo { .. } => PlayerAction::YesNo(true),
            Pending::ChooseTargets { options, .. } => PlayerAction::ChooseTargets {
                objects: vec![options[0]],
                players: Vec::new(),
            },
            other => panic!("unexpected question on the way: {other:?}"),
        };
        engine.apply(player, action).expect("an offered answer");
    }
    panic!("the choice was never asked");
}

/// The rows the chooser draws for what `engine` asks now.
fn rows(engine: &Engine<RegistryLookup>, lang: Lang) -> Vec<String> {
    let mut duel = Duel::default();
    sync(&mut duel, engine);
    let question = duel.interaction.as_ref().expect("a question");
    crate::choices::options(
        &question.prompt(),
        lang,
        None,
        "",
        crate::choices::FaceNames {
            view: duel.view.as_ref(),
            texts: None,
        },
    )
    .expect("a chooser")
    .into_iter()
    .map(|row| row.label)
    .collect()
}

/// Emeria Shepherd's landfall for a Plains ("you may return that card to the
/// battlefield instead") read "Mode 1" and "Mode 2".
#[test]
fn emeria_shepherds_two_ways_back_are_rows_in_words() {
    let mut engine = main_phase(&["Emeria Shepherd"], &["Plains"], &["Grizzly Bears"]);
    let Pending::Priority { legal, .. } = engine.pending() else {
        unreachable!("the main phase is priority");
    };
    let plains = legal.lands[0];
    engine
        .apply(ME, PlayerAction::PlayLand { card: plains })
        .expect("a land drop");
    until_the_choice(&mut engine);
    assert_eq!(
        rows(&engine, Lang::En),
        [
            "Return it to the battlefield",
            "Return it to its owner's hand"
        ]
    );
    assert_eq!(
        rows(&engine, Lang::De),
        [
            "Ins Spiel zurückbringen",
            "Auf die Hand des Besitzers zurückbringen"
        ]
    );
}

/// Primal Clay is a spell when it asks which creature it enters as, and it
/// is asked before it is a permanent (CR 614.12a).
#[test]
fn primal_clay_asks_its_shape_in_words() {
    let mountains = ["Mountain"; 4];
    let mut engine = main_phase(&mountains, &["Primal Clay"], &[]);
    for _ in 0..4 {
        let Pending::Priority { legal, .. } = engine.pending() else {
            unreachable!("taps keep priority");
        };
        let source = legal.mana_abilities[0];
        engine
            .apply(ME, PlayerAction::ActivateManaAbility { source })
            .expect("a Mountain");
    }
    let Pending::Priority { legal, .. } = engine.pending() else {
        unreachable!("taps keep priority");
    };
    let clay = legal.castable[0];
    engine
        .apply(ME, PlayerAction::CastSpell { card: clay })
        .expect("Primal Clay is paid for");
    until_the_choice(&mut engine);
    assert_eq!(
        rows(&engine, Lang::En),
        [
            "3/3 artifact creature",
            "2/2 artifact creature with flying",
            "1/6 Wall artifact creature with defender"
        ],
        "the card's own words, which are on record"
    );
    assert_eq!(
        rows(&engine, Lang::De),
        ["3/3", "2/2, Flugfähigkeit", "1/6, Mauer, Verteidiger"],
        "and the effect's words where the card's are English"
    );
}
