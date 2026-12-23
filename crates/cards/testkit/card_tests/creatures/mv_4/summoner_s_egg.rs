//! Summoner's Egg: what was laid into it comes out when it breaks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2209ebd4-1131-4b8e-b0f5-aa9506dc0057")
}

/// "When this creature enters, you may exile a card from your hand face down.
/// When this creature dies, turn the exiled card face up. If it's a creature
/// card, put it onto the battlefield under your control."
#[test]
fn a_creature_card_from_the_hand_hatches() {
    for (inside, hatches) in [(index::HILL_GIANT, true), (index::LIGHTNING_BOLT, false)] {
        let mut e = kit::game_now(SEED, &[], &[], &[card(), inside], &[]);
        let laid = in_hand(&e, P0, inside).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        cast_with_floating(&mut e, P0, card());
        let (player, offered) = kit::card_choice(&mut e);
        assert_eq!((player, offered), (P0, vec![laid]));
        kit::choose(&mut e, &[laid]);
        kit::settle(&mut e);
        let object = e.state().object(laid).unwrap();
        assert_eq!(object.zone, Zone::Exile);
        assert_eq!(
            [P0, P1].map(|p| object.may_look_at_exile(p)),
            [false, false]
        );
        let egg = kit::obj(&e, P0, card());
        kill(&mut e, egg);
        assert_eq!(kit::zone_of(&e, laid) == Zone::Battlefield, hatches);
    }
}

/// "You may": an empty egg breaks without anything.
#[test]
fn an_empty_egg_holds_nothing() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), giant], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, P0, card());
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    let egg = kit::obj(&e, P0, card());
    kill(&mut e, egg);
    assert!(in_hand(&e, P0, giant).is_some());
}
