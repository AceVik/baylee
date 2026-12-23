#[allow(clippy::wildcard_imports)]
use super::*;

fn discordant_dirge() -> CardIndex {
    card_index("edd4741b-3ee6-421a-8bac-d60736755356")
}

#[test]
fn discordant_dirge_sacrifices_to_reveal_target_opponent_hand() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[discordant_dirge()])
        .hand(1, &[grizzly_bears()])
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, discordant_dirge());
    pass_until(&mut engine, stack_is_empty);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, discordant_dirge(), 1);
    if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
        engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    } else if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![p1],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        min,
        max,
        options,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (0, 0));
    assert!(matches!(
        prompt,
        baylee_engine::choice::ChoicePrompt::LookAtHand
    ));
    assert!(options.contains(&in_hand(&engine, p1, grizzly_bears()).unwrap()));
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        in_hand(&engine, p1, grizzly_bears()).is_some(),
        "zero verse counters cannot discard a card"
    );

    assert!(on_battlefield(&engine, p0, discordant_dirge()).is_none());
    assert!(in_graveyard(&engine, p0, discordant_dirge()).is_some());
}
/// "{B}, Sacrifice this enchantment: Look at target opponent's hand and choose
/// up to X cards from it, where X is the number of verse counters on this
/// enchantment. That player discards those cards." From rules revision 6 it
/// can be more than one.
#[test]
fn discordant_dirge_discards_a_card_for_each_verse_counter() {
    use baylee_card_testkit::card_tests::legends_kit as lk;
    let mut e = lk::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[discordant_dirge()],
        &[],
        &[],
        &[grizzly_bears(), gray_ogre(), sol_ring()],
        |e| lk::yes_no(e, true),
    );
    let dirge = lk::obj(&e, lk::P0, discordant_dirge());
    lk::set_counters(&mut e, dirge, baylee_cards_dsl::counters::VERSE, 2);
    let [bears, ogre, ring] =
        [grizzly_bears(), gray_ogre(), sol_ring()].map(|card| in_hand(&e, lk::P1, card).unwrap());
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    activate(&mut e, lk::P0, discordant_dirge(), 1);
    if matches!(e.pending(), Pending::ChoosePlayer { .. }) {
        e.apply(lk::P0, PlayerAction::ChoosePlayer(lk::P1)).unwrap();
    } else {
        lk::aim(&mut e, &[], &[lk::P1]);
    }
    let (player, mut options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0);
    if matches!(e.pending(), Pending::ChooseCards { max: 0, .. }) {
        lk::choose(&mut e, &[]);
        (_, options) = lk::card_choice(&mut e);
    }
    assert!(
        [bears, ogre, ring]
            .iter()
            .all(|card| options.contains(card))
    );
    assert!(matches!(
        e.pending(),
        Pending::ChooseCards { min: 0, max: 2, .. }
    ));
    lk::choose(&mut e, &[bears, ring]);
    lk::settle(&mut e);
    for card in [bears, ring] {
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    }
    assert_eq!(lk::zone_of(&e, ogre), Zone::Hand);
}
