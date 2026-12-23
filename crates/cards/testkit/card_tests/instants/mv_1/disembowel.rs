//! `cards/instants/mv_1/disembowel.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn x_is_the_mana_value_of_what_it_may_target() {
    let card = index::DISEMBOWEL;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[card],
        &[],
    );
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card);
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("{:?}", e.pending())
    };
    assert_eq!(options, vec![bears], "mana value two and no other");
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, bears),
        if card == index::REPEAL {
            Zone::Hand
        } else {
            Zone::Graveyard
        }
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P0)).len(),
        usize::from(card == index::REPEAL),
        "Repeal draws"
    );
}
