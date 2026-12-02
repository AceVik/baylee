#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn spurnmage_advocate_enforces_single_opponents_graveyard_and_destroys_attacker() {
    let mut e = Duel::table(SEED, index::PLAINS, 3)
        .battlefield(0, &[index::SPURNMAGE_ADVOCATE])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);
    let p2 = PlayerId::new(2);
    seed_graveyard(&mut e, P1, 1);
    seed_graveyard(&mut e, p2, 1);
    let bears = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bears, Defender::Player(P0))],
        },
    )
    .unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    let adv = on_battlefield(&e, P0, index::SPURNMAGE_ADVOCATE).unwrap();
    assert!(
        kit1::offered(&e, adv).is_empty(),
        "must not split two targets across two opponents' graveyards"
    );

    seed_graveyard(&mut e, P1, 1);
    let p1_gy = kit1::graveyard_of(&e, P1);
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
            objects: vec![bears],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, bears), Zone::Graveyard);
    for c in p1_gy {
        assert_eq!(kit2::zone_of(&e, c), Zone::Hand);
    }
}
