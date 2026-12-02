//! `cards/creatures/promo_w3/mistform_warchief.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::creature;

fn mistform_warchief() -> CardIndex {
    card_index("97f1ac0d-a3a6-46d8-ae99-b17b636fe47c")
}

/// Mistform Warchief ({2}{U} 1/3 Illusion):
/// "Creature spells you cast that share a creature type with this creature cost
/// {1} less to cast."
/// "{T}: This creature becomes the creature type of your choice until end of
/// turn."
#[test]
fn mistform_warchief_discounts_shared_creature_type_and_changes_type_until_eot() {
    let mut e = lk::game(
        SEED,
        &[mistform_warchief()],
        &[],
        &[
            index::BLIND_PHANTASM,
            grizzly_bears(),
            index::BLIND_PHANTASM,
        ],
        &[index::BLIND_PHANTASM],
    );
    let warchief = lk::obj(&e, lk::P0, mistform_warchief());
    assert_eq!(pt(&e, warchief), (1, 3));

    // As an Illusion, Blind Phantasm ({2}{U}) costs {1}{U} for P0.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    assert!(lk::castable(&e, lk::P0, index::BLIND_PHANTASM));
    cast_with_floating(&mut e, lk::P0, index::BLIND_PHANTASM);
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Tap Warchief to become Bear until end of turn (replacing Illusion).
    activate(&mut e, lk::P0, mistform_warchief(), 1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseSubtype(creature::BEAR))
        .unwrap();
    lk::settle(&mut e);
    assert!(lk::tapped(&e, warchief));

    // Now Grizzly Bears ({1}{G}) costs {G}, while Blind Phantasm ({2}{U}) is no longer reduced.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    assert!(lk::castable(&e, lk::P0, grizzly_bears()));
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    assert!(
        !lk::castable(&e, lk::P0, index::BLIND_PHANTASM),
        "Warchief is a Bear, not an Illusion, until end of turn"
    );

    // Opponent's Illusion is never discounted by your Warchief.
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    assert!(!lk::castable(&e, lk::P1, index::BLIND_PHANTASM));

    // On P0's next turn, Warchief is an Illusion again and discounts Blind Phantasm.
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    assert!(lk::castable(&e, lk::P0, index::BLIND_PHANTASM));
}
