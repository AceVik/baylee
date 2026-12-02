//! `cards/sorceries/promo_w3/final_judgment.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "69ef9308-bc25-4f3c-a5fd-1ebaed6e4842"
fn final_judgment() -> CardIndex {
    card_index("69ef9308-bc25-4f3c-a5fd-1ebaed6e4842")
}

/// `Final Judgment` (`{4}{W}{W}`): exiles all creatures on both sides,
/// including indestructible creatures, while leaving noncreatures untouched.
#[test]
fn final_judgment_exiles_all_creatures_including_indestructible() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
                sol_ring(),
            ],
        )
        .battlefield(1, &[darksteel_gargoyle(), index::HILL_GIANT, plains()])
        .hand(0, &[final_judgment()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_gargoyle = on_battlefield(&engine, p1, darksteel_gargoyle()).unwrap();
    let p1_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, final_judgment());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(p0_bears).unwrap().zone, Zone::Exile);
    assert_eq!(
        engine.state().object(p1_gargoyle).unwrap().zone,
        Zone::Exile,
        "indestructible creature is exiled"
    );
    assert_eq!(engine.state().object(p1_giant).unwrap().zone, Zone::Exile);
    assert!(in_graveyard(&engine, p1, darksteel_gargoyle()).is_none());
    assert!(
        on_battlefield(&engine, p0, sol_ring()).is_some(),
        "noncreature artifact survives"
    );
    assert!(
        on_battlefield(&engine, p1, plains()).is_some(),
        "lands survive"
    );
}
