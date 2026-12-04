use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn thunderclap_sacrifices_your_mountain_before_the_target_takes_damage() {
    let thunderclap = card_index("02f5ceb4-8b9c-4107-972b-6eec365c4a6c");
    let p0 = lk::P0;
    let p1 = lk::P1;
    let bear = grizzly_bears();
    let short = lk::game(SEED, &[forest()], &[mountain(), bear], &[thunderclap], &[]);
    assert!(
        !priority_offer(&short)
            .castable
            .contains(&in_hand(&short, p0, thunderclap).unwrap())
    );

    let mut engine = lk::game(
        SEED,
        &[mountain(), forest()],
        &[mountain(), bear],
        &[thunderclap],
        &[],
    );
    let spell = in_hand(&engine, p0, thunderclap).unwrap();
    let land = lk::obj(&engine, p0, mountain());
    let other_land = lk::obj(&engine, p1, mountain());
    let target = lk::obj(&engine, p1, bear);
    cast_with_floating(&mut engine, p0, thunderclap);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine
            .apply(p0, PlayerAction::ChooseMode(alternative))
            .unwrap();
    }
    aim_at(&mut engine, p0, target);
    let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::CostSacrifice,
        ..
    } = engine.pending()
    else {
        panic!("expected a Mountain payment");
    };
    assert_eq!((*player, options.as_slice()), (p0, &[land][..]));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![land],
            },
        )
        .unwrap();
    assert!(engine.state().object(spell).unwrap().alt_cast);
    assert_eq!(engine.state().object(spell).unwrap().zone, Zone::Stack);
    assert!(
        engine
            .state()
            .zones
            .contains(land, ZoneLocation::Graveyard(p0))
    );
    assert!(
        engine
            .state()
            .zones
            .contains(other_land, ZoneLocation::Battlefield)
    );
    assert_eq!(lk::damage_on(&engine, target), 0);
    lk::settle(&mut engine);
    assert_eq!(in_graveyard(&engine, p1, bear), Some(target));
}
