//! `cards/sets/2007/src/lrw/ajani_goldmane.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn ajani_goldmane() -> CardIndex {
    card_index("dfb5f660-fd8b-4b7b-934c-6a71cd182f15")
}

#[test]
fn ajani_goldmane_gains_life_pumps_team_and_makes_life_scaled_avatar() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_010, forest())
        .battlefield(0, &[ajani_goldmane(), llanowar_elves()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ajani = on_battlefield(&engine, p0, ajani_goldmane()).expect("Ajani deployed");
    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("elves deployed");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");

    // +1 gains 2 life.
    activate(&mut engine, p0, ajani_goldmane(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 5);
    assert_eq!(engine.state().players[0].life, 22);

    // -1 puts a +1/+1 counter on each creature you control and grants vigilance until EOT.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, ajani_goldmane(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 4);
    assert_eq!(pt(&engine, elves), (2, 2));
    assert!(keywords(&engine, elves).contains(KeywordSet::VIGILANCE));
    assert_eq!(pt(&engine, ogre), (2, 2));

    reach_their_main_phase(&mut engine, p1);
    assert!(!keywords(&engine, elves).contains(KeywordSet::VIGILANCE));

    // -6 creates an Avatar token whose P/T tracks your life total dynamically.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, ajani, 2);
    activate(&mut engine, p0, ajani_goldmane(), 2);
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let avatar = tokens[0];
    let chars = engine.state().object(avatar).unwrap().characteristics();
    assert!(chars.colors.contains(baylee_core::color::Color::White));
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::AVATAR)
    );
    assert_eq!(pt(&engine, avatar), (22, 22));

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 19);
    assert_eq!(pt(&engine, avatar), (19, 19));
}
