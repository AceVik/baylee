//! Poison the Cup, played: the scry comes only with a foretold cast.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("58020778-554c-4af6-8484-0b90f64bc5d9")
}

#[test]
fn from_the_hand_it_only_destroys() {
    let mut e = kit::game_now(SEED, &[], &[gray_ogre()], &[card()], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[ogre], &[]);
    pass_until(&mut e, |e| {
        stack_is_empty(e) || !matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "no scry, got {:?}",
        e.pending()
    );
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
}

#[test]
fn foretold_it_costs_less_and_scries() {
    let mut e = kit::game_now(SEED, &[], &[gray_ogre()], &[card()], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    let cup = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    e.apply(P0, PlayerAction::Foretell { card: cup })
        .expect("two mana foretells it");
    assert_eq!(kit::zone_of(&e, cup), Zone::Exile);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    e.apply(P0, PlayerAction::CastSpell { card: cup })
        .expect("a later turn");
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        e.apply(P0, PlayerAction::ChooseMode(0)).unwrap();
    }
    kit::aim(&mut e, &[ogre], &[]);
    pass_until(&mut e, |e| {
        stack_is_empty(e) || !matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(
        !matches!(e.pending(), Pending::Priority { .. }),
        "scry 2 asks for an order"
    );
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
}
