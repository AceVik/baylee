//! `crates/cards/sets/2003/src/lgn/hollow_specter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn hollow_specter() -> CardIndex {
    card_index("797aed94-c409-4441-88c1-baba7e212696")
}

/// Hollow Specter ({1}{B}{B} 2/2 Specter, Flying):
/// "Whenever this creature deals combat damage to a player, you may pay {X}.
/// If you do, that player reveals X cards from their hand and you choose one
/// of them. That player discards that card."
#[test]
fn hollow_specter_pays_x_reveals_x_cards_and_discards_chosen_one() {
    let mut e = lk::game(
        SEED,
        &[hollow_specter(), swamp(), swamp()],
        &[],
        &[],
        &[index::LIGHTNING_BOLT, index::GRIZZLY_BEARS, plains()],
    );
    let specter = lk::obj(&e, lk::P0, hollow_specter());
    let opp_bolt = in_hand(&e, lk::P1, index::LIGHTNING_BOLT).unwrap();
    let opp_bears = in_hand(&e, lk::P1, index::GRIZZLY_BEARS).unwrap();
    let opp_plains = in_hand(&e, lk::P1, plains()).unwrap();
    assert!(keywords(&e, specter).contains(KeywordSet::FLYING));

    let _ = lk::attack(&mut e, &[specter]);
    lk::block(&mut e, &[]);

    // Pass priority into combat damage -> trigger resolves -> ManaForNumber window opens.
    // Tap both Swamps inside the mana window, then pass priority to get ChooseNumber.
    pass_until(&mut e, |e| {
        e.state().turn.step == Step::CombatDamage
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
            && !stack_is_empty(e)
    });
    // Let the trigger start resolving by passing P0 then P1.
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    // Inside the ManaForNumber window: tap both Swamps, then pass priority to pick X.
    tap_all_mana(&mut e, lk::P0);
    lk::pass_once(&mut e);

    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!(
            "expected ChooseNumber for Hollow Specter X, got {:?}",
            e.pending()
        );
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (0, 2));
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();

    // P1 reveals 2 cards from their 3-card hand (Bolt and Bears, hiding Plains).
    let Pending::ChooseCards {
        player: revealer,
        min: r_min,
        max: r_max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected P1 reveal choice, got {:?}", e.pending());
    };
    assert_eq!(revealer, lk::P1);
    assert_eq!((r_min, r_max), (2, 2));
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![opp_bolt, opp_bears],
        },
    )
    .unwrap();

    // P0 chooses 1 of the 2 revealed cards (excluding unrevealed Plains) for P1 to discard.
    let Pending::ChooseCards {
        player: chooser,
        options: revealed,
        min: c_min,
        max: c_max,
        ..
    } = e.pending().clone()
    else {
        panic!(
            "expected P0 discard choice among revealed cards, got {:?}",
            e.pending()
        );
    };
    assert_eq!(chooser, lk::P0);
    assert_eq!((c_min, c_max), (1, 1));
    assert!(revealed.contains(&opp_bolt) && revealed.contains(&opp_bears));
    assert!(
        !revealed.contains(&opp_plains),
        "unrevealed card cannot be chosen"
    );
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![opp_bolt],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "spent {{2}} for X = 2");
    assert!(in_graveyard(&e, lk::P1, index::LIGHTNING_BOLT).is_some());
    assert!(in_hand(&e, lk::P1, index::GRIZZLY_BEARS).is_some());
    assert!(in_hand(&e, lk::P1, plains()).is_some());

    // Choosing X = 0 reveals and discards nothing.
    let mut e_zero = lk::game(
        SEED,
        &[hollow_specter()],
        &[],
        &[],
        &[index::LIGHTNING_BOLT],
    );
    let specter_z = lk::obj(&e_zero, lk::P0, hollow_specter());
    let _ = lk::attack(&mut e_zero, &[specter_z]);
    lk::block(&mut e_zero, &[]);
    pass_until(&mut e_zero, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e_zero.apply(lk::P0, PlayerAction::ChooseNumber(0)).unwrap();
    lk::through_combat(&mut e_zero);

    assert!(in_hand(&e_zero, lk::P1, index::LIGHTNING_BOLT).is_some());
    assert_eq!(lk::life(&e_zero, lk::P1), 18);
}
