use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::ids::DamageSourceRef;

#[test]
fn charm_peddler_prevents_only_the_first_hit_from_its_chosen_source() {
    let peddler = card_index("c425fe26-0027-4319-80a9-a053925651cb");
    let pestilence = card_index("dafe63ef-f3d6-45e7-877a-573da92ba85e");
    let wall = card_index("cd4cadb4-3156-49bd-b36e-12ba5c85938b");
    let mut engine = lk::game(
        SEED,
        &[peddler, wall, pestilence],
        &[wall, pestilence],
        &[forest()],
        &[],
    );
    let (p0, p1) = (lk::P0, lk::P1);
    let source = lk::obj(&engine, p0, peddler);
    let protected = lk::obj(&engine, p1, wall);
    let unprotected = lk::obj(&engine, p0, wall);
    let chosen = lk::obj(&engine, p0, pestilence);
    let other = lk::obj(&engine, p1, pestilence);
    let discard = in_hand(&engine, p0, forest()).unwrap();
    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::White, 1), (ManaColor::Black, 2)],
    );
    lk::float(&mut engine, p1, &[(ManaColor::Black, 1)]);

    activate(&mut engine, p0, peddler, 0);
    aim_at(&mut engine, p0, protected);
    let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::CostDiscard,
        ..
    } = engine.pending()
    else {
        panic!("activation must ask for the discard");
    };
    assert_eq!((*player, options.as_slice()), (p0, &[discard][..]));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard],
            },
        )
        .unwrap();
    assert!(is_tapped(&engine, source));
    assert_eq!(in_graveyard(&engine, p0, forest()), Some(discard));
    assert_eq!(lk::pool_of(&engine, p0, ManaColor::White), 0);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseDamageSource { .. })
    });
    let Pending::ChooseDamageSource {
        player,
        choices,
        options,
        choice,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("waited for the source choice")
    };
    assert_eq!(player, p0);
    let selected = DamageSourceRef {
        object: chosen,
        version: engine.state().object(chosen).unwrap().version,
    };
    assert!(options.contains(&selected));
    assert!(options.iter().any(|option| option.object == other));
    let _ = choices;
    engine
        .apply(
            p0,
            PlayerAction::ChooseDamageSource {
                choice,
                source: selected,
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
    );
    activate(&mut engine, p1, pestilence, 1);
    lk::settle(&mut engine);
    assert_eq!(lk::damage_on(&engine, protected), 1);

    pass_until(&mut engine, |e| at_rest(e, p0));
    activate(&mut engine, p0, pestilence, 1);
    lk::settle(&mut engine);
    assert_eq!(lk::damage_on(&engine, protected), 1);
    assert_eq!(lk::damage_on(&engine, unprotected), 2);

    pass_until(&mut engine, |e| at_rest(e, p0));
    activate(&mut engine, p0, pestilence, 1);
    lk::settle(&mut engine);
    assert_eq!(lk::damage_on(&engine, protected), 2);
    assert_eq!(lk::damage_on(&engine, unprotected), 3);
}
