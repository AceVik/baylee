//! `crates/cards/sets/2004/src/chk/he_who_hungers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn he_who_hungers() -> CardIndex {
    card_index("5449bf36-e26c-4f76-bcae-944c70d184f8")
}

/// He Who Hungers ({4}{B} 3/2 Legendary Spirit):
/// "Flying. Soulshift 4."
/// "{1}, Sacrifice a Spirit: Target opponent reveals their hand. You choose a
/// card from it. That player discards that card. Activate only as a sorcery."
#[test]
fn he_who_hungers_sacrifices_your_spirit_at_sorcery_speed_for_targeted_discard() {
    let mut e = lk::game(
        SEED,
        &[he_who_hungers(), index::LANTERN_KAMI, index::GRIZZLY_BEARS],
        &[index::LANTERN_KAMI],
        &[],
        &[index::LIGHTNING_BOLT, plains()],
    );
    let hungers = lk::obj(&e, lk::P0, he_who_hungers());
    let my_spirit = lk::obj(&e, lk::P0, index::LANTERN_KAMI);
    let my_bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let their_spirit = lk::obj(&e, lk::P1, index::LANTERN_KAMI);
    let their_bolt = in_hand(&e, lk::P1, index::LIGHTNING_BOLT).unwrap();

    // Ability 1: target opponent -> sacrifice a Spirit you control -> pick card to discard.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, he_who_hungers(), 1);

    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player_options, vec![lk::P1]);
    lk::aim(&mut e, &[], &[lk::P1]);

    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&hungers) && options.contains(&my_spirit));
    assert!(
        !options.contains(&my_bears),
        "non-Spirit cannot be sacrificed"
    );
    assert!(
        !options.contains(&their_spirit),
        "opponent's Spirit cannot be sacrificed"
    );
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![my_spirit],
        },
    )
    .unwrap();

    // On resolution, P0 views P1's hand and chooses Lightning Bolt for P1 to discard.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&their_bolt));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![their_bolt],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, my_spirit), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, their_bolt), Zone::Graveyard);
    assert_eq!(hand_size(&e, lk::P1), 1);

    // Sorcery-speed restriction: not offered on opponent's turn.
    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(
        !lk::offered(&e, he_who_hungers(), lk::P0, 1),
        "activate only as a sorcery"
    );
}

#[test]
fn he_who_hungers_flies_and_soulshift_4_returns_mv4_spirit() {
    let mut e = lk::game(
        SEED,
        &[he_who_hungers()],
        &[index::GRIZZLY_BEARS],
        &[
            index::LIGHTNING_BOLT,
            index::BURR_GRAFTER,
            index::HUNDRED_TALON_KAMI,
        ],
        &[],
    );
    let hungers = lk::obj(&e, lk::P0, he_who_hungers());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let mv4_spirit = hand_to_graveyard(&mut e, lk::P0, index::BURR_GRAFTER);
    let mv5_spirit = hand_to_graveyard(&mut e, lk::P0, index::HUNDRED_TALON_KAMI);

    let offer = lk::attack(&mut e, &[hungers]);
    assert!(!lk::may_block(&offer, bears, hungers));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[hungers], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&mv4_spirit));
    assert!(!options.contains(&mv5_spirit), "MV 5 exceeds Soulshift 4");
    lk::aim(&mut e, &[mv4_spirit], &[]);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, mv4_spirit), Zone::Hand);
}
