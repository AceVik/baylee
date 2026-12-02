//! `Virulent Wound` — `{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn virulent_wound() -> CardIndex {
    card_index("6a555c10-4dc2-455d-87b4-c7fdbf3d29a6")
}

/// Oracle: "Put a -1/-1 counter on target creature. When that creature dies this turn, its controller gets a poison counter."
#[test]
fn virulent_wound_kills_one_toughness_creature_and_poisons_its_controller() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[virulent_wound()])
        .battlefield(0, &[swamp()])
        .battlefield(1, &[index::LLANOWAR_ELVES])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();
    cast_from_hand(&mut engine, p0, virulent_wound());
    aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::LLANOWAR_ELVES).is_some());
    assert_eq!(engine.state().players[1].poison, 1);
    assert_eq!(engine.state().players[0].poison, 0);
}

#[test]
fn virulent_wound_poisons_if_marked_creature_dies_later_the_same_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[virulent_wound(), lightning_bolt()])
        .battlefield(0, &[swamp(), mountain()])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let sw = on_battlefield(&engine, p0, swamp()).unwrap();
    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();

    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: sw })
        .unwrap();
    cast_with_floating(&mut engine, p0, virulent_wound());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (1, 1));
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::M1M1),
        1
    );
    assert_eq!(engine.state().players[1].poison, 0);

    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(engine.state().players[1].poison, 1);
}

#[test]
fn virulent_wound_does_not_poison_when_marked_creature_dies_on_a_later_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[virulent_wound(), lightning_bolt()])
        .battlefield(0, &[swamp(), mountain()])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let sw = on_battlefield(&engine, p0, swamp()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: sw })
        .unwrap();
    cast_with_floating(&mut engine, p0, virulent_wound());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    reach_their_main_phase(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(engine.state().players[1].poison, 0);
}
