//! `crates/cards/sets/2019/src/rna/domri_city_smasher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn domri_city_smasher() -> CardIndex {
    card_index("d8fe9672-0ead-4f47-abd8-e1ee133c5c60")
}

#[test]
fn domri_city_smasher_pumps_burns_and_grants_counters_trample() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[domri_city_smasher(), gray_ogre()])
            .battlefield(1, &[gray_ogre()]),
    );
    let domri = on_battlefield(&e, p0, domri_city_smasher()).expect("Domri");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("own Ogre");
    let foe = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");

    activate(&mut e, p0, domri_city_smasher(), 0);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, domri, CounterKind::Loyalty), 6);
    assert_eq!(pt(&e, ogre), (3, 3));
    assert!(keywords(&e, ogre).contains(KeywordSet::HASTE));
    assert_eq!(pt(&e, foe), (2, 2));

    cross_turn(&mut e, p0, p1);
    assert_eq!(pt(&e, ogre), (2, 2));
    assert!(!keywords(&e, ogre).contains(KeywordSet::HASTE));

    activate(&mut e, p0, domri_city_smasher(), 1);
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, domri, CounterKind::Loyalty), 3);
    assert_eq!(e.state().players[1].life, 17);

    set_loyalty(&mut e, p0, domri, 8);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, domri_city_smasher(), 2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, ogre), (5, 5));
    assert!(keywords(&e, ogre).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, foe), (2, 2));
}
