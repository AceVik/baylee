use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn tidal_bore_returns_a_borrowed_island_even_when_the_tap_is_declined() {
    let bore = card_index("513ad32a-2887-4825-adad-86a87cf1d2cb");
    let (p0, p1) = (lk::P0, lk::P1);
    let bear = grizzly_bears();
    let mut engine = lk::game(SEED, &[], &[island(), bear], &[bore], &[]);
    let spell = in_hand(&engine, p0, bore).unwrap();
    let payment = lk::obj(&engine, p1, island());
    let target = lk::obj(&engine, p1, bear);
    assert!(!priority_offer(&engine).castable.contains(&spell));

    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(payment)
        .unwrap()
        .set_controller(p0);
    engine.refresh_offer();
    cast_with_floating(&mut engine, p0, bore);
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
        prompt: ChoicePrompt::CostReturn,
        ..
    } = engine.pending()
    else {
        panic!("expected an Island to return");
    };
    assert_eq!((*player, options.as_slice()), (p0, &[payment][..]));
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
            .contains(payment, ZoneLocation::Hand(p1))
    );

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    lk::settle(&mut engine);
    assert!(!is_tapped(&engine, target));
    assert!(
        engine
            .state()
            .zones
            .contains(payment, ZoneLocation::Hand(p1))
    );
}
