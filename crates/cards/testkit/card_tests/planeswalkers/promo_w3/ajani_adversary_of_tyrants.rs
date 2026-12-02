//! crates/cards/sets/2018/src/m19/ajani_adversary_of_tyrants.rs, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("b25bea73-7444-4ee2-8022-611461506117")
}

#[test]
fn ajani_adversary_of_tyrants_plus_and_reanimate_work() {
    let (p0, _) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves(), gray_ogre()])
        .hand(0, &[card(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_elf = hand_to_graveyard(&mut engine, p0, llanowar_elves());
    float_mana(&mut engine, p0, ManaColor::White, 4);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let ajani = on_battlefield(&engine, p0, card()).expect("Ajani enters");
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 4);

    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[elf, ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 5);
    assert_eq!(pt(&engine, elf), (2, 2));
    assert_eq!(pt(&engine, ogre), (3, 3));

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[gy_elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 3);
    assert_eq!(
        engine.state().object(gy_elf).expect("returned elf").zone,
        Zone::Battlefield
    );
}

#[test]
fn ajani_adversary_of_tyrants_emblem_creates_three_lifelink_cats() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest()).battlefield(0, &[card()]).start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ajani = on_battlefield(&engine, p0, card()).expect("Ajani");
    add_loyalty(&mut engine, p0, ajani, 3);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 0);

    pass_until(&mut engine, |e| {
        e.state().turn.active == p0 && e.state().turn.step == Step::Cleanup
    });
    let cats = tokens_of(&engine, p0);
    assert_eq!(cats.len(), 3);
    for cat in cats {
        assert_eq!(pt(&engine, cat), (1, 1));
        assert!(keywords(&engine, cat).contains(KeywordSet::LIFELINK));
    }
}
