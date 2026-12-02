//! Tests for `Fists of the Demigod` (`0e6f9fc3-5cc7-42cc-ae83-9be875a1579f`).
use super::*;

fn fists_of_the_demigod() -> CardIndex {
    card_index("0e6f9fc3-5cc7-42cc-ae83-9be875a1579f")
}

#[test]
fn fists_of_the_demigod_checks_black_red_and_both() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(524, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                swamp(),
                swamp(),
                sol_ring(),
                dauthi_marauder(),
                gray_ogre(),
                ashenmoor_gouger(),
            ],
        )
        .battlefield(1, &[earth_elemental()])
        .hand(
            0,
            &[
                fists_of_the_demigod(),
                fists_of_the_demigod(),
                fists_of_the_demigod(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let black_only = on_battlefield(&engine, p0, dauthi_marauder()).unwrap();
    let red_only = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let both = on_battlefield(&engine, p0, ashenmoor_gouger()).unwrap();
    let blocker = on_battlefield(&engine, p1, earth_elemental()).unwrap();

    w5_cast_aura(&mut engine, p0, fists_of_the_demigod(), black_only);
    assert_eq!(pt(&engine, black_only), (4, 2));
    assert!(keywords(&engine, black_only).contains(KeywordSet::WITHER));
    assert!(!keywords(&engine, black_only).contains(KeywordSet::FIRST_STRIKE));

    w5_cast_aura(&mut engine, p0, fists_of_the_demigod(), red_only);
    assert_eq!(pt(&engine, red_only), (3, 3));
    assert!(keywords(&engine, red_only).contains(KeywordSet::FIRST_STRIKE));
    assert!(!keywords(&engine, red_only).contains(KeywordSet::WITHER));

    w5_cast_aura(&mut engine, p0, fists_of_the_demigod(), both);
    assert_eq!(pt(&engine, both), (6, 6));
    assert!(keywords(&engine, both).contains(KeywordSet::WITHER));
    assert!(keywords(&engine, both).contains(KeywordSet::FIRST_STRIKE));

    attack_with_all(&mut engine, &[both], p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(blocker, both)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, ashenmoor_gouger()).is_some());
    assert!(in_graveyard(&engine, p1, earth_elemental()).is_some());
}
