use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn ensnare_returns_two_distinct_controlled_islands_before_tapping_creatures() {
    let ensnare = card_index("df197279-ddb2-4237-8bb1-8df41d3bed9e");
    let volcanic_island = card_index("c718911c-c955-4eb9-9e16-be4bd49a4e4e");
    let bear = grizzly_bears();
    let (p0, p1) = (lk::P0, lk::P1);
    let short = lk::game(
        SEED,
        &[island(), forest()],
        &[island(), bear],
        &[ensnare],
        &[],
    );
    assert!(
        !priority_offer(&short)
            .castable
            .contains(&in_hand(&short, p0, ensnare).unwrap())
    );

    let mut engine = lk::game(
        SEED,
        &[island(), volcanic_island, forest(), bear],
        &[island(), bear],
        &[ensnare],
        &[],
    );
    let spell = in_hand(&engine, p0, ensnare).unwrap();
    let basic = lk::obj(&engine, p0, island());
    let dual = lk::obj(&engine, p0, volcanic_island);
    let other_island = lk::obj(&engine, p1, island());
    let ours = lk::obj(&engine, p0, bear);
    let theirs = lk::obj(&engine, p1, bear);

    cast_with_floating(&mut engine, p0, ensnare);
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
            prompt: ChoicePrompt::CostReturn,
            ..
        } = engine.pending()
        else {
            panic!("expected an Island to return");
        };
        assert_eq!((*player, options.len()), (p0, expected.len()));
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
    assert!(state.zones.contains(basic, ZoneLocation::Hand(p0)));
    assert!(state.zones.contains(dual, ZoneLocation::Hand(p0)));
    assert!(
        state
            .zones
            .contains(other_island, ZoneLocation::Battlefield)
    );
    assert!(!is_tapped(&engine, ours));
    assert!(!is_tapped(&engine, theirs));
    lk::settle(&mut engine);
    assert!(is_tapped(&engine, ours));
    assert!(is_tapped(&engine, theirs));
}
