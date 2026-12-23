//! Screams from Within: it returns when the creature it enchants dies.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a3b3b9ae-1e48-481d-80a5-7e2a26cf2f50")
}

/// "When enchanted creature dies, return this card from your graveyard to the battlefield."
#[test]
fn it_returns_onto_another_creature_when_its_host_dies() {
    let (elves, ogre) = (index::LLANOWAR_ELVES, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[], &[elves, ogre], &[card()], &[]);
    let (small, big) = (kit::obj(&e, P1, elves), kit::obj(&e, P1, ogre));
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[small], &[]);

    let (asked, hosts) = kit::card_choice(&mut e);
    assert_eq!(kit::zone_of(&e, small), Zone::Graveyard, "-1/-1 killed it");
    assert_eq!(
        (asked, hosts),
        (P0, vec![big]),
        "whoever returns it chooses"
    );
    kit::choose(&mut e, &[big]);
    kit::settle(&mut e);
    let aura = kit::obj(&e, P0, card());
    assert_eq!(e.state().object(aura).unwrap().attached_to, Some(big));
    assert_eq!(pt(&e, big), (1, 1));
}

/// An Aura with nothing to enchant stays where it is (CR 303.4g).
#[test]
fn it_stays_in_the_graveyard_when_no_creature_is_left() {
    let elves = index::LLANOWAR_ELVES;
    let mut e = kit::game_now(SEED, &[], &[elves], &[card()], &[]);
    let small = kit::obj(&e, P1, elves);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, card(), &[small], &[]);
    assert!(on_battlefield(&e, P0, card()).is_none());
    assert!(in_graveyard(&e, P0, card()).is_some());
}
