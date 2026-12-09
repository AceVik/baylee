//! `cards/sets/2006/src/tsp/quilled_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn quilled_sliver() -> CardIndex {
    card_index("beb39342-5272-41a4-a470-9f2bf0cd0f92")
}

#[test]
fn quilled_sliver_grants_ping_targeting_attacking_or_blocking_creatures() {
    let mut e = lk::game(
        SEED,
        &[quilled_sliver(), index::METALLIC_SLIVER],
        &[llanowar_elves(), grizzly_bears()],
        &[],
        &[],
    );
    let metal = lk::obj(&e, lk::P0, index::METALLIC_SLIVER);
    let p1_elf = lk::obj(&e, lk::P1, llanowar_elves());
    let p1_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Outside combat, no attacking/blocking creature -> granted ability cannot activate/target.
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[p1_elf]);
    lk::block(&mut e, &[]);
    // Declare blockers window ends; P0 gets priority during DeclareBlockers/before combat damage.
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        unreachable!()
    };
    let (_, ab_idx) = legal
        .abilities
        .iter()
        .copied()
        .find(|&(id, _)| id == metal)
        .expect("Metallic Sliver received granted tap ping");
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: metal,
            ability_index: ab_idx,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&p1_elf));
    assert!(!options.contains(&p1_bear), "non-combat creature invalid");
    lk::aim(&mut e, &[p1_elf], &[]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, llanowar_elves()).is_some());
    assert_eq!(lk::life(&e, lk::P0), 20);
}
