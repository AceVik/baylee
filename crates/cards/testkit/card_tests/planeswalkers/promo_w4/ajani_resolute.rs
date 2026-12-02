//! `crates/cards/sets/2026-q4/src/fra/ajani_resolute.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ajani_resolute() -> CardIndex {
    card_index("0d60c095-4c6c-4618-8ef3-508f3d454efa")
}

#[test]
fn ajani_resolute_lifegain_loyalty_pridemate_and_emblem() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[ajani_resolute(), gray_ogre()])
            .battlefield(1, &[gray_ogre()]),
    );
    let ajani = on_battlefield(&e, p0, ajani_resolute()).expect("Ajani");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("own Ogre");
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    assert_eq!(counters_on(&e, ajani, CounterKind::Loyalty), 2);

    activate(&mut e, p0, ajani_resolute(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[0].life, 21);
    assert_eq!(counters_on(&e, ajani, CounterKind::Loyalty), 3);

    cross_turn(&mut e, p0, p1);
    set_loyalty(&mut e, p0, ajani, 5);
    activate(&mut e, p0, ajani_resolute(), 2);
    pass_until(&mut e, stack_is_empty);
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 1);
    let pridemate = tokens[0];
    assert_eq!(pt(&e, pridemate), (2, 2));
    let chars = e
        .state()
        .object(pridemate)
        .expect("Pridemate")
        .characteristics();
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::CAT)
    );
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::SOLDIER)
    );

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, ajani_resolute(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[0].life, 22);
    assert_eq!(counters_on(&e, ajani, CounterKind::Loyalty), 2);
    assert_eq!(counters_on(&e, pridemate, CounterKind::P1P1), 1);

    set_loyalty(&mut e, p0, ajani, 10);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, ajani_resolute(), 3);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, ogre), (4, 4));
    assert_eq!(pt(&e, pridemate), (5, 5));
    assert_eq!(pt(&e, foe_ogre), (2, 2));
}
