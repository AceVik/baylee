#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn nullmage_advocate_requires_two_cards_in_one_opponents_graveyard_and_destroys_artifact_or_enchantment()
 {
    let mut e = Duel::table(SEED, index::FOREST, 3)
        .battlefield(0, &[index::NULLMAGE_ADVOCATE])
        .battlefield(1, &[index::CRAWLSPACE])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let p2 = PlayerId::new(2);
    seed_graveyard(&mut e, P1, 1);
    seed_graveyard(&mut e, p2, 1);
    let adv = on_battlefield(&e, P0, index::NULLMAGE_ADVOCATE).unwrap();
    assert!(
        kit1::offered(&e, adv).is_empty(),
        "1 card in P1 GY + 1 in P2 GY must not satisfy 'an opponent's graveyard'"
    );

    seed_graveyard(&mut e, P1, 1);
    let p1_gy = kit1::graveyard_of(&e, P1);
    assert_eq!(p1_gy.len(), 2);
    let crawlspace = on_battlefield(&e, P1, index::CRAWLSPACE).unwrap();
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
            objects: vec![crawlspace],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, crawlspace), Zone::Graveyard);
    for c in p1_gy {
        assert_eq!(kit2::zone_of(&e, c), Zone::Hand);
    }
}
