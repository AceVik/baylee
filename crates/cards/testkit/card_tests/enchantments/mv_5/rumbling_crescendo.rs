#[allow(clippy::wildcard_imports)]
use super::*;

fn rumbling_crescendo() -> CardIndex {
    card_index("2e7e19c2-5399-433d-9653-d956f11838f5")
}

#[test]
fn rumbling_crescendo_adds_verse_counter_and_destroys_target_land() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[rumbling_crescendo(), mountain()])
        .battlefield(1, &[forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p0);

    let crescendo_id = on_battlefield(&engine, p0, rumbling_crescendo()).expect("crescendo on bf");
    assert_eq!(
        engine
            .state()
            .object(crescendo_id)
            .unwrap()
            .counters
            .get(baylee_cards_dsl::counters::VERSE),
        1
    );

    let their_forest = on_battlefield(&engine, p1, forest()).expect("forest on bf");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, rumbling_crescendo(), 0);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![their_forest],
                    players: vec![],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, forest()).is_none());
    assert!(in_graveyard(&engine, p1, forest()).is_some());
}

#[test]
fn rumbling_crescendo_partial_never_uses_a_target_without_a_verse_counter() {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    let p0 = PlayerId::new(0);
    let mut e = lk::game_with(
        SEED,
        &[rumbling_crescendo()],
        &[forest(), sol_ring()],
        &[],
        &[],
        |e| lk::yes_no(e, false),
    );
    lk::float(&mut e, p0, &[(ManaColor::Red, 1)]);
    assert!(!lk::offered(&e, rumbling_crescendo(), p0, 1));
    let id = lk::obj(&e, p0, rumbling_crescendo());
    e.dev_state_mut(p0)
        .unwrap()
        .object_mut(id)
        .unwrap()
        .counters
        .add(baylee_cards_dsl::counters::VERSE, 1);
    e.refresh_offer();
    assert!(lk::offered(&e, rumbling_crescendo(), p0, 1));
    activate(&mut e, p0, rumbling_crescendo(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("target")
    };
    let excluded = lk::obj(&e, PlayerId::new(1), sol_ring());
    assert!(!options.contains(&excluded));
    lk::aim(&mut e, &[], &[]);
    lk::settle(&mut e);
    assert!(
        in_graveyard(&e, p0, rumbling_crescendo()).is_some(),
        "up to one includes zero targets"
    );
}
/// "{R}, Sacrifice this enchantment: Destroy up to X target lands, where X is the
/// number of verse counters on this enchantment."
/// From rules revision 6 it names a target for each verse counter; below it
/// one was all it could name.
#[test]
fn rumbling_crescendo_names_a_target_for_each_verse_counter() {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    let mut e = lk::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[rumbling_crescendo()],
        &[forest(), island(), plains()],
        &[],
        &[],
        |e| lk::yes_no(e, true),
    );
    let source = lk::obj(&e, lk::P0, rumbling_crescendo());
    let verses = baylee_cards_dsl::counters::VERSE;
    assert_eq!(e.state().object(source).unwrap().counters.get(verses), 1);
    lk::set_counters(&mut e, source, verses, 2);
    let targets = [forest(), island()].map(|card| lk::obj(&e, lk::P1, card));
    let spared = lk::obj(&e, lk::P1, plains());
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, lk::P0, rumbling_crescendo(), 0);
    let Pending::ChooseTargets { min, max, .. } = e.pending().clone() else {
        panic!("the targets, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 2));
    lk::aim(&mut e, &targets, &[]);
    lk::settle(&mut e);
    for card in targets {
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    }
    assert_eq!(lk::zone_of(&e, spared), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, source), Zone::Graveyard);
}
