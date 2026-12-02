#[allow(clippy::wildcard_imports)]
use super::*;

fn llanowar_empath() -> CardIndex {
    card_index("0f71416c-e244-48b4-acbe-2a8ef540db0f")
}

#[test]
fn llanowar_empath_scries_two_then_puts_revealed_creature_into_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[llanowar_empath(), forest(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let top_forest = hand_to_library_top(&mut engine, p0, forest());
    let second_bear = hand_to_library_top(&mut engine, p0, grizzly_bears());

    cast_from_hand(&mut engine, p0, llanowar_empath());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange {
        cards,
        piles,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Scry Arrange prompt");
    };
    assert_eq!(prompt, ArrangePrompt::Scry);
    assert_eq!(piles, scry_piles(2));
    assert_eq!(cards, vec![second_bear, top_forest]);

    engine
        .apply(p0, look_answer(&cards, &[top_forest]))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, llanowar_empath()).is_some());
    assert!(in_hand(&engine, p0, grizzly_bears()).is_some());
    assert_eq!(hand_size(&engine, p0), 1);
}

#[test]
fn llanowar_empath_leaves_noncreature_on_top_after_scry() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[llanowar_empath()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, llanowar_empath());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards, .. } = engine.pending().clone() else {
        panic!("expected Scry Arrange");
    };
    engine.apply(p0, look_answer(&cards, &[])).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(hand_size(&engine, p0), 0);
}
