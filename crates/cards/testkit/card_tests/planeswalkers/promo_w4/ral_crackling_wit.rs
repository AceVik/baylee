//! `crates/cards/sets/2024-q3/src/blb/ral_crackling_wit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ral_crackling_wit() -> CardIndex {
    card_index("3c970f43-17da-4187-a084-efd53b579067")
}

#[test]
fn ral_crackling_wit_otter_prowess_rummage_and_storm_emblem() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, island())
            .battlefield(0, &[ral_crackling_wit()])
            .hand(
                0,
                &[
                    sol_ring(),
                    sol_ring(),
                    counsel_of_the_soratami(),
                    counsel_of_the_soratami(),
                ],
            ),
    );
    let ral = on_battlefield(&e, p0, ral_crackling_wit()).expect("Ral");

    activate(&mut e, p0, ral_crackling_wit(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, ral, CounterKind::Loyalty), 5);
    let otter = tokens_of(&e, p0)[0];
    assert_eq!(pt(&e, otter), (1, 1));
    assert!(keywords(&e, otter).contains(KeywordSet::PROWESS));

    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, sol_ring());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, ral, CounterKind::Loyalty), 6);
    assert_eq!(pt(&e, otter), (2, 2));

    cross_turn(&mut e, p0, p1);
    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut e, p0, ral_crackling_wit(), 2);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (2, 2));
    let to_drop: Vec<ObjectId> = options
        .iter()
        .copied()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == island()))
        })
        .take(2)
        .collect();
    choose_objects(&mut e, p0, to_drop);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, ral, CounterKind::Loyalty), 3);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );

    set_loyalty(&mut e, p0, ral, 10);
    cross_turn(&mut e, p0, p1);
    let hand_before_ult = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut e, p0, ral_crackling_wit(), 3);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_ult + 3
    );

    float_all_mana(&mut e, p0, 6);
    cast_with_floating(&mut e, p0, sol_ring());
    pass_until(&mut e, stack_is_empty);
    let before_storm = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    cast_with_floating(&mut e, p0, counsel_of_the_soratami());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        before_storm + 3
    );
}
