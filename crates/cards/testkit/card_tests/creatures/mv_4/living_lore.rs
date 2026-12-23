//! Living Lore: as big as the spell it tells, and then that spell.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7c48c341-1d56-4210-9d86-181ebb206098")
}

/// The Hurricane-sized choice is Harmonize (4), not the Bears in the same
/// graveyard; it hits, is sacrificed, and three cards are drawn for nothing.
#[test]
fn it_tells_the_exiled_spell() {
    let (spell, bears) = (index::HARMONIZE, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), spell, bears], &[]);
    let told = kit::into_graveyard(&mut e, P0, spell);
    kit::into_graveyard(&mut e, P0, bears);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let (_, options) = kit::card_choice(&e);
    assert_eq!(options, vec![told], "no creature card");
    let objects = options;
    e.apply(P0, PlayerAction::ChooseObjects { objects })
        .unwrap();
    let own = kit::obj(&e, P0, card());
    assert_eq!((kit::zone_of(&e, told), pt(&e, own)), (Zone::Exile, (4, 4)));
    kit::next_main(&mut e, P0);
    let held = kit::cards_in_hand(&e, P0);
    kit::attack(&mut e, &[own]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(kit::life(&e, P1), 16);
    kit::resolve_with(&mut e, &[told]);
    assert_eq!(kit::zone_of(&e, own), Zone::Graveyard, "sacrificed");
    assert_eq!(kit::zone_of(&e, told), Zone::Graveyard, "cast and resolved");
    assert_eq!(kit::cards_in_hand(&e, P0), held + 3);
}

/// With no such card in the graveyard it is a 0/0 and dies.
#[test]
fn without_a_spell_it_is_nothing() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_none());
}
