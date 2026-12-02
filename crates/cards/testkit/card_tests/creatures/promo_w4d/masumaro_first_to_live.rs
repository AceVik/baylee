#[allow(clippy::wildcard_imports)]
use super::*;

fn masumaro_first_to_live() -> CardIndex {
    card_index("8af347b8-89fa-499e-8e5a-77463edd6773")
}

#[test]
fn masumaro_first_to_live_has_power_and_toughness_twice_hand_size() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[masumaro_first_to_live()])
        .hand(0, &[forest(), forest(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let masumaro = on_battlefield(&engine, p0, masumaro_first_to_live()).expect("Masumaro out");
    let initial = hand_size(&engine, p0) as i16;
    assert_eq!(pt(&engine, masumaro), (initial * 2, initial * 2));

    let p_card = in_hand(&engine, p0, plains()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: p_card })
        .unwrap();
    let after = hand_size(&engine, p0) as i16;
    assert_eq!(after, initial - 1);
    assert_eq!(pt(&engine, masumaro), (after * 2, after * 2));
}
