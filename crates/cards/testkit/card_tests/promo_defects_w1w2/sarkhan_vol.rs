#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn sarkhan_vol_plus_one_steal_minus_two_and_five_dragons_work() {
    let mut e = prepared(
        &[],
        &[index::SARKHAN_VOL, index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
    );
    let sarkhan = on_battlefield(&e, P0, index::SARKHAN_VOL).unwrap();
    kit1::set_loyalty(&mut e, P0, sarkhan, 6);
    let p0_bears = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    let p1_giant = on_battlefield(&e, P1, index::HILL_GIANT).unwrap();
    e.state.set_tapped(p1_giant, true);
    e.refresh_offer();

    // -2: steal + untap + haste until EOT.
    let minus_two = kit1::offered(&e, sarkhan)[1];
    kit1::activate_object(&mut e, P0, sarkhan, minus_two);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![p1_giant],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit1::controller_of(&e, p1_giant), P0);
    assert!(!is_tapped(&e, p1_giant));
    assert!(keywords(&e, p1_giant).contains(KeywordSet::HASTE));

    // Returns to P1 on next turn; test +1 buff/haste and -6 five Dragons.
    kit1::walk_to_next_own_main(&mut e, P0);
    assert_eq!(kit1::controller_of(&e, p1_giant), P1);
    let plus_one = kit1::offered(&e, sarkhan)[0];
    kit1::activate_object(&mut e, P0, sarkhan, plus_one);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::power_toughness(&e, p0_bears), (3, 3));
    assert!(keywords(&e, p0_bears).contains(KeywordSet::HASTE));

    kit1::set_loyalty(&mut e, P0, sarkhan, 6);
    kit1::walk_to_next_own_main(&mut e, P0);
    let minus_six = kit1::offered(&e, sarkhan)[2];
    kit1::activate_object(&mut e, P0, sarkhan, minus_six);
    pass_until(&mut e, stack_is_empty);
    let dragons: usize = e
        .state()
        .battlefield_seen()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == P0
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::DRAGON)
            })
        })
        .count();
    assert_eq!(dragons, 5);
}
