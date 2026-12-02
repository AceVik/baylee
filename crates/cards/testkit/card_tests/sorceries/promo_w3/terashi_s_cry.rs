//! `cards/sorceries/promo_w3/terashi_s_cry.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::{index, subtypes};

// oracle_id = "64212311-9d66-4c25-8cf0-88ae4cac132f"
fn terashi_s_cry() -> CardIndex {
    card_index("64212311-9d66-4c25-8cf0-88ae4cac132f")
}

/// `Terashi's Cry` (`{3}{W}`, Sorcery — Arcane): taps up to three target
/// creatures, leaving untargeted creatures untapped.
#[test]
fn terashi_s_cry_taps_up_to_three_target_creatures() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains()])
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
            ],
        )
        .hand(0, &[terashi_s_cry()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, terashi_s_cry()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Terashi's Cry has the Arcane subtype"
    );

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let elf = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();

    cast_from_hand(&mut engine, p0, terashi_s_cry());
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!(
            "expected up-to-three target prompt for Terashi's Cry, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((min, max), (0, 3));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, elf, giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, bears));
    assert!(is_tapped(&engine, elf));
    assert!(is_tapped(&engine, giant));
    assert!(
        !is_tapped(&engine, lions),
        "fourth untargeted creature remains untapped"
    );
}
