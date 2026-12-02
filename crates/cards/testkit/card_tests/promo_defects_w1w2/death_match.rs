#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn death_match_lets_entering_creatures_controller_shrink_any_creature() {
    let mut e = Duel::new(SEED, index::PLAINS)
        .battlefield(0, &[index::DEATH_MATCH, index::GRIZZLY_BEARS])
        .hand(1, &[index::SAVANNAH_LIONS])
        .battlefield(1, &[index::PLAINS])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);
    let p0_bears = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    cast_from_hand(&mut e, P1, index::SAVANNAH_LIONS);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, P1, "entering creature's controller chooses target");
    e.apply(
        player,
        PlayerAction::ChooseTargets {
            objects: vec![p0_bears],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, P1, "entering creature's controller decides may");
    e.apply(player, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, p0_bears), Zone::Graveyard);
}

#[test]
fn death_match_decline_leaves_target_unchanged() {
    let mut e = Duel::new(SEED, index::PLAINS)
        .battlefield(0, &[index::DEATH_MATCH, index::GRIZZLY_BEARS])
        .hand(1, &[index::SAVANNAH_LIONS])
        .battlefield(1, &[index::PLAINS])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);
    let p0_bears = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    cast_from_hand(&mut e, P1, index::SAVANNAH_LIONS);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    e.apply(
        P1,
        PlayerAction::ChooseTargets {
            objects: vec![p0_bears],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    e.apply(P1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, p0_bears), Zone::Battlefield);
    assert_eq!(kit2::power_toughness(&e, p0_bears), (2, 2));
}
