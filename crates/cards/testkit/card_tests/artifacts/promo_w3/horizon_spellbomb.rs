#[allow(clippy::wildcard_imports)]
use super::*;

fn horizon_spellbomb() -> CardIndex {
    card_index("12080ea9-0800-4601-b553-6711dd9f9806")
}

fn city_of_brass() -> CardIndex {
    card_index("f25351e3-539b-4bbc-b92d-6480acf4d722")
}

#[test]
fn horizon_spellbomb_tutors_basic_land_only_and_draws_for_g_on_death() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[horizon_spellbomb(), forest(), forest(), forest()])
        .hand(0, &[plains(), city_of_brass()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let basic = hand_to_library_top(&mut engine, p0, plains());
    let nonbasic = hand_to_library_top(&mut engine, p0, city_of_brass());
    let forests = all_on_battlefield(&engine, p0, forest());
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    // Pay {2} for activation + float {G} for the dies draw trigger.
    for land in &forests[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, horizon_spellbomb(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0)
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards {
        options, min, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(min, 0, "CR 701.23b allows failing to find basic land");
    assert!(options.contains(&basic));
    assert!(!options.contains(&nonbasic));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![basic],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(in_hand(&engine, p0, plains()), Some(basic));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 2
    );
    assert!(in_graveyard(&engine, p0, horizon_spellbomb()).is_some());
}
