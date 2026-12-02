#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn common_cause_buffs_nonartifact_creatures_only_when_all_share_a_color() {
    let mut e = Duel::new(SEED, index::PLAINS)
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(
            0,
            &[
                index::COMMON_CAUSE,
                index::SAVANNAH_LIONS,
                index::ORNITHOPTER,
            ],
        )
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let lions = on_battlefield(&e, P0, index::SAVANNAH_LIONS).unwrap();
    let thopter = on_battlefield(&e, P0, index::ORNITHOPTER).unwrap();
    // White Savannah Lions + colorless artifact Ornithopter -> all nonartifact creatures share white!
    assert_eq!(kit2::power_toughness(&e, lions), (4, 3));
    assert_eq!(kit2::power_toughness(&e, thopter), (0, 2));

    // Add opponent's green Grizzly Bears -> no color shared by all nonartifact creatures!
    let p1_bears = in_hand(&e, P1, index::GRIZZLY_BEARS).unwrap();
    e.dev_state_mut(P1)
        .unwrap()
        .move_object(
            p1_bears,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    kit1::let_the_engine_step(&mut e);
    assert_eq!(kit2::power_toughness(&e, lions), (2, 1));
    assert_eq!(kit2::power_toughness(&e, p1_bears), (2, 2));

    // Remove Grizzly Bears -> bonus returns.
    e.dev_state_mut(P1)
        .unwrap()
        .move_object(
            p1_bears,
            ZoneLocation::Graveyard(P1),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    kit1::let_the_engine_step(&mut e);
    assert_eq!(kit2::power_toughness(&e, lions), (4, 3));
}
