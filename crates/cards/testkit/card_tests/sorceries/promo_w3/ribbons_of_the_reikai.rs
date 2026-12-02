//! `cards/sorceries/promo_w3/ribbons_of_the_reikai.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::{index, subtypes};

// oracle_id = "22b76ab7-9658-41a3-b8bb-fc02de0631a4"
fn ribbons_of_the_reikai() -> CardIndex {
    card_index("22b76ab7-9658-41a3-b8bb-fc02de0631a4")
}

/// `Ribbons of the Reikai` (`{4}{U}`, Sorcery — Arcane): draws a card for each
/// Spirit you control, ignoring non-Spirit creatures and opponent's Spirits.
#[test]
fn ribbons_of_the_reikai_draws_for_each_spirit_you_control() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                index::LANTERN_KAMI,
                index::HANA_KAMI,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::LANTERN_KAMI])
        .hand(0, &[ribbons_of_the_reikai()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, ribbons_of_the_reikai()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Ribbons of the Reikai has the Arcane subtype"
    );

    let lib_before = library_size(&engine, p0);
    cast_from_hand(&mut engine, p0, ribbons_of_the_reikai());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        2,
        "drew 2 cards for 2 controlled Spirits (ignoring Grizzly Bears and P1's Spirit)"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 2);
}
