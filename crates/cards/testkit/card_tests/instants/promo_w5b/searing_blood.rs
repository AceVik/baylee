//! `Searing Blood` — `{R}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn searing_blood() -> CardIndex {
    card_index("902b82fd-bb18-4833-b427-af8c9751f870")
}

/// Oracle: "Searing Blood deals 2 damage to target creature. When that creature dies this turn, Searing Blood deals 3 damage to the creature's controller."
#[test]
fn searing_blood_shocks_controller_on_immediate_or_same_turn_death() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Immediate kill (2/2 Grizzly Bears): 3 damage to controller.
    let mut immediate = Duel::new(SEED, mountain())
        .hand(0, &[searing_blood()])
        .battlefield(0, &[mountain(), mountain()])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut immediate);
    reach_main_phase(&mut immediate, p0);

    let bears = on_battlefield(&immediate, p1, index::GRIZZLY_BEARS).unwrap();
    cast_from_hand(&mut immediate, p0, searing_blood());
    aim_at(&mut immediate, p0, bears);
    pass_until(&mut immediate, stack_is_empty);
    assert!(in_graveyard(&immediate, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(life_of(&immediate, p1), 17);

    // Delayed kill later the same turn (3/3 Hill Giant finished off with Lightning Bolt).
    let mut delayed = Duel::new(SEED, mountain())
        .hand(0, &[searing_blood(), lightning_bolt()])
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut delayed);
    reach_main_phase(&mut delayed, p0);

    let giant = on_battlefield(&delayed, p1, index::HILL_GIANT).unwrap();
    let mtns: Vec<ObjectId> = delayed
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            delayed.state().object(id).is_some_and(|o| {
                o.controller == p0 && o.card.is_some_and(|c| c.index == mountain())
            })
        })
        .collect();
    for id in &mtns[..2] {
        delayed
            .apply(p0, PlayerAction::ActivateManaAbility { source: *id })
            .unwrap();
    }
    cast_with_floating(&mut delayed, p0, searing_blood());
    aim_at(&mut delayed, p0, giant);
    pass_until(&mut delayed, stack_is_empty);
    assert_eq!(life_of(&delayed, p1), 20);
    assert_eq!(partials_w1b_kit::damage_on(&delayed, giant), 2);

    delayed
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtns[2] })
        .unwrap();
    cast_with_floating(&mut delayed, p0, lightning_bolt());
    aim_at(&mut delayed, p0, giant);
    pass_until(&mut delayed, stack_is_empty);
    assert!(in_graveyard(&delayed, p1, index::HILL_GIANT).is_some());
    assert_eq!(life_of(&delayed, p1), 17);
}

#[test]
fn searing_blood_does_not_damage_controller_when_creature_dies_next_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[searing_blood(), lightning_bolt()])
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let mtns: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0 && o.card.is_some_and(|c| c.index == mountain())
            })
        })
        .collect();
    for id in &mtns[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, searing_blood());
    aim_at(&mut engine, p0, giant);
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
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::HILL_GIANT).is_some());
    assert_eq!(life_of(&engine, p1), 20);
}
