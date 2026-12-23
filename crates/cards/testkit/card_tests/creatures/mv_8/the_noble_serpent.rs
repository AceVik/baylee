//! The Noble Serpent: four cards milled in your first upkeep from the command
//! zone, and a sea monster creature card back at your end step.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use baylee_engine::zone::ZonePosition;
use kit::{P0, P1};

fn serpent() -> CardIndex {
    card_index("71112e61-a9af-47a9-9798-5bace5b2886c")
}

fn graveyard(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    e.state().zones.list(ZoneLocation::Graveyard(seat)).len()
}

/// From the hand to the graveyard, as if it had died earlier.
#[track_caller]
fn bury(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    let id = in_hand(e, seat, card).expect("the card is in hand");
    e.dev_state_mut(seat)
        .expect("the harness may set up")
        .move_object(
            id,
            ZoneLocation::Graveyard(seat),
            ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .expect("a hand card may be moved");
    e.refresh_offer();
    id
}

/// "At the beginning of your first upkeep, if The Noble Serpent is in your
/// command zone, mill four cards."
#[test]
fn it_mills_four_from_the_command_zone_in_your_first_upkeep_only() {
    let mut e = Duel::new(SEED, index::FOREST)
        .commander(0, &[serpent()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    assert_eq!((graveyard(&e, P0), graveyard(&e, P1)), (4, 0));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.step == Step::Main
    });
    assert_eq!((graveyard(&e, P0), graveyard(&e, P1)), (4, 0));
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!(graveyard(&e, P0), 4, "a second upkeep mills nothing");
}

#[test]
fn it_mills_nothing_from_anywhere_else() {
    let on_board = kit::game_now(SEED, &[serpent()], &[], &[], &[]);
    let in_hand = kit::game_now(SEED, &[], &[], &[serpent()], &[]);
    assert_eq!((graveyard(&on_board, P0), graveyard(&in_hand, P0)), (0, 0));
}

/// "At the beginning of your end step, return target sea monster creature
/// card from your graveyard to the battlefield."
#[test]
fn your_end_step_returns_a_sea_monster_creature_card_of_your_graveyard() {
    let (sea, wurm) = (index::GIANT_OCTOPUS, index::CRAW_WURM);
    let mut e = kit::game_now(SEED, &[serpent()], &[], &[sea, wurm], &[sea]);
    let mine = bury(&mut e, P0, sea);
    let no_sea_monster = bury(&mut e, P0, wurm);
    let theirs = bury(&mut e, P1, sea);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(
        (e.state().turn.active, e.state().turn.step),
        (P0, Step::End)
    );
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(*options, [mine]);
    kit::aim(&mut e, &[mine], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    assert_eq!(e.state().object(mine).unwrap().controller, P0);
    for left in [no_sea_monster, theirs] {
        assert_eq!(kit::zone_of(&e, left), Zone::Graveyard);
    }
}

/// Without such a card nothing is asked, and an opponent's end step is not
/// yours.
#[test]
fn no_sea_monster_and_no_end_step_of_theirs() {
    let sea = index::GIANT_OCTOPUS;
    let mut e = kit::game_now(SEED, &[serpent()], &[], &[sea], &[]);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.step == Step::Main
    });
    let mine = bury(&mut e, P0, sea);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.step == Step::Upkeep
    });
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
}
