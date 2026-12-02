#[allow(clippy::wildcard_imports)]
use super::*;

fn sprite_noble() -> CardIndex {
    card_index("bf3e3004-4133-4542-9ee3-2fb98e759ffa")
}

#[test]
fn sprite_noble_pumps_other_your_flyers_statically_and_on_tap() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[sprite_noble(), storm_crow(), grizzly_bears()])
        .battlefield(1, &[wind_drake()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let noble = on_battlefield(&engine, p0, sprite_noble()).expect("Sprite Noble out");
    let crow = on_battlefield(&engine, p0, storm_crow()).expect("Storm Crow out");
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");
    assert!(keywords(&engine, noble).contains(KeywordSet::FLYING));
    assert_eq!(pt(&engine, noble), (2, 2));
    assert_eq!(pt(&engine, crow), (1, 3));
    assert_eq!(pt(&engine, bear), (2, 2));
    assert_eq!(pt(&engine, drake), (2, 2));

    activate(&mut engine, p0, sprite_noble(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, noble));
    assert_eq!(pt(&engine, noble), (2, 2));
    assert_eq!(pt(&engine, crow), (2, 3));
    assert_eq!(pt(&engine, bear), (2, 2));
    assert_eq!(pt(&engine, drake), (2, 2));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, crow), (1, 3));
}
