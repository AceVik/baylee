//! Shield of the Realm behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn shield_of_the_realm() -> CardIndex {
    card_index("d669ed30-efe9-4455-813a-c747b123333f")
}

fn grizzly_bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}

#[test]
fn shield_of_the_realm_prevents_2_damage_per_source_to_equipped_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                shield_of_the_realm(),
                grizzly_bears(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("P0 Bear on board");
    let opp_bear = on_battlefield(&engine, p1, grizzly_bears()).expect("P1 Bear on board");
    let lands = all_on_battlefield(&engine, p0, mountain());

    tap_mana_where(&mut engine, p0, |id| id == lands[0]);
    activate(&mut engine, p0, shield_of_the_realm(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: Vec::new(),
            },
        )
        .expect("equip Bear");
    pass_until(&mut engine, stack_is_empty);

    // Bolt deals 3 - 2 = 1 damage, so the 2/2 Bear survives.
    tap_mana_where(&mut engine, p0, |id| id == lands[1]);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: Vec::new(),
            },
        )
        .expect("bolt equipped Bear");
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert_eq!(engine.state().object(bear).unwrap().damage, 1);

    // Blocked by 2/2 Bear: Shield prevents all 2 combat damage from that source too.
    let _ = attack_and_collect_blocks(&mut engine, bear, p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_bear, bear)],
            },
        )
        .expect("block with P1 Bear");
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_none());
    assert_eq!(engine.state().object(bear).unwrap().damage, 1);
}
