//! `Abzan Charm` — `{W}{B}{G}` modal instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn abzan_charm() -> CardIndex {
    card_index("4137a22c-f793-4e27-a9b2-72740a6e2121")
}

/// Oracle: "Choose one —
/// • Exile target creature with power 3 or greater.
/// • You draw two cards and you lose 2 life.
/// • Distribute two +1/+1 counters among one or two target creatures."
#[test]
fn abzan_charm_mode_zero_exiles_creature_with_power_three_or_greater() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[abzan_charm()])
        .battlefield(0, &[plains(), swamp(), forest()])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, abzan_charm());
    let mode0 = choose_cast_kind(&engine, CastModeKind::Mode(0));
    engine.apply(p0, PlayerAction::ChooseMode(mode0)).unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![giant]);
    assert!(!options.contains(&bears));

    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Exile);
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some());
}

#[test]
fn abzan_charm_mode_one_draws_two_and_loses_two_life() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[abzan_charm()])
        .battlefield(0, &[plains(), swamp(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    cast_from_hand(&mut engine, p0, abzan_charm());
    let mode1 = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine.apply(p0, PlayerAction::ChooseMode(mode1)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 18);
    assert_eq!(library_size(&engine, p0), lib_before - 2);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
}

#[test]
fn abzan_charm_mode_two_distributes_two_counters_among_one_or_two_creatures() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[abzan_charm(), abzan_charm()])
        .battlefield(
            0,
            &[
                plains(),
                swamp(),
                forest(),
                plains(),
                swamp(),
                forest(),
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let elves = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();

    // First cast: split 1 and 1 across Bears and Elves.
    let mana1: Vec<ObjectId> = [plains(), swamp(), forest()]
        .into_iter()
        .map(|land| on_battlefield(&engine, p0, land).unwrap())
        .collect();
    for id in &mana1 {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, abzan_charm());
    let mode2 = choose_cast_kind(&engine, CastModeKind::Mode(2));
    engine.apply(p0, PlayerAction::ChooseMode(mode2)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, elves],
                players: vec![],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
    assert_eq!(
        engine
            .state()
            .object(elves)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );

    // Second cast: put both counters on Bears alone.
    let mana2: Vec<ObjectId> = [plains(), swamp(), forest()]
        .into_iter()
        .map(|land| {
            engine
                .state()
                .zones
                .list(ZoneLocation::Battlefield)
                .iter()
                .copied()
                .find(|&id| {
                    !mana1.contains(&id)
                        && engine.state().object(id).is_some_and(|o| {
                            o.controller == p0 && o.card.is_some_and(|c| c.index == land)
                        })
                })
                .unwrap()
        })
        .collect();
    for id in mana2 {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, abzan_charm());
    let mode2 = choose_cast_kind(&engine, CastModeKind::Mode(2));
    engine.apply(p0, PlayerAction::ChooseMode(mode2)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (5, 5));
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        3
    );
}
