//! `cards/sorceries/promo_w4/mwonvuli_acid_moss.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "53fb8118-f332-407b-add8-1b329e420226"
fn mwonvuli_acid_moss() -> CardIndex {
    card_index("53fb8118-f332-407b-add8-1b329e420226")
}

/// `Mwonvuli Acid-Moss` (`{2}{G}{G}`): destroys target land and searches your
/// library for a Forest card (excluding non-Forest lands) onto the battlefield
/// tapped.
#[test]
fn mwonvuli_acid_moss_destroys_land_and_ramps_forest_tapped() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .battlefield(1, &[plains()])
        .hand(0, &[mwonvuli_acid_moss(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = in_hand(&engine, p0, plains()).unwrap();
    hand_to_library_top(&mut engine, p0, plains());
    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();

    cast_from_hand(&mut engine, p0, mwonvuli_acid_moss());
    aim_at(&mut engine, p0, p1_plains);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected Forest search prompt, got {:?}", engine.pending());
    };
    assert!(
        !options.contains(&p0_plains),
        "non-Forest Plains must not be offered by Mwonvuli Acid-Moss"
    );
    let fetched = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![fetched],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, plains()).is_some());
    assert_eq!(
        engine.state().object(fetched).unwrap().zone,
        Zone::Battlefield
    );
    assert!(is_tapped(&engine, fetched), "fetched Forest enters tapped");
    assert_eq!(lands_of(&engine, p0).len(), 5);
}
