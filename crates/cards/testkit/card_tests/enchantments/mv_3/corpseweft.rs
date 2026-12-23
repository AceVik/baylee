//! Corpseweft: the creature cards it takes from the graveyard become one
//! horror, twice as big as they are many.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9ffb5615-124e-4848-9e0d-120851bd50e5")
}

/// With `cards` in P0's graveyard: the game, the cards there, and whether the
/// ability is offered for {1}{B}.
fn weft(cards: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>, bool) {
    let mut e = kit::game_now(SEED, &[card()], &[], cards, &[]);
    let mut dead = vec![];
    for c in cards {
        dead.push(kit::into_graveyard(&mut e, P0, *c));
    }
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    e.refresh_offer();
    let offered = kit::offered(&e, card(), P0, 0);
    (e, dead, offered)
}

#[test]
fn two_cards_make_a_tapped_four_four() {
    let bears = index::GRIZZLY_BEARS;
    let (mut e, dead, offered) = weft(&[bears, bears, bears, index::SHOCK]);
    assert!(offered);
    activate(&mut e, P0, card(), 0);
    let Pending::ChooseNumber { min, max, .. } = e.pending().clone() else {
        panic!("a number is chosen: {:?}", e.pending())
    };
    assert_eq!((min, max), (1, 3), "one or more creature cards");
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    let (_, offer) = kit::card_choice(&mut e);
    assert!(!offer.contains(&dead[3]), "no Shock");
    kit::choose(&mut e, &dead[..2]);
    kit::settle(&mut e);
    let gone = |id: &ObjectId| kit::zone_of(&e, *id) == Zone::Exile;
    let exiled: Vec<bool> = dead.iter().map(gone).collect();
    assert_eq!(exiled, [true, true, false, false]);
    let [horror] = tokens_of(&e, P0)[..] else {
        panic!("one token")
    };
    assert_eq!(pt(&e, horror), (4, 4));
    assert!(kit::tapped(&e, horror));
}

#[test]
fn without_a_creature_card_there_is_nothing_to_weave() {
    assert!(!weft(&[index::SHOCK]).2);
}
