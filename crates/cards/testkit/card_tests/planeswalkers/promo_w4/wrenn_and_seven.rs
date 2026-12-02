//! `crates/cards/sets/2021-q3/src/mid/wrenn_and_seven.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wrenn_and_seven() -> CardIndex {
    card_index("63a509ea-cedc-40e9-b4e8-0ff4fc356485")
}

#[test]
fn wrenn_and_seven_reveals_lands_ramps_makes_treefolk_and_reclaims() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[wrenn_and_seven(), forest()])
            .hand(0, &[forest(), gray_ogre(), sol_ring(), lightning_bolt()]),
    );
    let wrenn = on_battlefield(&e, p0, wrenn_and_seven()).expect("Wrenn");
    let gy_ogre = hand_to_graveyard(&mut e, p0, gray_ogre());
    let gy_ring = hand_to_graveyard(&mut e, p0, sol_ring());
    let gy_bolt = hand_to_graveyard(&mut e, p0, lightning_bolt());
    let hand_land = in_hand(&e, p0, forest()).expect("Forest");

    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut e, p0, wrenn_and_seven(), 0);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, wrenn, CounterKind::Loyalty), 6);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 4
    );

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, wrenn_and_seven(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![hand_land]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(hand_land).expect("land").zone,
        Zone::Battlefield
    );
    assert!(is_tapped(&e, hand_land));

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, wrenn_and_seven(), 2);
    pass_until(&mut e, stack_is_empty);
    let treefolk = tokens_of(&e, p0)[0];
    assert_eq!(pt(&e, treefolk), (2, 2));
    assert!(keywords(&e, treefolk).contains(KeywordSet::REACH));

    set_loyalty(&mut e, p0, wrenn, 8);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, wrenn_and_seven(), 3);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(gy_ogre).expect("Ogre").zone, Zone::Hand);
    assert_eq!(e.state().object(gy_ring).expect("Ring").zone, Zone::Hand);
    assert_eq!(
        e.state().object(gy_bolt).expect("Bolt").zone,
        Zone::Graveyard
    );
    assert!(e.state().zones.list(ZoneLocation::Hand(p0)).len() > 7);
    cross_turn(&mut e, p0, p1);
    assert!(e.state().zones.list(ZoneLocation::Hand(p0)).len() > 7);
}
