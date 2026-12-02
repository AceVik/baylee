//! `cards/sets/1996/src/all/omen_of_fire.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "5935e9b3-b9b9-413c-ba17-103f5792131a"
fn omen_of_fire() -> CardIndex {
    card_index("5935e9b3-b9b9-413c-ba17-103f5792131a")
}

/// `Omen of Fire` ({3}{R}{R}): returns all Islands (including nonbasic Islands)
/// to their owners' hands, then each player sacrifices a Plains or white
/// permanent for each white permanent they control.
#[test]
fn omen_of_fire_bounces_all_islands_and_sacrifices_per_white_permanent() {
    let mut engine = lk::game(
        SEED,
        &[
            index::ISLAND,
            index::PLAINS,
            index::PLAINS,
            index::SAVANNAH_LIONS,
            index::GRIZZLY_BEARS,
        ],
        &[
            index::SUNKEN_HOLLOW,
            index::SAVANNAH_LIONS,
            index::PEARLED_UNICORN,
            index::PLAINS,
            index::FOREST,
        ],
        &[omen_of_fire()],
        &[],
    );
    let p0_plains = all_on_battlefield(&engine, P0, index::PLAINS);
    assert_eq!(p0_plains.len(), 2);
    let p0_keep_plains = p0_plains[0];
    let p0_sac_plains = p0_plains[1];
    let p0_lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let p0_bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    let p1_lions = lk::obj(&engine, P1, index::SAVANNAH_LIONS);
    let p1_unicorn = lk::obj(&engine, P1, index::PEARLED_UNICORN);
    let p1_plains = lk::obj(&engine, P1, index::PLAINS);
    let p1_forest = lk::obj(&engine, P1, index::FOREST);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut engine, P0, omen_of_fire());

    // P0 controls 1 white permanent (Savannah Lions) and 3 eligible permanents
    // (Lions + 2 Plains), so P0 chooses 2 to keep and sacrifices the remaining 1.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P0 keep choice, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!(prompt, ChoicePrompt::KeepPermanents);
    assert_eq!((min, max), (2, 2));
    assert_eq!(options.len(), 3);
    assert!(!options.contains(&p0_bears));
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_lions, p0_keep_plains],
            },
        )
        .unwrap();

    // P1 controls 2 white permanents (Lions, Unicorn) and 3 eligible permanents
    // (Lions, Unicorn, Plains), so P1 keeps 1 and sacrifices 2.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P1 keep choice, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert_eq!(prompt, ChoicePrompt::KeepPermanents);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 3);
    assert!(!options.contains(&p1_forest));
    engine
        .apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_unicorn],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_hand(&engine, P0, index::ISLAND).is_some());
    assert!(
        in_hand(&engine, P1, index::SUNKEN_HOLLOW).is_some(),
        "nonbasic Island returned to owner's hand"
    );
    assert_eq!(lk::zone_of(&engine, p0_lions), Zone::Battlefield);
    assert_eq!(lk::zone_of(&engine, p0_keep_plains), Zone::Battlefield);
    assert_eq!(lk::zone_of(&engine, p0_sac_plains), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, p0_bears), Zone::Battlefield);

    assert_eq!(lk::zone_of(&engine, p1_unicorn), Zone::Battlefield);
    assert_eq!(lk::zone_of(&engine, p1_lions), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, p1_plains), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, p1_forest), Zone::Battlefield);
}
