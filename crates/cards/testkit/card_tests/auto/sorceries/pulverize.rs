use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn pulverize_casts_for_two_distinct_mountains_including_a_nonbasic() {
    let pulverize = card_index("d403d1f3-5a92-4f4c-aff2-cff6a0b3b1ec");
    let volcanic_island = card_index("c718911c-c955-4eb9-9e16-be4bd49a4e4e");
    let p0 = lk::P0;
    let short = lk::game(
        SEED,
        &[mountain(), forest()],
        &[mountain()],
        &[pulverize],
        &[],
    );
    assert!(
        !priority_offer(&short)
            .castable
            .contains(&in_hand(&short, p0, pulverize).unwrap())
    );

    let mut engine = lk::game(
        SEED,
        &[mountain(), volcanic_island, forest()],
        &[mountain()],
        &[pulverize],
        &[],
    );
    let spell = in_hand(&engine, p0, pulverize).unwrap();
    let basic = lk::obj(&engine, p0, mountain());
    let dual = lk::obj(&engine, p0, volcanic_island);
    let enemy_mountain = lk::obj(&engine, lk::P1, mountain());
    let own_forest = lk::obj(&engine, p0, forest());

    cast_with_floating(&mut engine, p0, pulverize);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine
            .apply(p0, PlayerAction::ChooseMode(alternative))
            .unwrap();
    }
    for (paid, expected) in [(dual, &[basic, dual][..]), (basic, &[basic][..])] {
        let Pending::ChooseCards {
            player,
            options,
            min: 1,
            max: 1,
            prompt: ChoicePrompt::CostSacrifice,
            ..
        } = engine.pending()
        else {
            panic!("expected a Mountain to sacrifice");
        };
        assert_eq!(*player, p0);
        assert_eq!(options.len(), expected.len());
        assert!(expected.iter().all(|id| options.contains(id)));
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![paid],
                },
            )
            .unwrap();
    }
    let state = engine.state();
    assert!(state.object(spell).unwrap().alt_cast);
    assert_eq!(state.object(spell).unwrap().zone, Zone::Stack);
    assert!(state.zones.contains(basic, ZoneLocation::Graveyard(p0)));
    assert!(state.zones.contains(dual, ZoneLocation::Graveyard(p0)));
    assert!(
        state
            .zones
            .contains(enemy_mountain, ZoneLocation::Battlefield)
    );
    assert!(state.zones.contains(own_forest, ZoneLocation::Battlefield));
    lk::settle(&mut engine);
}
