use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn lashknife_can_tap_its_own_target_to_pay_when_you_control_a_plains() {
    let lashknife = card_index("98d790c0-985f-44a4-b247-0951beea7637");
    let bear = grizzly_bears();
    let (p0, p1) = (lk::P0, lk::P1);
    for board in [&[plains()][..], &[forest(), bear][..]] {
        let engine = lk::game(SEED, board, &[plains(), bear], &[lashknife], &[]);
        let spell = in_hand(&engine, p0, lashknife).unwrap();
        assert!(!priority_offer(&engine).castable.contains(&spell));
    }

    let mut engine = lk::game(
        SEED,
        &[plains()],
        &[plains(), bear],
        &[bear, lashknife],
        &[],
    );
    lk::float(&mut engine, p0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, p0, bear);
    lk::settle(&mut engine);
    assert_eq!(lk::pool_total(&engine, p0), 0);
    let spell = in_hand(&engine, p0, lashknife).unwrap();
    let land = lk::obj(&engine, p0, plains());
    let target = lk::obj(&engine, p0, bear);
    let theirs = lk::obj(&engine, p1, bear);
    cast_with_floating(&mut engine, p0, lashknife);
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
        prompt: ChoicePrompt::CostTap,
        ..
    } = engine.pending()
    else {
        panic!("expected a creature to tap");
    };
    assert_eq!((*player, options.as_slice()), (p0, &[target][..]));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![target],
            },
        )
        .unwrap();
    assert!(engine.state().object(spell).unwrap().alt_cast);
    assert!(is_tapped(&engine, target));
    assert!(!is_tapped(&engine, land));
    assert!(!keywords(&engine, target).contains(KeywordSet::FIRST_STRIKE));
    lk::settle(&mut engine);
    assert!(keywords(&engine, target).contains(KeywordSet::FIRST_STRIKE));
    assert!(!keywords(&engine, theirs).contains(KeywordSet::FIRST_STRIKE));
}
