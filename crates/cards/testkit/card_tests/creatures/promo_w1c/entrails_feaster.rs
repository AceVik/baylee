//! `cards/creatures/ons/entrails_feaster.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn entrails_feaster() -> CardIndex {
    card_index("a1ef35fe-46a7-4456-b194-24779b8fde68")
}

/// Entrails Feaster ({B} 1/1 Zombie Cat):
/// "At the beginning of your upkeep, you may exile a creature card from a
/// graveyard. If you do, put a +1/+1 counter on this creature. If you don't,
/// tap this creature."
#[test]
fn entrails_feaster_exiles_creature_card_from_any_graveyard_for_counter() {
    let mut e = lk::game(
        SEED,
        &[entrails_feaster()],
        &[],
        &[lightning_bolt()],
        &[grizzly_bears()],
    );
    let feaster = lk::obj(&e, lk::P0, entrails_feaster());
    let bolt = hand_to_graveyard(&mut e, lk::P0, lightning_bolt());
    let bears = hand_to_graveyard(&mut e, lk::P1, grizzly_bears());

    reach_their_main_phase(&mut e, lk::P1);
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
        unreachable!("waited for Entrails Feaster upkeep prompt");
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&bears));
    assert!(!options.contains(&bolt));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P0);

    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);
    assert_eq!(counters_on(&e, feaster, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, feaster), (2, 2));
    assert!(!lk::tapped(&e, feaster));
}

#[test]
fn entrails_feaster_declining_or_no_creature_in_graveyard_taps_it() {
    let mut e = lk::game(SEED, &[entrails_feaster()], &[], &[grizzly_bears()], &[]);
    let feaster = lk::obj(&e, lk::P0, entrails_feaster());
    let bears = hand_to_graveyard(&mut e, lk::P0, grizzly_bears());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    reach_their_main_phase(&mut e, lk::P0);

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(counters_on(&e, feaster, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, feaster), (1, 1));
    assert!(lk::tapped(&e, feaster));

    let mut e2 = lk::game(SEED, &[entrails_feaster()], &[], &[lightning_bolt()], &[]);
    let feaster2 = lk::obj(&e2, lk::P0, entrails_feaster());
    hand_to_graveyard(&mut e2, lk::P0, lightning_bolt());

    reach_their_main_phase(&mut e2, lk::P1);
    reach_their_main_phase(&mut e2, lk::P0);

    assert_eq!(counters_on(&e2, feaster2, CounterKind::P1P1), 0);
    assert!(lk::tapped(&e2, feaster2));
}
