use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn downhill_charge_counts_mountains_remaining_after_its_alternative_cost() {
    let charge = card_index("8018419c-ea19-499b-a33a-7c20b35bce7b");
    let bear = grizzly_bears();
    let (p0, p1) = (lk::P0, lk::P1);
    let short = lk::game(SEED, &[forest()], &[mountain(), bear], &[charge], &[]);
    assert!(
        !priority_offer(&short)
            .castable
            .contains(&in_hand(&short, p0, charge).unwrap())
    );

    let mut engine = lk::game(
        SEED,
        &[mountain(), mountain()],
        &[mountain(), bear],
        &[charge],
        &[],
    );
    let spell = in_hand(&engine, p0, charge).unwrap();
    let payment = lk::obj(&engine, p0, mountain());
    let their_mountain = lk::obj(&engine, p1, mountain());
    let target = lk::obj(&engine, p1, bear);

    cast_with_floating(&mut engine, p0, charge);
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
    assert_eq!((*player, options.len()), (p0, 2));
    assert!(options.contains(&payment));
    assert!(!options.contains(&their_mountain));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![payment],
            },
        )
        .unwrap();
    assert!(engine.state().object(spell).unwrap().alt_cast);
    assert!(
        engine
            .state()
            .zones
            .contains(payment, ZoneLocation::Graveyard(p0))
    );
    assert_eq!(pt(&engine, target), (2, 2));
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, target), (3, 2));
}
