//! `cards/sets/2007/src/lrw/garruk_wildspeaker.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn garruk_wildspeaker() -> CardIndex {
    card_index("186b4def-4fff-4a2b-bcbf-5318b0ac5fa9")
}

#[test]
fn garruk_wildspeaker_untaps_two_lands_makes_beast_and_overruns() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_120, forest())
        .battlefield(0, &[garruk_wildspeaker(), forest(), forest()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let garruk = on_battlefield(&engine, p0, garruk_wildspeaker()).expect("Garruk deployed");
    let forests = all_on_battlefield(&engine, p0, forest());
    let (f0, f1) = (forests[0], forests[1]);
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");

    tap_all_mana(&mut engine, p0);
    assert!(is_tapped(&engine, f0) && is_tapped(&engine, f1));

    // +1 untaps two target lands.
    activate(&mut engine, p0, garruk_wildspeaker(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![f0, f1],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, garruk, CounterKind::Loyalty), 4);
    assert!(!is_tapped(&engine, f0) && !is_tapped(&engine, f1));

    // -1 creates a 3/3 green Beast creature token.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, garruk_wildspeaker(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, garruk, CounterKind::Loyalty), 3);
    let beast = tokens_of(&engine, p0)[0];
    assert_eq!(pt(&engine, beast), (3, 3));

    // -4 gives creatures you control +3/+3 and trample until end of turn.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, garruk, 2);
    activate(&mut engine, p0, garruk_wildspeaker(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, beast), (6, 6));
    assert!(keywords(&engine, beast).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&engine, opp_ogre), (2, 2));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, beast), (3, 3));
    assert!(!keywords(&engine, beast).contains(KeywordSet::TRAMPLE));
}
