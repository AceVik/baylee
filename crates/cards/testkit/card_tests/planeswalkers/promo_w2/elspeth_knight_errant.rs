//! `cards/sets/2008/src/ala/elspeth_knight_errant.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn elspeth_knight_errant() -> CardIndex {
    card_index("eab0d8b9-c66f-402f-b259-f46f15cefd78")
}

#[test]
fn elspeth_knight_errant_makes_soldier_pumps_with_flying_and_grants_indestructible_emblem() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_060, forest())
        .battlefield(
            0,
            &[
                elspeth_knight_errant(),
                forest(),
                sol_ring(),
                knighthood(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elspeth = on_battlefield(&engine, p0, elspeth_knight_errant()).expect("Elspeth deployed");
    let land = on_battlefield(&engine, p0, forest()).expect("land");
    let artifact = on_battlefield(&engine, p0, sol_ring()).expect("artifact");
    let enchantment = on_battlefield(&engine, p0, knighthood()).expect("enchantment");
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("opponent creature");

    // +1 (first): create a 1/1 white Soldier token.
    activate(&mut engine, p0, elspeth_knight_errant(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elspeth, CounterKind::Loyalty), 5);
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let soldier = tokens[0];
    assert_eq!(pt(&engine, soldier), (1, 1));
    let s_chars = engine.state().object(soldier).unwrap().characteristics();
    assert!(s_chars.colors.contains(baylee_core::color::Color::White));
    assert!(
        s_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::SOLDIER)
    );

    // +1 (second): target creature gets +3/+3 and flying until EOT.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, elspeth_knight_errant(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![soldier],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, soldier), (4, 4));
    assert!(keywords(&engine, soldier).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, soldier), (1, 1));
    assert!(!keywords(&engine, soldier).contains(KeywordSet::FLYING));

    // -8: emblem gives artifacts, creatures, enchantments, and lands you control indestructible.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, elspeth, 2);
    activate(&mut engine, p0, elspeth_knight_errant(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, soldier).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(keywords(&engine, artifact).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(keywords(&engine, enchantment).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(keywords(&engine, land).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(!keywords(&engine, opp_ogre).contains(KeywordSet::INDESTRUCTIBLE));
}
