//! `cards/sets/2014/src/ktk/sorin_solemn_visitor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn sorin_solemn_visitor() -> CardIndex {
    card_index("1f1f1ae7-dd00-4825-832e-3a049cf8ce73")
}

#[test]
fn sorin_solemn_visitor_pumps_with_lifelink_makes_vampire_and_emblem_forces_sac() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_280, forest())
        .battlefield(0, &[sorin_solemn_visitor(), llanowar_elves()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sorin = on_battlefield(&engine, p0, sorin_solemn_visitor()).expect("Sorin deployed");
    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("elves deployed");

    // +1 grants creatures you control +1/+0 and lifelink until your next turn.
    activate(&mut engine, p0, sorin_solemn_visitor(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, sorin, CounterKind::Loyalty), 5);
    assert_eq!(pt(&engine, elves), (2, 1));
    assert!(keywords(&engine, elves).contains(KeywordSet::LIFELINK));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, elves), (2, 1));
    assert!(keywords(&engine, elves).contains(KeywordSet::LIFELINK));

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, elves), (1, 1));
    assert!(!keywords(&engine, elves).contains(KeywordSet::LIFELINK));

    // -2 creates a 2/2 black Vampire creature token with flying.
    activate(&mut engine, p0, sorin_solemn_visitor(), 1);
    pass_until(&mut engine, stack_is_empty);
    let vamp = tokens_of(&engine, p0)[0];
    assert_eq!(pt(&engine, vamp), (2, 2));
    assert!(keywords(&engine, vamp).contains(KeywordSet::FLYING));
    let v_chars = engine.state().object(vamp).unwrap().characteristics();
    assert!(v_chars.colors.contains(baylee_core::color::Color::Black));
    assert!(
        v_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::VAMPIRE)
    );

    // -6 emblem makes each opponent sacrifice a creature at beginning of their upkeep.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, sorin, 3);
    activate(&mut engine, p0, sorin_solemn_visitor(), 2);
    pass_until(&mut engine, stack_is_empty);

    for _ in 0..80 {
        if engine.state().turn.active == p1 && matches!(engine.state().turn.phase, Phase::FirstMain)
        {
            break;
        }
        let (player, action) = answer_one(&engine).expect("advance to p1 main");
        engine.apply(player, action).unwrap();
    }
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
}
