//! Mosswood Dreadknight // Dread Whispers: dead, it is cast once more as its
//! Adventure, and from exile as the creature again.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::zones2_kit::{only_mana, playable};
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5783facf-d26e-4aae-a753-b9dc553361c1")
}

/// A Dreadknight that has just died on its owner's turn.
fn dead_knight() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let knight = kit::obj(&e, P0, card());
    assert!(keywords(&e, knight).contains(KeywordSet::TRAMPLE));
    kill(&mut e, knight);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, knight), Zone::Graveyard);
    (e, knight)
}

/// "When this creature dies, you may cast it from your graveyard as an
/// Adventure", which is "You draw a card and you lose 1 life", and then the
/// creature waits in exile.
#[test]
fn it_goes_on_an_adventure_from_the_graveyard_and_comes_back() {
    let (mut e, knight) = dead_knight();
    only_mana(&mut e, P0, &[(ManaColor::Green, 2)]);
    assert!(!playable(&e, P0, knight), "not as the creature");
    only_mana(&mut e, P0, &[(ManaColor::Black, 2)]);
    assert!(playable(&e, P0, knight));
    let held = kit::cards_in_hand(&e, P0);
    e.apply(P0, PlayerAction::CastSpell { card: knight })
        .expect("Dread Whispers is offered");
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), held + 1);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (19, 20));
    assert_eq!(kit::zone_of(&e, knight), Zone::Exile);

    only_mana(&mut e, P0, &[(ManaColor::Black, 2)]);
    assert!(!playable(&e, P0, knight), "the Adventure is over");
    only_mana(&mut e, P0, &[(ManaColor::Green, 2)]);
    e.apply(P0, PlayerAction::CastSpell { card: knight })
        .expect("the creature is offered from exile");
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, knight), Zone::Battlefield);
    assert_eq!(pt(&e, knight), (3, 2));
}

/// "Until the end of your next turn."
#[test]
fn the_way_back_closes_with_the_next_turn() {
    let (mut e, knight) = dead_knight();
    let mana = [(ManaColor::Black, 2)];
    kit::next_main(&mut e, P1);
    only_mana(&mut e, P1, &mana);
    assert!(!playable(&e, P1, knight), "only its owner");
    kit::next_main(&mut e, P0);
    only_mana(&mut e, P0, &mana);
    assert!(playable(&e, P0, knight), "the next turn");
    kit::next_main(&mut e, P0);
    only_mana(&mut e, P0, &mana);
    assert!(!playable(&e, P0, knight), "one turn too late");
}
