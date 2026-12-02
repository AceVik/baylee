//! `cards/sorceries/promo_w4/sound_the_call.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

// oracle_id = "8f0ab2fb-297a-4824-8d2c-0120eec09e5e"
fn sound_the_call() -> CardIndex {
    card_index("8f0ab2fb-297a-4824-8d2c-0120eec09e5e")
}

/// `Sound the Call` (`{2}{G}`): creates a 1/1 green Wolf creature token that
/// dynamically gets `+1/+1` for each card named `Sound the Call` across all
/// graveyards.
#[test]
fn sound_the_call_wolf_token_scales_with_copies_in_all_graveyards() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
        .battlefield(1, &[forest(), forest(), forest()])
        .hand(0, &[sound_the_call(), sound_the_call()])
        .hand(1, &[sound_the_call()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_forests = all_on_battlefield(&engine, p0, forest());

    // First cast resolves -> 1 copy in P0's graveyard -> Wolf is 2/2.
    tap_mana_where(&mut engine, p0, |id| p0_forests[..3].contains(&id));
    cast_with_floating(&mut engine, p0, sound_the_call());
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let wolf1 = tokens[0];
    let ch = engine.state().object(wolf1).unwrap().characteristics();
    assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Green]));
    assert!(ch.subtypes.contains(subtypes::creature::WOLF));
    assert_eq!(pt(&engine, wolf1), (2, 2), "1/1 + 1 graveyard copy = 2/2");

    // Opponent casts their copy on their turn -> 2 copies across graveyards -> both Wolves are 3/3.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, sound_the_call());
    pass_until(&mut engine, stack_is_empty);

    let p1_wolves = tokens_of(&engine, p1);
    assert_eq!(p1_wolves.len(), 1);
    assert_eq!(
        pt(&engine, wolf1),
        (3, 3),
        "counts opponent's graveyard too"
    );
    assert_eq!(pt(&engine, p1_wolves[0]), (3, 3));

    // P0 casts a second copy on P0's next turn -> 3 copies total -> all Wolves are 4/4.
    reach_their_main_phase(&mut engine, p0);
    tap_mana_where(&mut engine, p0, |id| p0_forests[..3].contains(&id));
    cast_with_floating(&mut engine, p0, sound_the_call());
    pass_until(&mut engine, stack_is_empty);

    let all_wolves = tokens_of(&engine, p0);
    assert_eq!(all_wolves.len(), 2);
    for &wolf in &all_wolves {
        assert_eq!(pt(&engine, wolf), (4, 4), "1/1 + 3 graveyard copies = 4/4");
    }
    assert_eq!(pt(&engine, p1_wolves[0]), (4, 4));
}
