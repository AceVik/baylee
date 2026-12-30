//! `crates/cards/sets/2000/src/nem/mind_swords.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn mind_swords() -> CardIndex {
    card_index("4af20f8c-2ba0-49d5-a64e-d3668cec30cd")
}

/// Mind Swords ({1}{B}) can be cast without mana by sacrificing a creature if
/// you control a Swamp, then each player exiles two cards from their hand.
#[test]
fn mind_swords_casts_for_sacrifice_under_a_swamp_and_each_player_exiles_two() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4022, forest())
        .battlefield(0, &[swamp(), index::GRIZZLY_BEARS])
        .hand(0, &[mind_swords(), plains(), mountain(), forest()])
        .hand(1, &[island(), sol_ring(), counterspell()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_swamp = on_battlefield(&engine, p0, swamp()).expect("P0 Swamp");
    let own_bear = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).expect("P0 Bear");
    let p0_plains = in_hand(&engine, p0, plains()).expect("P0 Plains");
    let p0_mountain = in_hand(&engine, p0, mountain()).expect("P0 Mountain");
    let p0_forest = in_hand(&engine, p0, forest()).expect("P0 Forest");
    let p1_island = in_hand(&engine, p1, island()).expect("P1 Island");
    let p1_ring = in_hand(&engine, p1, sol_ring()).expect("P1 Sol Ring");
    let p1_counter = in_hand(&engine, p1, counterspell()).expect("P1 Counterspell");
    let ms = in_hand(&engine, p0, mind_swords()).expect("Mind Swords in hand");

    assert!(
        priority_offer(&engine).castable.contains(&ms),
        "controlling a Swamp and a creature makes Mind Swords castable with zero mana"
    );
    cast_with_floating(&mut engine, p0, mind_swords());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let alt = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Alternative(0)))
            .expect("sacrifice alternative cost offered");
        engine.apply(p0, PlayerAction::ChooseMode(alt)).unwrap();
    }

    let sac_options = sacrifice_as_cast(&mut engine, p0, own_bear);
    assert_eq!(sac_options, vec![own_bear]);
    assert!(in_graveyard(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert!(!is_tapped(&engine, own_swamp), "no mana was spent");

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p0, "active player exiles first");
    assert_eq!((min, max), (2, 2));
    assert_eq!(options.len(), 3);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_plains, p0_mountain],
            },
        )
        .unwrap();

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P1 exile choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (2, 2));
    assert_eq!(options.len(), 3);
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_island, p1_ring],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(exiled(&engine, p0, plains()), 1);
    assert_eq!(exiled(&engine, p0, mountain()), 1);
    assert_eq!(in_hand(&engine, p0, forest()), Some(p0_forest));
    assert_eq!(exiled(&engine, p1, island()), 1);
    assert_eq!(exiled(&engine, p1, sol_ring()), 1);
    assert_eq!(in_hand(&engine, p1, counterspell()), Some(p1_counter));
    assert!(in_graveyard(&engine, p0, mind_swords()).is_some());
}

/// Without your own Swamp (even if the opponent controls one), Mind Swords's
/// sacrifice alternative cost is not available.
#[test]
fn mind_swords_withholds_alternative_cost_without_your_own_swamp() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(4023, forest())
        .battlefield(0, &[plains(), index::GRIZZLY_BEARS])
        .battlefield(1, &[swamp()])
        .hand(0, &[mind_swords()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ms = in_hand(&engine, p0, mind_swords()).expect("Mind Swords in hand");
    assert!(
        !priority_offer(&engine).castable.contains(&ms),
        "opponent's Swamp must not unlock Mind Swords's alternative cost"
    );
}

#[test]
fn mind_swords_gathers_choices() {
    baylee_card_testkit::card_tests::simultaneous::hand(
        card_index("4af20f8c-2ba0-49d5-a64e-d3668cec30cd"),
        simultaneous::Hand::Swords,
    );
}
