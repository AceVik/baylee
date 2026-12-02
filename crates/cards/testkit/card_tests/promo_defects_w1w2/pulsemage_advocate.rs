#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn pulsemage_advocate_returns_three_from_one_opponents_graveyard_and_reanimates_yours() {
    let mut e = Duel::table(SEED, index::PLAINS, 3)
        .battlefield(0, &[index::PULSEMAGE_ADVOCATE])
        .hand(0, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let p2 = PlayerId::new(2);
    seed_graveyard(&mut e, P1, 2);
    seed_graveyard(&mut e, p2, 1);
    let own_giant = hand_to_graveyard(&mut e, P0, index::HILL_GIANT);
    e.refresh_offer();
    let adv = on_battlefield(&e, P0, index::PULSEMAGE_ADVOCATE).unwrap();
    assert!(
        kit1::offered(&e, adv).is_empty(),
        "must not span two different opponents' graveyards"
    );

    seed_graveyard(&mut e, P1, 1);
    let p1_gy = kit1::graveyard_of(&e, P1);
    assert_eq!(p1_gy.len(), 3);
    let idx = kit1::offered(&e, adv)[0];
    kit1::activate_object(&mut e, P0, adv, idx);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: p1_gy.clone(),
            players: vec![],
        },
    )
    .unwrap();
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![own_giant],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, own_giant), Zone::Battlefield);
    for c in p1_gy {
        assert_eq!(kit2::zone_of(&e, c), Zone::Hand);
    }
}
