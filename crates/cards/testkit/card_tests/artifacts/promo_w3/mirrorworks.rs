#[allow(clippy::wildcard_imports)]
use super::*;

fn mirrorworks() -> CardIndex {
    card_index("fd9c4ebe-cc9c-427c-8105-adb1703c191b")
}

#[test]
fn mirrorworks_copies_another_nontoken_artifact_when_two_paid() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mirrorworks(), forest(), forest()])
        .hand(0, &[ornithopter()])
        .hand(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(all_on_battlefield(&engine, p0, ornithopter()).len(), 1);
    let copies = tokens_of(&engine, p0);
    assert_eq!(copies.len(), 1);
    assert_eq!(pt(&engine, copies[0]), (0, 2));
    assert!(types(&engine, copies[0]).contains(TypeSet::ARTIFACT));
    assert!(keywords(&engine, copies[0]).contains(KeywordSet::FLYING));

    // Opponent's entering artifact does not trigger P0's Mirrorworks (and token itself did not re-trigger).
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 1);
}
