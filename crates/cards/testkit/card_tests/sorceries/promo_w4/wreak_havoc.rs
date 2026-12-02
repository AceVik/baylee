//! `cards/sorceries/promo_w4/wreak_havoc.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "b1d2519e-7340-4ea4-a62e-cf0740d4e57a"
fn wreak_havoc() -> CardIndex {
    card_index("b1d2519e-7340-4ea4-a62e-cf0740d4e57a")
}

/// `Wreak Havoc` (`{2}{R}{G}`): cannot be countered (survives `Counterspell`)
/// and destroys target artifact or land (excluding nonartifact creatures).
#[test]
fn wreak_havoc_cannot_be_countered_and_destroys_artifact_or_land() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), forest(), forest()])
        .battlefield(1, &[island(), island(), sol_ring(), index::GRIZZLY_BEARS])
        .hand(0, &[wreak_havoc()])
        .hand(1, &[counterspell()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, wreak_havoc());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected target choice for Wreak Havoc, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&ring));
    assert!(
        !options.contains(&bears),
        "nonartifact creatures cannot be targeted by Wreak Havoc"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .unwrap();

    // Opponent casts Counterspell targeting Wreak Havoc; Wreak Havoc still resolves.
    counter_the_top_spell(&mut engine, p0, p1);

    assert!(
        in_graveyard(&engine, p1, counterspell()).is_some(),
        "Counterspell resolved"
    );
    assert!(
        in_graveyard(&engine, p1, sol_ring()).is_some(),
        "uncounterable Wreak Havoc still destroyed Sol Ring"
    );
}
