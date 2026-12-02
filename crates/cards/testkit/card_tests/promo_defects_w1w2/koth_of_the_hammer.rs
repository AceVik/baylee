#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn koth_of_the_hammer_plus_minus_two_and_emblem_work() {
    let mut e = prepared(
        &[],
        &[index::KOTH_OF_THE_HAMMER, index::MOUNTAIN, index::MOUNTAIN],
        &[],
    );
    let koth = on_battlefield(&e, P0, index::KOTH_OF_THE_HAMMER).unwrap();
    kit1::set_loyalty(&mut e, P0, koth, 5);
    let mountains = kit2::objects_of(&e, P0, index::MOUNTAIN);
    e.state.set_tapped(mountains[0], true);
    e.refresh_offer();
    // +1: untap target Mountain and animate as 4/4 red Elemental with haste.
    let plus_one = kit1::offered(&e, koth)[0];
    kit1::activate_object(&mut e, P0, koth, plus_one);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![mountains[0]],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert!(!is_tapped(&e, mountains[0]));
    assert_eq!(kit2::power_toughness(&e, mountains[0]), (4, 4));

    // -2: add R for each Mountain you control (+2 R).
    kit1::walk_to_next_own_main(&mut e, P0);
    let minus_two = kit1::offered(&e, koth)[1];
    let red_before = e.state().players[0].mana_pool.available(ManaColor::Red);
    kit1::activate_object(&mut e, P0, koth, minus_two);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().players[0].mana_pool.available(ManaColor::Red),
        red_before + 2
    );

    // -5: Mountains have "{T}: This land deals 1 damage to any target."
    kit1::set_loyalty(&mut e, P0, koth, 5);
    kit1::walk_to_next_own_main(&mut e, P0);
    let minus_five = kit1::offered(&e, koth)[2];
    kit1::activate_object(&mut e, P0, koth, minus_five);
    pass_until(&mut e, stack_is_empty);
    let ping = *kit1::offered(&e, mountains[1]).last().unwrap();
    kit1::activate_object(&mut e, P0, mountains[1], ping);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![P1],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::life(&e, P1), 19);
}
