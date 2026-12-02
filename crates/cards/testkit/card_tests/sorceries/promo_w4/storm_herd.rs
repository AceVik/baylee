//! `cards/sorceries/promo_w4/storm_herd.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

// oracle_id = "30aa362b-7ab1-486e-9802-1171e0dc2416"
fn storm_herd() -> CardIndex {
    card_index("30aa362b-7ab1-486e-9802-1171e0dc2416")
}

/// `Storm Herd` (`{8}{W}{W}`): creates X 1/1 white Pegasus creature tokens with
/// flying, where X equals your life total on resolution.
#[test]
fn storm_herd_creates_flying_pegasus_tokens_equal_to_your_life_total() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .life(0, 6)
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(0, &[storm_herd()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, storm_herd());
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(
        tokens.len(),
        6,
        "created 6 Pegasus tokens matching P0's life total of 6"
    );
    for &tok in &tokens {
        let ch = engine.state().object(tok).unwrap().characteristics();
        assert_eq!(pt(&engine, tok), (1, 1));
        assert!(keywords(&engine, tok).contains(KeywordSet::FLYING));
        assert_eq!(ch.colors, ColorSet::from_slice(&[Color::White]));
        assert!(ch.subtypes.contains(subtypes::creature::PEGASUS));
    }
}
