//! `crates/cards/sets/2003/src/lgn/mistform_ultimus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

fn mistform_ultimus() -> CardIndex {
    card_index("7bf0e628-06b5-4e12-a526-a2bce08844f2")
}

/// Mistform Ultimus ({3}{U} 3/3 Legendary Illusion):
/// "Mistform Ultimus is every creature type (even if this card isn't on the
/// battlefield)."
#[test]
fn mistform_ultimus_has_every_creature_type_in_hand_battlefield_and_graveyard() {
    let mut e = lk::game(
        SEED,
        &[index::MUSCLE_SLIVER],
        &[],
        &[mistform_ultimus(), index::WRATH_OF_GOD],
        &[],
    );
    let ultimus_hand = in_hand(&e, lk::P0, mistform_ultimus()).unwrap();
    let hand_subtypes = e
        .state()
        .object(ultimus_hand)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(hand_subtypes.contains(subtypes::creature::SLIVER));
    assert!(hand_subtypes.contains(subtypes::creature::DRAGON));
    assert!(hand_subtypes.contains(subtypes::creature::GOBLIN));

    // Cast onto the battlefield: Muscle Sliver's "All Sliver creatures get +1/+1" buffs it to 4/4.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, mistform_ultimus());
    lk::settle(&mut e);

    let ultimus = lk::obj(&e, lk::P0, mistform_ultimus());
    assert!(
        e.state()
            .object(ultimus)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::LEGENDARY)
    );
    assert_eq!(
        pt(&e, ultimus),
        (4, 4),
        "Muscle Sliver buffs Ultimus as a Sliver"
    );
    let bf_subtypes = e
        .state()
        .object(ultimus)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(bf_subtypes.contains(subtypes::creature::SLIVER));
    assert!(bf_subtypes.contains(subtypes::creature::ELF));
    assert!(bf_subtypes.contains(subtypes::creature::ZOMBIE));

    // In the graveyard, it is still every creature type.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, index::WRATH_OF_GOD);
    lk::settle(&mut e);
    let gy_subtypes = e
        .state()
        .object(ultimus)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(gy_subtypes.contains(subtypes::creature::BIRD));
    assert!(gy_subtypes.contains(subtypes::creature::WIZARD));
}
