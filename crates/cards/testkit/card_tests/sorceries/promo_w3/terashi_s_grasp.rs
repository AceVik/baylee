//! `cards/sorceries/promo_w3/terashi_s_grasp.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::{index, subtypes};

// oracle_id = "d4738552-3a5e-43c5-a975-8b77618bacaf"
fn terashi_s_grasp() -> CardIndex {
    card_index("d4738552-3a5e-43c5-a975-8b77618bacaf")
}

/// `Terashi's Grasp` (`{2}{W}`, Sorcery — Arcane): destroys target artifact or
/// enchantment (excluding creatures and lands) and gains life equal to its mana
/// value.
#[test]
fn terashi_s_grasp_destroys_artifact_or_enchantment_and_gains_its_mv_as_life() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains()])
        .battlefield(
            1,
            &[
                index::MIND_S_EYE,
                fastbond(),
                index::GRIZZLY_BEARS,
                plains(),
            ],
        )
        .hand(0, &[terashi_s_grasp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spell_id = in_hand(&engine, p0, terashi_s_grasp()).unwrap();
    assert!(
        engine
            .state()
            .object(spell_id)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::spell::ARCANE),
        "Terashi's Grasp has the Arcane subtype"
    );

    let mind_s_eye = on_battlefield(&engine, p1, index::MIND_S_EYE).unwrap();
    let p1_fastbond = on_battlefield(&engine, p1, fastbond()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();

    cast_from_hand(&mut engine, p0, terashi_s_grasp());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected artifact/enchantment target choice, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&mind_s_eye) && options.contains(&p1_fastbond));
    assert!(!options.contains(&p1_bears) && !options.contains(&p1_plains));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![mind_s_eye],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::MIND_S_EYE).is_some());
    assert_eq!(
        engine.state().players[0].life,
        25,
        "gained 5 life equal to Mind's Eye's mana value"
    );
}
