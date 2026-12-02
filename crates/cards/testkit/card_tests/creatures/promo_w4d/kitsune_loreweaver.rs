#[allow(clippy::wildcard_imports)]
use super::*;

fn kitsune_loreweaver() -> CardIndex {
    card_index("d989d8aa-2b2a-4fd2-a8c9-1d182909987c")
}

#[test]
fn kitsune_loreweaver_pumps_toughness_equal_to_cards_in_hand_until_end_of_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[kitsune_loreweaver(), plains(), plains()])
        .hand(0, &[plains(), plains(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let weaver = on_battlefield(&engine, p0, kitsune_loreweaver()).expect("Loreweaver out");
    assert_eq!(pt(&engine, weaver), (2, 1));
    let cards = hand_size(&engine, p0) as i16;
    assert!(cards >= 3);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, kitsune_loreweaver(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, weaver), (2, 1 + cards));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, weaver), (2, 1), "pump wears off at end of turn");
}
