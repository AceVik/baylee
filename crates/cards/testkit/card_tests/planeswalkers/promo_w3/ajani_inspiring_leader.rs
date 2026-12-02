//! `crates/cards/sets/2019/src/m20/ajani_inspiring_leader.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("15474e82-94b4-47e1-b91c-3deaf4dbffd6")
}

#[test]
fn ajani_inspiring_leader_plus_minus_and_ultimate() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::White, 6);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let ajani = on_battlefield(&engine, p0, card()).expect("Ajani enters");
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(counters_on(&engine, elf, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, elf), (3, 3));

    cross_into_the_next_own_main(&mut engine, p0);
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(ogre).expect("exiled ogre").zone,
        Zone::Exile
    );
    assert_eq!(engine.state().players[1].life, 22);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, ajani, 7);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    let kw = keywords(&engine, elf);
    assert!(kw.contains(KeywordSet::FLYING));
    assert!(kw.contains(KeywordSet::DOUBLE_STRIKE));
}
