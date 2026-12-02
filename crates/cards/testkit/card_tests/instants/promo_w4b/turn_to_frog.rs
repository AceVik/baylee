//! `Turn to Frog` — `{1}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn turn_to_frog() -> CardIndex {
    card_index("74c4c1e2-c50d-4c8f-889a-0d5674dc6d67")
}

/// Oracle: "Until end of turn, target creature loses all abilities and becomes a blue Frog with base power and toughness 1/1."
#[test]
fn turn_to_frog_removes_abilities_sets_blue_frog_1_1_and_allows_destruction() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[turn_to_frog(), lightning_bolt()])
        .battlefield(0, &[island(), island(), mountain()])
        .battlefield(1, &[index::DARKSTEEL_GARGOYLE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gargoyle = on_battlefield(&engine, p1, index::DARKSTEEL_GARGOYLE).unwrap();

    let island_ids: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == island()))
        })
        .collect();
    for id in island_ids {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, turn_to_frog());
    aim_at(&mut engine, p0, gargoyle);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, gargoyle), (1, 1));
    assert!(!keywords(&engine, gargoyle).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, gargoyle).contains(KeywordSet::INDESTRUCTIBLE));
    assert_eq!(
        partials_w1b_kit::colors_of(&engine, gargoyle),
        ColorSet::from_slice(&[Color::Blue])
    );
    assert!(partials_w1b_kit::has_subtype(
        &engine,
        gargoyle,
        baylee_core::generated::subtypes::creature::FROG
    ));
    assert!(!partials_w1b_kit::has_subtype(
        &engine,
        gargoyle,
        baylee_core::generated::subtypes::creature::GARGOYLE
    ));

    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, gargoyle);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, index::DARKSTEEL_GARGOYLE).is_some());
}

#[test]
fn turn_to_frog_wears_off_at_end_of_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[turn_to_frog()])
        .battlefield(0, &[island(), island()])
        .battlefield(1, &[index::DARKSTEEL_GARGOYLE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gargoyle = on_battlefield(&engine, p1, index::DARKSTEEL_GARGOYLE).unwrap();
    cast_from_hand(&mut engine, p0, turn_to_frog());
    aim_at(&mut engine, p0, gargoyle);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, gargoyle), (1, 1));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, gargoyle), (3, 3));
    assert!(keywords(&engine, gargoyle).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, gargoyle).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(partials_w1b_kit::colors_of(&engine, gargoyle).is_empty());
    assert!(partials_w1b_kit::has_subtype(
        &engine,
        gargoyle,
        baylee_core::generated::subtypes::creature::GARGOYLE
    ));
    assert!(!partials_w1b_kit::has_subtype(
        &engine,
        gargoyle,
        baylee_core::generated::subtypes::creature::FROG
    ));
}
