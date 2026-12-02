//! `cards/sets/2014/src/c14/ob_nixilis_of_the_black_oath.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn ob_nixilis_of_the_black_oath() -> CardIndex {
    card_index("cfc9a2f9-92fa-4608-b98d-f9763c89fc40")
}

#[test]
fn ob_nixilis_drains_table_spawns_demon_and_emblem_sacrifices_for_cards_and_life() {
    let p0 = PlayerId::new(0);
    assert_eq!(
        baylee_cards::by_index(ob_nixilis_of_the_black_oath())
            .unwrap()
            .commander,
        baylee_cards_dsl::CommanderRule::ExplicitlyAllowed
    );

    let mut engine = Duel::table(7_210, forest(), 3)
        .battlefield(0, &[ob_nixilis_of_the_black_oath()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ob = on_battlefield(&engine, p0, ob_nixilis_of_the_black_oath()).expect("Ob deployed");

    // +2 drains 1 life from each opponent and gains life equal to total life lost (2).
    activate(&mut engine, p0, ob_nixilis_of_the_black_oath(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ob, CounterKind::Loyalty), 5);
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(engine.state().players[1].life, 19);
    assert_eq!(engine.state().players[2].life, 19);

    // -2 creates a 5/5 black Demon with flying and you lose 2 life.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, ob_nixilis_of_the_black_oath(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 20);
    let demon = tokens_of(&engine, p0)[0];
    assert_eq!(pt(&engine, demon), (5, 5));
    assert!(keywords(&engine, demon).contains(KeywordSet::FLYING));
    let d_chars = engine.state().object(demon).unwrap().characteristics();
    assert!(d_chars.colors.contains(baylee_core::color::Color::Black));
    assert!(
        d_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::DEMON)
    );

    // -8 emblem lets you pay {1}{B} and sacrifice a creature to gain X life & draw X cards.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, ob, 5);
    activate(&mut engine, p0, ob_nixilis_of_the_black_oath(), 2);
    pass_until(&mut engine, stack_is_empty);

    let emblem = engine.state().zones.list(ZoneLocation::Command(p0))[0];
    float_mana(&mut engine, p0, ManaColor::Black, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 1);
    assert!(priority_offer(&engine).abilities.contains(&(emblem, 0)));

    let lib_before = library_size(&engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: emblem,
                ability_index: 0,
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![demon],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(tokens_of(&engine, p0).len(), 0);
    assert_eq!(engine.state().players[0].life, 25);
    assert_eq!(library_size(&engine, p0), lib_before - 5);
}
