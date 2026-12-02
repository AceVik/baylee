//! `cards/2005/src/psal/leyline_of_the_meek.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leyline_of_the_meek() -> CardIndex {
    card_index("971f7b30-0088-4e12-bc1a-262acc7f5f90")
}

fn honden_of_life_s_web() -> CardIndex {
    card_index("a1fdfcc6-4b3c-40f8-a9e4-dff9ace74a59")
}

/// `Leyline of the Meek` ({2}{W}{W}, Enchantment):
/// May start the game on the battlefield from an opening hand (CR 103.6a) and
/// gives creature tokens `+1/+1` while leaving non-token creatures untouched.
#[test]
fn leyline_of_the_meek_enters_in_opening_hand_and_buffs_tokens_only() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[honden_of_life_s_web(), grizzly_bears()])
        .hand(0, &[leyline_of_the_meek()])
        .start();
    keep_mulligans(&mut engine);

    assert!(matches!(
        engine.pending(),
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::OpeningHandBattlefield,
            ..
        } if *player == p0
    ));
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    reach_main_phase(&mut engine, p0);

    assert!(on_battlefield(&engine, p0, leyline_of_the_meek()).is_some());
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    assert_eq!(
        pt(&engine, bears),
        (2, 2),
        "non-token creature gets no buff"
    );

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&engine, tokens[0]), (2, 2), "1/1 Spirit token is 2/2");
}
