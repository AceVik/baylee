#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn proteus_staff_puts_bottom_into_owners_library_and_controller_reveals_and_arranges() {
    let mut e = Duel::new(SEED, index::SWAMP)
        .hand(
            1,
            &[
                index::PLAINS,
                index::ISLAND,
                index::GRIZZLY_BEARS,
                index::SWAMP,
            ],
        )
        .battlefield(0, &[index::PROTEUS_STAFF])
        .battlefield(1, &[index::SAVANNAH_LIONS])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit2::float(&mut e, P0, ManaColor::Blue, 5);
    let lions = on_battlefield(&e, P1, index::SAVANNAH_LIONS).unwrap();
    let bears = kit1::replace_library(
        &mut e,
        P1,
        &[
            index::PLAINS,
            index::ISLAND,
            index::GRIZZLY_BEARS,
            index::SWAMP,
        ],
    )[2];
    e.refresh_offer();
    let staff = on_battlefield(&e, P0, index::PROTEUS_STAFF).unwrap();
    let idx = kit1::offered(&e, staff)[0];
    kit1::activate_object(&mut e, P0, staff, idx);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![lions],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { player, cards, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, P1, "target's controller arranges bottom cards");
    let bottom_count = cards.len();
    e.apply(player, PlayerAction::Arrange { piles: vec![cards] })
        .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(kit1::controller_of(&e, bears), P1);
    assert_eq!(kit2::zone_of(&e, lions), Zone::Library);
    assert_eq!(
        kit1::library_of(&e, P1).get(bottom_count).copied(),
        Some(lions)
    );
}

#[test]
fn proteus_staff_stolen_creature_goes_to_owners_library_while_controller_reveals() {
    let mut e = Duel::new(SEED, index::SWAMP)
        .hand(1, &[index::FOREST, index::SWAMP, index::HILL_GIANT])
        .battlefield(0, &[index::PROTEUS_STAFF, index::SAVANNAH_LIONS])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit2::float(&mut e, P0, ManaColor::Blue, 5);
    let stolen = on_battlefield(&e, P0, index::SAVANNAH_LIONS).unwrap();
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(stolen)
        .unwrap()
        .set_controller(P1);
    let p1_top = kit1::replace_library(
        &mut e,
        P1,
        &[index::FOREST, index::SWAMP, index::HILL_GIANT],
    )[2];
    e.refresh_offer();
    let p0_lib_before = kit1::library_of(&e, P0).len();
    let staff = on_battlefield(&e, P0, index::PROTEUS_STAFF).unwrap();
    let idx = kit1::offered(&e, staff)[0];
    kit1::activate_object(&mut e, P0, staff, idx);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![stolen],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { player, cards, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(player, P1);
    e.apply(player, PlayerAction::Arrange { piles: vec![cards] })
        .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit1::library_of(&e, P0).len(), p0_lib_before + 1);
    assert_eq!(kit1::library_of(&e, P0).first().copied(), Some(stolen));
    assert_eq!(kit2::zone_of(&e, p1_top), Zone::Battlefield);
}
