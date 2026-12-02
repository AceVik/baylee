//! `cards/2005/src/psal/clutch_of_the_undercity.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "316cae8b-31b0-4b76-8b72-8122005e1b4e"
fn clutch_of_the_undercity() -> CardIndex {
    card_index("316cae8b-31b0-4b76-8b72-8122005e1b4e")
}

/// Clutch of the Undercity ({1}{U}{U}{B}): returns target permanent to its
/// owner's hand and makes its controller lose 3 life.
#[test]
fn clutch_of_the_undercity_bounces_permanent_and_controller_loses_3() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[clutch_of_the_undercity()],
        &[],
    );
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Blue, 2),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    lk::cast_at(&mut engine, P0, clutch_of_the_undercity(), &[giant], &[]);

    assert_eq!(lk::zone_of(&engine, giant), Zone::Hand);
    assert_eq!(
        lk::life(&engine, P1),
        17,
        "bounced permanent's controller loses 3"
    );
    assert_eq!(lk::life(&engine, P0), 20);
}

/// Transmute {1}{U}{B}: sorcery-speed only, discards itself, and searches only
/// for cards with the same mana value (4).
#[test]
fn clutch_of_the_undercity_transmutes_for_mv_4_at_sorcery_speed() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            clutch_of_the_undercity(),
            index::HILL_GIANT,
            index::GRIZZLY_BEARS,
        ],
        &[],
    );
    let clutch = in_hand(&engine, P0, clutch_of_the_undercity()).expect("Clutch in hand");
    let mv4 = hand_to_library_top(&mut engine, P0, index::HILL_GIANT);
    let mv2 = hand_to_library_top(&mut engine, P0, index::GRIZZLY_BEARS);

    // Negative control: cannot transmute during opponent's turn.
    reach_their_main_phase(&mut engine, P1);
    engine.apply(P1, PlayerAction::PassPriority).unwrap();
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    assert!(
        !lk::offered(&engine, clutch_of_the_undercity(), P0, 0),
        "transmute is sorcery-speed only"
    );

    // On P0's main phase, transmute finds MV 4 (Hill Giant) and excludes MV 2 (Grizzly Bears).
    reach_their_main_phase(&mut engine, P0);
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    activate_transmute(&mut engine, P0, clutch);
    assert_eq!(lk::zone_of(&engine, clutch), Zone::Graveyard);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&mv4), "MV 4 card matches Clutch's MV 4");
    assert!(!options.contains(&mv2), "MV 2 card must not match MV 4");
    choose_objects(&mut engine, &[mv4]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, mv4), Zone::Hand);
}
