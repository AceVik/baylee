use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

#[test]
fn rapid_decay_exiles_up_to_three_cards_from_one_graveyard() {
    let decay = card_index("2c769dfc-79be-4fcb-840c-b72cafdd0a23");
    let (caster, opponent) = (lk::P0, lk::P1);
    let mut engine = lk::game(SEED, &[swamp(); 4], &[], &[decay; 2], &[]);
    seed_graveyard(&mut engine, caster, 1);
    seed_graveyard(&mut engine, opponent, 4);
    let mine = engine.state().zones.list(ZoneLocation::Graveyard(caster))[0];
    let theirs = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(opponent))
        .clone();

    cast_from_hand(&mut engine, caster, decay);
    let Pending::ChoosePlayer { options, .. } = engine.pending() else {
        panic!("expected a choice of one graveyard");
    };
    assert!(options.contains(&caster) && options.contains(&opponent));
    engine
        .apply(caster, PlayerAction::ChoosePlayer(opponent))
        .unwrap();
    let Pending::ChooseTargets {
        options,
        min: 0,
        max: 3,
        ..
    } = engine.pending()
    else {
        panic!("expected a choice of up to three targets");
    };
    assert_eq!(options.len(), theirs.len());
    assert!(theirs.iter().all(|card| options.contains(card)));
    let mixed = PlayerAction::ChooseObjects {
        objects: vec![mine, theirs[0]],
    };
    assert!(engine.apply(caster, mixed).is_err());
    let four = PlayerAction::ChooseObjects {
        objects: theirs.clone(),
    };
    assert!(engine.apply(caster, four).is_err());
    lk::aim(&mut engine, &theirs[..3], &[]);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    for &card in &theirs[..3] {
        assert_eq!(lk::zone_of(&engine, card), Zone::Exile);
    }

    cast_with_floating(&mut engine, caster, decay);
    engine
        .apply(caster, PlayerAction::ChoosePlayer(caster))
        .unwrap();
    lk::aim(&mut engine, &[], &[]);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::zone_of(&engine, mine), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, theirs[3]), Zone::Graveyard);
}
