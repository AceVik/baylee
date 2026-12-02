#[allow(clippy::wildcard_imports)]
use super::*;

fn lunar_avenger() -> CardIndex {
    card_index("ab42fb8b-c463-45db-b71d-ed847c9abf1f")
}

#[test]
fn lunar_avenger_sunbursts_and_spends_counters_for_haste_flying_and_first_strike() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                island(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[lunar_avenger()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, lunar_avenger());
    pass_until(&mut engine, stack_is_empty);

    let avenger = on_battlefield(&engine, p0, lunar_avenger()).unwrap();
    assert_eq!(counters_on(&engine, avenger, CounterKind::P1P1), 3);
    assert_eq!(pt(&engine, avenger), (5, 5));

    // Mode 2 = Haste (lets it attack same turn); Mode 0 = Flying (evades Gray Ogre).
    activate(&mut engine, p0, lunar_avenger(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let haste = choose_cast_kind(&engine, CastModeKind::Mode(2));
    engine.apply(p0, PlayerAction::ChooseMode(haste)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, avenger).contains(KeywordSet::HASTE));
    assert_eq!(pt(&engine, avenger), (4, 4));

    activate(&mut engine, p0, lunar_avenger(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let flying = choose_cast_kind(&engine, CastModeKind::Mode(0));
    engine.apply(p0, PlayerAction::ChooseMode(flying)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, avenger).contains(KeywordSet::HASTE.union(KeywordSet::FLYING)));
    assert_eq!(pt(&engine, avenger), (3, 3));

    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let blocks = attack_and_collect_blocks(&mut engine, avenger, p1);
    assert!(!legends_kit::may_block(&blocks, ogre, avenger));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 17);

    // Grants wear off at EOT; spend 3rd counter for Mode 1 = First Strike, leaving 0 counters.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(!keywords(&engine, avenger).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, avenger).contains(KeywordSet::HASTE));

    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, lunar_avenger(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let first = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine.apply(p0, PlayerAction::ChooseMode(first)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, avenger).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(counters_on(&engine, avenger, CounterKind::P1P1), 0);
    assert!(!ability_offered(&engine, avenger, 0));
}
