//! `cards/sorceries/promo_w3/sosuke_s_summons.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

// oracle_id = "6be663a5-70e2-435a-91ae-16168402787b"
fn sosuke_s_summons() -> CardIndex {
    card_index("6be663a5-70e2-435a-91ae-16168402787b")
}

/// `Sosuke's Summons` (`{2}{G}`): creates two 1/1 green Snake tokens, ignores
/// token Snakes and opponent's nontoken Snakes, and returns from your graveyard
/// to your hand when a nontoken Snake you control enters.
#[test]
fn sosuke_s_summons_creates_snakes_and_returns_on_your_nontoken_snake() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[sosuke_s_summons(), sakura_tribe_elder()])
        .hand(1, &[sakura_tribe_elder()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Sosuke's Summons: creates two 1/1 green Snake tokens, does NOT
    // trigger itself from the token Snakes entering.
    cast_from_hand(&mut engine, p0, sosuke_s_summons());
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 2, "created two Snake tokens");
    for &tok in &tokens {
        let ch = engine.state().object(tok).unwrap().characteristics();
        assert_eq!(pt(&engine, tok), (1, 1));
        assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Green]));
        assert!(ch.subtypes.contains(subtypes::creature::SNAKE));
    }
    assert!(
        in_graveyard(&engine, p0, sosuke_s_summons()).is_some(),
        "token Snakes do not trigger Sosuke's Summons from graveyard"
    );

    // Opponent's nontoken Snake entering does NOT trigger P0's Sosuke's Summons.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, sakura_tribe_elder());
    pass_until(&mut engine, stack_is_empty);
    assert!(
        in_graveyard(&engine, p0, sosuke_s_summons()).is_some(),
        "opponent's nontoken Snake does not trigger P0's Sosuke's Summons"
    );

    // Your own nontoken Snake entering DOES trigger graveyard return.
    reach_their_main_phase(&mut engine, p0);
    cast_from_hand(&mut engine, p0, sakura_tribe_elder());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });

    let Pending::YesNo { player, .. } = engine.pending().clone() else {
        panic!(
            "expected YesNo graveyard return prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_hand(&engine, p0, sosuke_s_summons()).is_some(),
        "Sosuke's Summons returned from graveyard to hand"
    );
    assert!(in_graveyard(&engine, p0, sosuke_s_summons()).is_none());
}
