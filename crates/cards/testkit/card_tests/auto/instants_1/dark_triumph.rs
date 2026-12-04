use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn dark_triumph_sacrifices_a_creature_only_if_you_control_a_swamp() {
    let triumph = card_index("885630a8-c43b-4804-acd6-14a7c7321d73");
    let bear = grizzly_bears();
    let zombie = card_index("e0fefaf0-da20-4d58-8db7-019dba16c780");
    let (p0, p1) = (lk::P0, lk::P1);
    for board in [&[swamp()][..], &[forest(), bear, zombie][..]] {
        let engine = lk::game(SEED, board, &[swamp(), bear], &[triumph], &[]);
        let spell = in_hand(&engine, p0, triumph).unwrap();
        assert!(!priority_offer(&engine).castable.contains(&spell));
    }

    let mut engine = lk::game(
        SEED,
        &[swamp(), bear, zombie],
        &[swamp(), bear],
        &[triumph],
        &[],
    );
    let spell = in_hand(&engine, p0, triumph).unwrap();
    let payment = lk::obj(&engine, p0, zombie);
    let remaining = lk::obj(&engine, p0, bear);
    let theirs = lk::obj(&engine, p1, bear);
    cast_with_floating(&mut engine, p0, triumph);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine
            .apply(p0, PlayerAction::ChooseMode(alternative))
            .unwrap();
    }
    let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::CostSacrifice,
        ..
    } = engine.pending()
    else {
        panic!("expected a creature to sacrifice");
    };
    assert_eq!((*player, options.len()), (p0, 2));
    assert!(options.contains(&payment));
    assert!(options.contains(&remaining));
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
    assert_eq!(pt(&engine, remaining), (2, 2));
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, remaining), (4, 2));
    assert_eq!(pt(&engine, theirs), (2, 2));
}
