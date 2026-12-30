#[allow(clippy::wildcard_imports)]
use super::*;

fn recantation() -> CardIndex {
    card_index("02269353-2949-4599-b5a3-f20fdb501285")
}

#[test]
fn recantation_adds_verse_counter_and_bounces_target_permanent() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .battlefield(0, &[recantation(), island()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p0);

    let recant_id = on_battlefield(&engine, p0, recantation()).expect("recantation on bf");
    assert_eq!(
        engine
            .state()
            .object(recant_id)
            .unwrap()
            .counters
            .get(baylee_cards_dsl::counters::VERSE),
        1
    );

    let bear_id = on_battlefield(&engine, p1, gray_ogre()).expect("ogre on bf");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, recantation(), 0);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![bear_id],
                    players: vec![],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, gray_ogre()).is_none());
    assert!(in_hand(&engine, p1, gray_ogre()).is_some());
}

#[test]
fn recantation_partial_never_uses_a_target_without_a_verse_counter() {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    let p0 = PlayerId::new(0);
    let mut e = lk::game_with(
        SEED,
        &[recantation()],
        &[forest(), sol_ring()],
        &[],
        &[],
        |e| lk::yes_no(e, false),
    );
    lk::float(&mut e, p0, &[(ManaColor::Blue, 1)]);
    assert!(!lk::offered(&e, recantation(), p0, 1));
    let id = lk::obj(&e, p0, recantation());
    e.dev_state_mut(p0)
        .unwrap()
        .object_mut(id)
        .unwrap()
        .counters
        .add(baylee_cards_dsl::counters::VERSE, 1);
    e.refresh_offer();
    assert!(lk::offered(&e, recantation(), p0, 1));
    activate(&mut e, p0, recantation(), 1);
    lk::aim(&mut e, &[], &[]);
    lk::settle(&mut e);
    assert!(
        in_graveyard(&e, p0, recantation()).is_some(),
        "up to one includes zero targets"
    );
}
/// "{U}, Sacrifice this enchantment: Return up to X target permanents to their
/// owners' hands, where X is the number of verse counters on this enchantment."
/// From rules revision 6 it names a target for each verse counter; below it
/// one was all it could name.
#[test]
fn recantation_names_a_target_for_each_verse_counter() {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    let mut e = lk::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[recantation()],
        &[gray_ogre(), sol_ring(), forest()],
        &[],
        &[],
        |e| lk::yes_no(e, true),
    );
    let source = lk::obj(&e, lk::P0, recantation());
    let verses = baylee_cards_dsl::counters::VERSE;
    assert_eq!(e.state().object(source).unwrap().counters.get(verses), 1);
    lk::set_counters(&mut e, source, verses, 2);
    let targets = [gray_ogre(), sol_ring()].map(|card| lk::obj(&e, lk::P1, card));
    let spared = lk::obj(&e, lk::P1, forest());
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e, lk::P0, recantation(), 0);
    let Pending::ChooseTargets { min, max, .. } = e.pending().clone() else {
        panic!("the targets, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 2));
    lk::aim(&mut e, &targets, &[]);
    lk::settle(&mut e);
    for card in targets {
        assert_eq!(lk::zone_of(&e, card), Zone::Hand);
    }
    assert_eq!(lk::zone_of(&e, spared), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, source), Zone::Graveyard);
}
