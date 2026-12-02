#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn garruk_relentless_transforms_and_veil_cursed_minus_one_requires_sacrifice_to_search() {
    let mut e = Duel::new(SEED, index::FOREST)
        .hand(0, &[index::HILL_GIANT, index::FOREST])
        .battlefield(0, &[index::GARRUK_RELENTLESS, index::LLANOWAR_ELVES])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let garruk = on_battlefield(&e, P0, index::GARRUK_RELENTLESS).unwrap();
    kit1::set_loyalty(&mut e, P0, garruk, 3);
    let p1_bears = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();
    let zero_fight = kit1::offered(&e, garruk)[0];
    kit1::activate_object(&mut e, P0, garruk, zero_fight);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![p1_bears],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit1::face_of(&e, garruk), 1, "transforms at <= 2 loyalty");

    // Next own main phase: -1 sacrifices Llanowar Elves -> searches creature card.
    kit1::set_loyalty(&mut e, P0, garruk, 2);
    kit1::walk_to_next_own_main(&mut e, P0);
    let giant = kit1::replace_library(&mut e, P0, &[index::HILL_GIANT, index::FOREST])[0];
    let elves = on_battlefield(&e, P0, index::LLANOWAR_ELVES).unwrap();
    let minus_one = kit1::offered(&e, garruk)[1];
    kit1::activate_object(&mut e, P0, garruk, minus_one);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    choose(&mut e, vec![elves]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    choose(&mut e, vec![giant]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, elves), Zone::Graveyard);
    assert_eq!(kit2::zone_of(&e, giant), Zone::Hand);

    // Without a creature to sacrifice, -1 resolves without searching library.
    kit1::walk_to_next_own_main(&mut e, P0);
    let seq_before = e.state().journal.last_seq();
    let hand_before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    let minus_one = kit1::offered(&e, garruk)[1];
    kit1::activate_object(&mut e, P0, garruk, minus_one);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P0)).len(),
        hand_before
    );
    assert!(
        !e.state().journal.entries()[seq_before as usize..]
            .iter()
            .any(|en| matches!(en.event, GameEvent::LibrarySearched { .. })),
        "must not search when no creature was sacrificed"
    );
}
