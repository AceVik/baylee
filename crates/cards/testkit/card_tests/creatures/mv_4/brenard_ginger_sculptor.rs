//! `brenard_ginger_sculptor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The copy is a 1/1 Food Golem, so Brenard makes it a 3/3 with trample, and
/// it can be eaten.
#[test]
fn the_copy_is_a_food_golem_and_can_be_eaten() {
    let brenard = card_index("1a2ab12a-5778-40df-a2ec-2733a7121cb4");
    let mut e = lk::game_now(
        SEED,
        &[brenard, index::GRIZZLY_BEARS],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    lk::aim(&mut e, &[bears], &[]);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    let golem = tokens_of(&e, P0)[0];
    assert_eq!(pt(&e, golem), (3, 3));
    assert!(keywords(&e, golem).contains(KeywordSet::TRAMPLE));
    let life = lk::life(&e, P0);
    lk::next_main(&mut e, P0);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected");
    };
    let &(source, ability_index) = legal
        .abilities
        .iter()
        .find(|(source, _)| *source == golem)
        .expect("the Food's ability is offered");
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P0), life + 3);
    assert!(tokens_of(&e, P0).is_empty());
}
