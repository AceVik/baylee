//! `cards/sorceries/promo_w4/empty_the_warrens.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::{index, subtypes};

// oracle_id = "3a59c882-8bb8-49ba-862f-125020dd5bec"
fn empty_the_warrens() -> CardIndex {
    card_index("3a59c882-8bb8-49ba-862f-125020dd5bec")
}

/// `Empty the Warrens` (`{3}{R}`, Storm): creates two 1/1 red Goblin tokens per
/// resolving copy — six total when cast as the third spell of the turn.
#[test]
fn empty_the_warrens_storm_copies_create_two_goblins_each() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(
            0,
            &[index::ORNITHOPTER, index::ORNITHOPTER, empty_the_warrens()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast two {0} spells before Empty the Warrens -> storm count 2.
    for _ in 0..2 {
        cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
        pass_until(&mut engine, stack_is_empty);
    }

    cast_from_hand(&mut engine, p0, empty_the_warrens());
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(
        tokens.len(),
        6,
        "original + 2 storm copies created 6 Goblin tokens"
    );
    for &tok in &tokens {
        let ch = engine.state().object(tok).unwrap().characteristics();
        assert_eq!(pt(&engine, tok), (1, 1));
        assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Red]));
        assert!(ch.subtypes.contains(subtypes::creature::GOBLIN));
    }
}
