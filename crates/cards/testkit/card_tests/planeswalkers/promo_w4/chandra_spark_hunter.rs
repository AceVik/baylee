//! `crates/cards/sets/2025-q1/src/dft/chandra_spark_hunter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn chandra_spark_hunter() -> CardIndex {
    card_index("30bb01c1-9253-4251-80e7-fb8236b3d858")
}

#[test]
fn chandra_spark_hunter_animates_vehicle_loot_and_emblem() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[chandra_spark_hunter(), sol_ring()])
            .hand(0, &[sol_ring()]),
    );
    let chandra = on_battlefield(&e, p0, chandra_spark_hunter()).expect("Chandra");
    let ring = on_battlefield(&e, p0, sol_ring()).expect("Sol Ring");

    activate(&mut e, p0, chandra_spark_hunter(), 2);
    pass_until(&mut e, stack_is_empty);
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 1);
    let vehicle = tokens[0];
    assert!(!types(&e, vehicle).contains(TypeSet::CREATURE));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![vehicle], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert!(types(&e, vehicle).contains(TypeSet::CREATURE));
    assert!(keywords(&e, vehicle).contains(KeywordSet::HASTE));
    assert_eq!(pt(&e, vehicle), (3, 2));

    cross_turn(&mut e, p0, p1);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut e, p0, chandra_spark_hunter(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(options.len(), 2);
    e.apply(p0, PlayerAction::ChooseMode(0)).unwrap();
    choose_objects(&mut e, p0, vec![ring]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(ring).expect("sacrificed").zone,
        Zone::Graveyard
    );
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );

    set_loyalty(&mut e, p0, chandra, 7);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![], vec![]);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, chandra_spark_hunter(), 3);
    pass_until(&mut e, stack_is_empty);
    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, sol_ring());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[1].life, 17);
}
