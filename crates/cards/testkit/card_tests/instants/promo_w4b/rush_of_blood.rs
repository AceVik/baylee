//! `Rush of Blood` — `{2}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rush_of_blood() -> CardIndex {
    card_index("f0bacbf1-3c35-436e-b0bf-10613b60b726")
}

/// Oracle: "Target creature gets +X/+0 until end of turn, where X is its power."
#[test]
fn rush_of_blood_doubles_positive_power_until_eot() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[rush_of_blood()])
        .battlefield(0, &[mountain(), mountain(), mountain(), index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    assert_eq!(pt(&engine, giant), (3, 3));

    cast_from_hand(&mut engine, p0, rush_of_blood());
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, giant), (6, 3));

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, giant), (3, 3));
}

#[test]
fn rush_of_blood_subtracts_when_targets_power_is_negative() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let turn_the_tide = card_index("2546db90-1f6e-43f7-a116-2fefe67d489d");
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[turn_the_tide, rush_of_blood()])
        .battlefield(0, &[island(), island(), mountain(), mountain(), mountain()])
        .battlefield(1, &[index::LLANOWAR_ELVES])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();

    let island_ids: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == island()))
        })
        .collect();
    for id in island_ids {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, turn_the_tide);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (-1, 1));

    let mtn_ids: Vec<ObjectId> = engine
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
    for id in mtn_ids {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, rush_of_blood());
    aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, elves), (-2, 1));
}
