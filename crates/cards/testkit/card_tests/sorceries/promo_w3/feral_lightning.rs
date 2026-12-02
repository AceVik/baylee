//! `cards/sorceries/promo_w3/feral_lightning.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

// oracle_id = "acd17fbf-645b-4c4d-b2c6-44127e3b743d"
fn feral_lightning() -> CardIndex {
    card_index("acd17fbf-645b-4c4d-b2c6-44127e3b743d")
}

/// `Feral Lightning` (`{3}{R}{R}{R}`): creates three 3/1 red Elemental creature
/// tokens with haste that can attack immediately and are exiled at the
/// beginning of the next end step.
#[test]
fn feral_lightning_creates_three_haste_elementals_and_exiles_at_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[feral_lightning()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, feral_lightning());
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 3, "created three Elemental tokens");
    for &tok in &tokens {
        let ch = engine.state().object(tok).unwrap().characteristics();
        assert_eq!(pt(&engine, tok), (3, 1));
        assert!(keywords(&engine, tok).contains(KeywordSet::HASTE));
        assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Red]));
        assert!(ch.subtypes.contains(subtypes::creature::ELEMENTAL));
    }

    // All three tokens have haste and attack immediately for 9 damage.
    lk::attack(&mut engine, &tokens);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(engine.state().players[1].life, 11);

    // Delayed trigger exiles all three tokens at the beginning of the next end step.
    reach_their_main_phase(&mut engine, p1);
    assert!(
        tokens_of(&engine, p0).is_empty(),
        "all three Elemental tokens were exiled at end step"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        1,
        "tokens were exiled, not put into graveyard (only Feral Lightning is in graveyard)"
    );
}
