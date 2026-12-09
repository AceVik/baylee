//! `cards/creatures/mv_5/endrek_sahr_master_breeder.rs`, played (report 01a22892).
//!
//! Endrek Sahr, Master Breeder: "Whenever you cast a creature spell, create X
//! 1/1 black Thrull creature tokens, where X is that spell's mana value. When
//! you control seven or more Thrulls, sacrifice Endrek Sahr."

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;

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

/// A noncreature spell and a mana value 0 creature make no Thrull; Grizzly
/// Bears makes two, Serra Angel five more, and at seven Thrulls the state
/// trigger sacrifices Endrek Sahr (moved here from wave 5's `promo_w5c`).
#[test]
fn endrek_sahr_creates_thrulls_per_creature_mv_and_sacrifices_at_seven() {
    let mut e = lk::game(
        SEED,
        &[endrek_sahr_master_breeder()],
        &[],
        &[
            index::MEMNITE,
            grizzly_bears(),
            serra_angel(),
            lightning_bolt(),
        ],
        &[],
    );
    let count_thrulls = |e: &Engine<RegistryLookup>| {
        e.state()
            .battlefield_view()
            .iter()
            .filter(|id| {
                e.state().object(**id).is_some_and(|o| {
                    o.controller == lk::P0
                        && o.token.is_some()
                        && o.characteristics()
                            .subtypes
                            .contains(baylee_core::generated::subtypes::creature::THRULL)
                })
            })
            .count()
    };

    // Noncreature spell and MV-0 creature create 0 Thrulls.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    cast_with_floating(&mut e, lk::P0, index::MEMNITE);
    lk::settle(&mut e);
    assert_eq!(count_thrulls(&e), 0);

    // Cast Grizzly Bears (MV 2) -> 2 Thrulls -> Endrek Sahr remains.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    assert_eq!(count_thrulls(&e), 2);
    assert!(on_battlefield(&e, lk::P0, endrek_sahr_master_breeder()).is_some());

    // Cast Serra Angel (MV 5) -> +5 Thrulls = 7 -> state trigger sacrifices Endrek Sahr.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, lk::P0, serra_angel());
    lk::settle(&mut e);
    assert_eq!(count_thrulls(&e), 7);
    assert!(in_graveyard(&e, lk::P0, endrek_sahr_master_breeder()).is_some());
}
