//! Behavioral test for `cards/enchantments/mv_3/promise_of_bunrei.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn promise_of_bunrei() -> CardIndex {
    card_index("6158ab85-a929-472c-9618-8e76d2d4b228")
}

#[test]
fn promise_of_bunrei_sacrifices_self_to_create_four_spirits_when_your_creature_dies() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[promise_of_bunrei(), grizzly_bears(), mountain()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, lightning_bolt());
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

    assert!(in_graveyard(&engine, p0, promise_of_bunrei()).is_some());
    let spirits = tokens_of(&engine, p0);
    assert_eq!(spirits.len(), 4, "created four 1/1 Spirit tokens");
    for spirit in spirits {
        assert_eq!(pt(&engine, spirit), (1, 1));
    }
}

#[test]
fn promise_of_bunrei_creates_no_spirits_if_not_on_battlefield_when_trigger_resolves() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[promise_of_bunrei(), grizzly_bears()])
        .battlefield(1, &[forest(), forest(), mountain()])
        .hand(1, &[lightning_bolt(), naturalize()])
        .start();
    keep_mulligans(&mut engine);
    next_turn_main(&mut engine, p1);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let promise = on_battlefield(&engine, p0, promise_of_bunrei()).unwrap();

    // P1 Bolts Bears -> Promise trigger hits stack; P1 responds by destroying Promise.
    let p1_mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    tap_mana_where(&mut engine, p1, |id| id == p1_mtn);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == 1
            && on_stack(e, lightning_bolt()).is_none()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p1)
    });
    let forests = all_on_battlefield(&engine, p1, forest());
    for f in forests {
        engine
            .apply(p1, PlayerAction::ActivateManaAbility { source: f })
            .unwrap();
    }
    cast_with_floating(&mut engine, p1, naturalize());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![promise],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        tokens_of(&engine, p0).is_empty(),
        "If you do: Promise wasn't sacrificed so 0 tokens"
    );
}
