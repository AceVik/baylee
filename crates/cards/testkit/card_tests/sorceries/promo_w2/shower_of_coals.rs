//! `Shower of Coals` (`ODY`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn shower_of_coals() -> CardIndex {
    card_index("08261613-1af3-4bd7-9a4d-a366fd508d5f")
}

/// `Shower of Coals` deals 2 damage to each of up to three targets below
/// threshold (6 cards in graveyard) and 4 damage to each target at threshold
/// (7+ cards in graveyard).
#[test]
fn shower_of_coals_deals_two_below_threshold_and_four_at_threshold() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Below threshold (6 cards in graveyard): 2 damage each to P1, Bear (dies), Hunter (lives).
    let mut low = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 5])
        .battlefield(1, &[index::GRIZZLY_BEARS, fangren_hunter()])
        .hand(0, &[shower_of_coals()])
        .start();
    keep_mulligans(&mut low);
    reach_main_phase(&mut low, p0);

    seed_graveyard(&mut low, p0, 6);
    let bear = on_battlefield(&low, p1, index::GRIZZLY_BEARS).unwrap();
    let hunter = on_battlefield(&low, p1, fangren_hunter()).unwrap();

    cast_from_hand(&mut low, p0, shower_of_coals());
    let Pending::ChooseTargets { min, max, .. } = low.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", low.pending());
    };
    assert_eq!((min, max), (0, 3));
    low.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![bear, hunter],
            players: vec![p1],
        },
    )
    .unwrap();
    pass_until(&mut low, |e| at_rest(e, p0));

    assert_eq!(life_of(&low, p1), 18);
    assert_eq!(low.state().object(bear).unwrap().zone, Zone::Graveyard);
    assert_eq!(low.state().object(hunter).unwrap().zone, Zone::Battlefield);
    assert_eq!(low.state().object(hunter).unwrap().damage, 2);

    // At threshold (7 cards in graveyard): 4 damage each to P1 and 4/4 Fangren Hunter (dies).
    let mut high = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 5])
        .battlefield(1, &[fangren_hunter()])
        .hand(0, &[shower_of_coals()])
        .start();
    keep_mulligans(&mut high);
    reach_main_phase(&mut high, p0);

    seed_graveyard(&mut high, p0, 7);
    let hunter_hi = on_battlefield(&high, p1, fangren_hunter()).unwrap();

    cast_from_hand(&mut high, p0, shower_of_coals());
    high.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![hunter_hi],
            players: vec![p1],
        },
    )
    .unwrap();
    pass_until(&mut high, |e| at_rest(e, p0));

    assert_eq!(life_of(&high, p1), 16);
    assert_eq!(
        high.state().object(hunter_hi).unwrap().zone,
        Zone::Graveyard
    );
}
