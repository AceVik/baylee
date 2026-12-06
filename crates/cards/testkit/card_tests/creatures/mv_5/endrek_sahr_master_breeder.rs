//! `cards/creatures/mv_5/endrek_sahr_master_breeder.rs`, played (report 01a22892).
//!
//! Endrek Sahr, Master Breeder: "Whenever you cast a creature spell, create X
//! 1/1 black Thrull creature tokens, where X is that spell's mana value."

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::color::{Color, ColorSet};

fn endrek_sahr_master_breeder() -> CardIndex {
    card_index("47a0079f-3544-45bc-a32a-bd93844c8c43")
}

/// Casting Gray Ogre ({2}{R}, mana value 3) makes exactly three 1/1 Thrulls.
#[test]
fn endrek_sahr_makes_three_thrulls_for_a_mana_value_three_creature_spell() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                endrek_sahr_master_breeder(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    assert!(tokens_of(&engine, p0).is_empty());

    cast_from_hand(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, stack_is_empty);

    assert!(
        on_battlefield(&engine, p0, gray_ogre()).is_some(),
        "the Ogre resolved"
    );
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 3, "X is the spell's mana value, 3");
    for token in tokens {
        assert_eq!(pt(&engine, token), (1, 1), "1/1 Thrulls");
        assert_eq!(
            engine
                .state()
                .object(token)
                .expect("token")
                .characteristics()
                .colors,
            ColorSet::from_slice(&[Color::Black]),
            "black tokens"
        );
    }
}
