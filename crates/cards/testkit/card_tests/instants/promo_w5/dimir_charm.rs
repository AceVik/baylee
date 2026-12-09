//! `sets/2013/src/f13/dimir_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn dimir_charm() -> CardIndex {
    card_index("4d99e786-585d-4026-9253-19741fb357de")
}

/// Dimir Charm (`4d99e786-585d-4026-9253-19741fb357de`) — {U}{B} Instant:
/// Choose one — Counter target sorcery spell; or destroy target creature with power 2 or less;
/// or look at top 3 cards of target player's library, put one back and the rest into graveyard.
#[test]
fn dimir_charm_mode_0_counters_sorcery_spell() {
    let mut e = lk::game(SEED, &[], &[], &[dimir_charm()], &[index::DIVINATION]);
    reach_their_main_phase(&mut e, P1);
    let p1_hand_before = e.state().zones.list(ZoneLocation::Hand(P1)).len();

    lk::float(&mut e, P1, &[(ManaColor::Blue, 3)]);
    lk::announce(&mut e, P1, index::DIVINATION, 0, 0, &[], &[]);
    let div_id = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    lk::pass_once(&mut e);

    lk::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    lk::cast_modal(&mut e, P0, dimir_charm(), 0, 0, &[div_id], &[]);

    assert_eq!(lk::zone_of(&e, div_id), Zone::Graveyard);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P1)).len(),
        p1_hand_before - 1,
        "countered Divination draws no cards"
    );
}

#[test]
fn dimir_charm_mode_1_destroys_small_creature_and_mode_2_mills_two_of_top_three() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[dimir_charm(), dimir_charm()],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Mode 1: only creatures with power <= 2 are legal targets.
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, dimir_charm());
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        panic!("expected mode choice");
    };
    let mode_1 = options
        .iter()
        .find(|o| matches!(o.kind, CastModeKind::Mode(1)))
        .unwrap();
    e.apply(
        P0,
        PlayerAction::ChooseMode(usize::try_from(mode_1.index).unwrap()),
    )
    .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(options.contains(&bears) && !options.contains(&giant));
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);

    // Mode 2: look at top 3 of P1's library, put 1 back on top and 2 into graveyard.
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    lk::announce(&mut e, P0, dimir_charm(), 2, 0, &[], &[P1]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected peek choice, got {:?}", e.pending());
    };
    assert_eq!((player, options.len(), min, max), (P0, 3, 1, 1));
    let keep = options[1];
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![keep],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(P1))
            .last()
            .copied(),
        Some(keep)
    );
    assert_eq!(lk::zone_of(&e, options[0]), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, options[2]), Zone::Graveyard);
}
