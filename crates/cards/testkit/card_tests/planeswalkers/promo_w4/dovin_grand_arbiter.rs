//! `crates/cards/sets/2019/src/rna/dovin_grand_arbiter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dovin_grand_arbiter() -> CardIndex {
    card_index("596237da-3d51-4052-a8ca-2218efc1afb3")
}

#[test]
fn dovin_grand_arbiter_combat_loyalty_thopter_and_top_ten_pick() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, island())
            .battlefield(0, &[dovin_grand_arbiter(), serra_angel(), gray_ogre()]),
    );
    let dovin = on_battlefield(&e, p0, dovin_grand_arbiter()).expect("Dovin");
    let angel = on_battlefield(&e, p0, serra_angel()).expect("Angel");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");

    activate(&mut e, p0, dovin_grand_arbiter(), 0);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, dovin, CounterKind::Loyalty), 4);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(angel, Defender::Player(p1)), (ogre, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        eng.state().turn.phase == Phase::SecondMain && stack_is_empty(eng)
    });
    assert_eq!(counters_on(&e, dovin, CounterKind::Loyalty), 6);

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, dovin_grand_arbiter(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[0].life, 21);
    assert_eq!(counters_on(&e, dovin, CounterKind::Loyalty), 5);
    let thopter = tokens_of(&e, p0)[0];
    assert_eq!(pt(&e, thopter), (1, 1));
    assert!(keywords(&e, thopter).contains(KeywordSet::FLYING));

    set_loyalty(&mut e, p0, dovin, 7);
    cross_turn(&mut e, p0, p1);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before = library_size(&e, p0);
    activate(&mut e, p0, dovin_grand_arbiter(), 2);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (3, 3));
    choose_objects(&mut e, p0, options[..3].to_vec());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 3
    );
    assert_eq!(library_size(&e, p0), lib_before - 3);
}
