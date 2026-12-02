//! `cards/sorceries/promo_w4/wurmcalling.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

// oracle_id = "8dd0f86d-6f9e-47e3-97dd-3a3fc075ea93"
fn wurmcalling() -> CardIndex {
    card_index("8dd0f86d-6f9e-47e3-97dd-3a3fc075ea93")
}

/// `Wurmcalling` (`{X}{G}`, Buyback `{2}{G}`): creates an X/X green Wurm token,
/// returning `Wurmcalling` to your hand when buyback is paid and putting it in
/// your graveyard when declined.
#[test]
fn wurmcalling_creates_x_by_x_wurm_with_optional_buyback() {
    let p0 = PlayerId::new(0);

    // Case 1: X = 3 with Buyback {2}{G} ({3}{G} + {2}{G} = 7 mana) -> 3/3 Wurm + bought back.
    let mut paid = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[wurmcalling()])
        .start();
    keep_mulligans(&mut paid);
    reach_main_phase(&mut paid, p0);

    tap_all_mana(&mut paid, p0);
    cast_with_floating(&mut paid, p0, wurmcalling());
    paid.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();
    answer_buyback(&mut paid, p0, true);
    pass_until(&mut paid, stack_is_empty);

    assert_eq!(paid.state().players[0].mana_pool.total(), 0);
    let tokens = tokens_of(&paid, p0);
    assert_eq!(tokens.len(), 1);
    let ch = paid.state().object(tokens[0]).unwrap().characteristics();
    assert_eq!(pt(&paid, tokens[0]), (3, 3));
    assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Green]));
    assert!(ch.subtypes.contains(subtypes::creature::WURM));
    assert_bought_back(&paid, p0, wurmcalling());

    // Case 2: X = 4 without Buyback ({4}{G} = 5 mana) -> 4/4 Wurm + goes to graveyard.
    let mut plain = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[wurmcalling()])
        .start();
    keep_mulligans(&mut plain);
    reach_main_phase(&mut plain, p0);

    tap_all_mana(&mut plain, p0);
    cast_with_floating(&mut plain, p0, wurmcalling());
    plain.apply(p0, PlayerAction::ChooseNumber(4)).unwrap();
    answer_buyback(&mut plain, p0, false);
    pass_until(&mut plain, stack_is_empty);

    let tokens2 = tokens_of(&plain, p0);
    assert_eq!(tokens2.len(), 1);
    assert_eq!(pt(&plain, tokens2[0]), (4, 4));
    assert_not_bought_back(&plain, p0, wurmcalling());
}
