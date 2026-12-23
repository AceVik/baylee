//! `cards/enchantments/sagas/mv_1/kumano_faces_kakkazan.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// One damage, a counter for the next creature, and then Etching of Kumano,
/// whose controller's burn exiles.
#[test]
fn its_chapters_burn_grow_and_become_the_etching() {
    let card = index::KUMANO_FACES_KAKKAZAN;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[card, bears, index::LIGHTNING_BOLT],
        &[],
    );
    let id = in_hand(&e, P0, card).unwrap();
    let life = kit::life(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), life - 1);
    kit::next_main(&mut e, P0);
    kit::settle(&mut e);
    let creature = in_hand(&e, P0, bears).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, bears);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, creature, CounterKind::P1P1), 1);
    kit::next_main(&mut e, P0);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, id), Zone::Battlefield);
    assert_eq!(pt(&e, id), (2, 2));
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[giant], &[]);
    assert_eq!(kit::zone_of(&e, giant), Zone::Exile);
}
