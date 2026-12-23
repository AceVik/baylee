//! Rune-Tail, Kitsune Ascendant: at 30 life it flips and your creatures take
//! no damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("710f1f8a-e5f7-4889-9f12-2611f42d5c73")
}

/// "When you have 30 or more life, flip Rune-Tail." and "Prevent all damage
/// that would be dealt to creatures you control."
#[test]
fn thirty_life_flips_it_and_your_creatures_take_no_damage() {
    let (giant, bolt, salve) = (
        index::HILL_GIANT,
        index::LIGHTNING_BOLT,
        index::HEALING_SALVE,
    );
    let mut e = kit::game_now(SEED, &[card(), giant], &[giant], &[bolt, bolt, salve], &[]);
    let (tail, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, giant));
    let theirs = kit::obj(&e, P1, giant);
    kit::next_main(&mut e, P0);
    assert!(
        types(&e, tail).contains(TypeSet::CREATURE),
        "20 life are too few"
    );

    e.dev_state_mut(P0).expect("the harness may set up").players[0].life = 28;
    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Red, 2)]);
    kit::announce(&mut e, P0, salve, 0, 0, &[], &[P0]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 31);
    assert!(!types(&e, tail).contains(TypeSet::CREATURE));
    assert!(
        types(&e, tail).contains(TypeSet::ENCHANTMENT),
        "Rune-Tail's Essence"
    );

    kit::cast_at(&mut e, P0, bolt, &[mine], &[]);
    assert_eq!(kit::damage_on(&e, mine), 0);
    kit::cast_at(&mut e, P0, bolt, &[theirs], &[]);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
}
