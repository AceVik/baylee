//! `cards/sets/2014/src/ktk/sarkhan_the_dragonspeaker.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn sarkhan_the_dragonspeaker() -> CardIndex {
    card_index("80c26f58-04b0-4db0-b84e-9b136609abe0")
}

#[test]
fn sarkhan_the_dragonspeaker_becomes_nonwalker_dragon_burns_and_emblems() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_250, forest())
        .battlefield(0, &[sarkhan_the_dragonspeaker()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sarkhan =
        on_battlefield(&engine, p0, sarkhan_the_dragonspeaker()).expect("Sarkhan deployed");

    // +1 turns Sarkhan into a legendary 4/4 red Dragon creature (no longer a planeswalker).
    activate(&mut engine, p0, sarkhan_the_dragonspeaker(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, sarkhan, CounterKind::Loyalty), 5);
    assert_eq!(pt(&engine, sarkhan), (4, 4));
    let kw = keywords(&engine, sarkhan);
    assert!(kw.contains(KeywordSet::FLYING));
    assert!(kw.contains(KeywordSet::INDESTRUCTIBLE));
    assert!(kw.contains(KeywordSet::HASTE));
    let chars = engine.state().object(sarkhan).unwrap().characteristics();
    assert!(chars.types.contains(TypeSet::CREATURE));
    assert!(!chars.types.contains(TypeSet::PLANESWALKER));
    assert!(chars.supertypes.contains(SupertypeSet::LEGENDARY));
    assert!(chars.colors.contains(baylee_core::color::Color::Red));
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::DRAGON)
    );

    // Damage while not a planeswalker does not remove loyalty counters.
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![sarkhan],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, sarkhan, CounterKind::Loyalty), 5);

    reach_their_main_phase(&mut engine, p1);
    assert!(types(&engine, sarkhan).contains(TypeSet::PLANESWALKER));
    assert!(!types(&engine, sarkhan).contains(TypeSet::CREATURE));

    // -3 deals 4 damage to target creature.
    cross_into_the_next_own_main(&mut engine, p0);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("angel still out");
    activate(&mut engine, p0, sarkhan_the_dragonspeaker(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, serra_angel()).is_some());

    // -6 emblem discards hand at end step and draws 2 extra cards at draw step.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, sarkhan, 4);
    activate(&mut engine, p0, sarkhan_the_dragonspeaker(), 2);
    pass_until(&mut engine, stack_is_empty);

    reach_their_main_phase(&mut engine, p1);
    assert!(engine.state().zones.list(ZoneLocation::Hand(p0)).is_empty());

    let lib_before = library_size(&engine, p0);
    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(library_size(&engine, p0), lib_before - 3);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 3);
}
