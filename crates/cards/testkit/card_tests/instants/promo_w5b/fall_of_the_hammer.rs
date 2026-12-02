//! `Fall of the Hammer` — `{1}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fall_of_the_hammer() -> CardIndex {
    card_index("7e3fe8e4-e56a-4109-a314-96c44bbe7d22")
}

/// Oracle: "Target creature you control deals damage equal to its power to another target creature."
#[test]
fn fall_of_the_hammer_deals_one_way_power_damage_without_damaging_dealer() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[fall_of_the_hammer()])
        .battlefield(0, &[mountain(), mountain(), index::HILL_GIANT])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, fall_of_the_hammer());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected dealer target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![giant]);
    aim_at(&mut engine, p0, giant);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![opp_bears]);
    assert!(!options.contains(&giant));
    aim_at(&mut engine, p0, opp_bears);

    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p0, index::HILL_GIANT).is_some());
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 0);
}
