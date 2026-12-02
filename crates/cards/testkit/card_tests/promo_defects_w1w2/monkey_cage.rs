#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn monkey_cage_sacrifices_unconditionally_and_still_makes_apes_if_removed_first() {
    let mut e = prepared(&[index::HILL_GIANT], &[index::MONKEY_CAGE], &[]);
    let cage = on_battlefield(&e, P0, index::MONKEY_CAGE).unwrap();
    cast_from_hand(&mut e, P0, index::HILL_GIANT);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, cage), Zone::Graveyard);
    let apes: usize = e
        .state()
        .battlefield_seen()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == P0
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::MONKEY)
            })
        })
        .count();
    assert_eq!(apes, 4, "Hill Giant has mana value 4 -> 4 Apes");

    // Not "if you do": shattering Monkey Cage in response still produces Apes!
    let mut e2 = prepared(
        &[index::GRIZZLY_BEARS, index::SHATTER],
        &[index::MONKEY_CAGE],
        &[],
    );
    let cage2 = on_battlefield(&e2, P0, index::MONKEY_CAGE).unwrap();
    cast_from_hand(&mut e2, P0, index::GRIZZLY_BEARS);
    pass_until(&mut e2, |e| {
        stack_is_empty(e) || on_battlefield(e, P0, index::GRIZZLY_BEARS).is_some()
    });
    assert!(!stack_is_empty(&e2), "Monkey Cage trigger is on the stack");
    cast_from_hand(&mut e2, P0, index::SHATTER);
    e2.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![cage2],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e2, stack_is_empty);
    let apes2: usize = e2
        .state()
        .battlefield_seen()
        .filter(|id| {
            e2.state().object(*id).is_some_and(|o| {
                o.controller == P0
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::MONKEY)
            })
        })
        .count();
    assert_eq!(apes2, 2, "unconditional trigger still creates 2 Apes");
}
