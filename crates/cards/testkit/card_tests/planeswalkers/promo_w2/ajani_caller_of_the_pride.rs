//! `cards/sets/2012/src/m13/ajani_caller_of_the_pride.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn ajani_caller_of_the_pride() -> CardIndex {
    card_index("1d5ff280-7f4d-4801-aefd-9b6e6b1f2818")
}

#[test]
fn ajani_caller_of_the_pride_adds_counter_grants_keywords_and_makes_cats() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_000, forest())
        .life(0, 4)
        .battlefield(0, &[ajani_caller_of_the_pride(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ajani = on_battlefield(&engine, p0, ajani_caller_of_the_pride()).expect("Ajani deployed");
    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("elves deployed");
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 4);

    // +1 puts a +1/+1 counter on target creature.
    activate(&mut engine, p0, ajani_caller_of_the_pride(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 5);
    assert_eq!(counters_on(&engine, elves, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, elves), (2, 2));

    // -3 grants flying and double strike until end of turn.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, ajani_caller_of_the_pride(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 2);
    assert!(keywords(&engine, elves).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, elves).contains(KeywordSet::DOUBLE_STRIKE));

    reach_their_main_phase(&mut engine, p1);
    assert!(!keywords(&engine, elves).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, elves).contains(KeywordSet::DOUBLE_STRIKE));

    // -8 creates X 2/2 white Cat tokens where X is your life total (4).
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, ajani, 6);
    activate(&mut engine, p0, ajani_caller_of_the_pride(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, ajani_caller_of_the_pride()).is_some());

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 4);
    let cat_chars = engine.state().object(tokens[0]).unwrap().characteristics();
    assert_eq!(pt(&engine, tokens[0]), (2, 2));
    assert!(cat_chars.colors.contains(baylee_core::color::Color::White));
    assert!(
        cat_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::CAT)
    );
}
