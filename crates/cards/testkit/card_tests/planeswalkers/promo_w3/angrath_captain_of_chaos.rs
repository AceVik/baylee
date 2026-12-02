//! `crates/cards/sets/2019/src/pwar/angrath_captain_of_chaos.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("de08f5d4-8868-4d0f-8c0e-d0d3a2105581")
}

#[test]
fn angrath_captain_of_chaos_grants_menace_and_amasses() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[gray_ogre()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Black, 2);
    float_mana(&mut engine, p0, ManaColor::Red, 2);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    assert!(keywords(&engine, ogre).contains(KeywordSet::MENACE));

    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let army = tokens[0];
    assert_eq!(counters_on(&engine, army, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, army), (2, 2));
    assert!(keywords(&engine, army).contains(KeywordSet::MENACE));

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 1);
    assert_eq!(counters_on(&engine, army, CounterKind::P1P1), 4);
}
