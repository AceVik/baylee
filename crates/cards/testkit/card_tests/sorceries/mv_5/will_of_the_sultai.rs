//! Will of the Sultai: lands back from my graveyard, counters for my lands,
//! or both while I control a commander.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("951a0e34-e610-477f-b441-6680df55a29b")
}

/// Grizzly Bears of mine, a Forest in my graveyard and a library of Forests.
/// The Will is being cast, with my commander on the battlefield or not.
fn will(commanded: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let (bears, wizard) = (index::GRIZZLY_BEARS, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[bears])
        .commander(0, &[wizard])
        .hand(0, &[card(), forest()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit::into_graveyard(&mut e, P0, forest());
    if commanded {
        let command = e.state().zones.list(ZoneLocation::Command(P0)).to_vec();
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_object_and_resolve(&mut e, P0, command[0]);
    }
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, card());
    let bears = kit::obj(&e, P0, bears);
    (e, bears)
}

/// "Target player mills three cards. Return all land cards from your
/// graveyard to the battlefield tapped." The three milled Forests come too.
#[test]
fn the_lands_i_milled_come_back_tapped() {
    let (mut e, _) = will(false);
    let Pending::ChooseCastMode { options, .. } = e.pending() else {
        panic!("a mode is chosen, got {:?}", e.pending())
    };
    assert_eq!(options.len(), 2, "one of the two without a commander");
    let slot = choose_cast_kind(&e, CastModeKind::Mode(0));
    e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
    kit::aim_player(&mut e, P0);
    kit::settle(&mut e);
    let lands = lands_of(&e, P0);
    assert_eq!(lands.len(), 4);
    assert!(lands.iter().all(|&land| kit::tapped(&e, land)));
}

/// "If you control a commander as you cast this spell, you may choose both
/// instead." Three lands went from the opponent's library to their own
/// graveyard, so the Bears count the one of mine that came back.
#[test]
fn both_with_a_commander() {
    let (mut e, bears) = will(true);
    choose_modes(&mut e, P0, 0b11);
    kit::aim_player(&mut e, P1);
    aim_at(&mut e, P0, bears);
    kit::settle(&mut e);
    assert_eq!(lands_of(&e, P0).len(), 1);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, bears), (3, 3));
    assert!(keywords_of(&e, bears).contains(KeywordSet::TRAMPLE));
    kit::next_main(&mut e, P0);
    assert!(!keywords_of(&e, bears).contains(KeywordSet::TRAMPLE));
}
