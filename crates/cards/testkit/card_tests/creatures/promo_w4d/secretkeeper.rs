#[allow(clippy::wildcard_imports)]
use super::*;

fn secretkeeper() -> CardIndex {
    card_index("709a8bf0-bd0b-4ee0-9c06-98b7551447b5")
}

#[test]
fn secretkeeper_gets_pump_and_flying_only_while_holding_more_cards() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[secretkeeper()])
        .hand(0, &[island(), plains()])
        .hand(1, &[island(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let keeper = on_battlefield(&engine, p0, secretkeeper()).expect("Secretkeeper out");
    assert_eq!(hand_size(&engine, p0), 2);
    assert_eq!(hand_size(&engine, p1), 2);
    assert_eq!(pt(&engine, keeper), (2, 2));
    assert!(!keywords(&engine, keeper).contains(KeywordSet::FLYING));

    hand_to_graveyard(&mut engine, p1, plains());
    assert_eq!(hand_size(&engine, p0), 2);
    assert_eq!(hand_size(&engine, p1), 1);
    assert_eq!(pt(&engine, keeper), (4, 4));
    assert!(keywords(&engine, keeper).contains(KeywordSet::FLYING));

    hand_to_graveyard(&mut engine, p0, plains());
    assert_eq!(hand_size(&engine, p0), 1);
    assert_eq!(hand_size(&engine, p1), 1);
    assert_eq!(pt(&engine, keeper), (2, 2));
    assert!(!keywords(&engine, keeper).contains(KeywordSet::FLYING));
}
