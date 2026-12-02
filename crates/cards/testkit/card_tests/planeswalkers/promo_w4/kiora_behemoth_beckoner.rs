//! `crates/cards/sets/2019/src/pwar/kiora_behemoth_beckoner.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn kiora_behemoth_beckoner() -> CardIndex {
    card_index("1efe485e-6874-4f4c-b981-e10f41670865")
}

#[test]
fn kiora_behemoth_beckoner_draws_on_power_four_and_untaps_permanent() {
    let (mut e, p0, _p1) = pw_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[kiora_behemoth_beckoner(), forest()])
            .hand(0, &[gray_ogre(), earth_elemental()]),
    );
    let kiora = on_battlefield(&e, p0, kiora_behemoth_beckoner()).expect("Kiora");
    let land = on_battlefield(&e, p0, forest()).expect("Forest");

    float_all_mana(&mut e, p0, 10);
    let hand_before_small = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    cast_with_floating(&mut e, p0, gray_ogre());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_small - 1
    );

    let hand_before_big = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    cast_with_floating(&mut e, p0, earth_elemental());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_big
    );

    e.apply(p0, PlayerAction::ActivateManaAbility { source: land })
        .unwrap();
    assert!(is_tapped(&e, land));
    activate(&mut e, p0, kiora_behemoth_beckoner(), 1);
    choose_targets(&mut e, p0, vec![land], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, kiora, CounterKind::Loyalty), 6);
    assert!(!is_tapped(&e, land));
}
