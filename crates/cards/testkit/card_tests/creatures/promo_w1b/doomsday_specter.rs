//! `crates/cards/sets/2001/src/pls/doomsday_specter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn doomsday_specter() -> CardIndex {
    card_index("5811effb-5010-44b9-bb97-9d7eb358327f")
}

/// Doomsday Specter ({2}{U}{B} 2/3 Specter, Flying):
/// ETB returns a blue or black creature you control to its owner's hand;
/// combat damage to a player looks at their hand and makes them discard a
/// card of your choice.
#[test]
fn doomsday_specter_bounces_your_blue_or_black_creature_and_strips_hand_on_hit() {
    let mut e = lk::game(
        SEED,
        &[index::MERFOLK_OF_THE_PEARL_TRIDENT, index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES],
        &[doomsday_specter()],
        &[index::LIGHTNING_BOLT, plains()],
    );
    let merfolk = lk::obj(&e, lk::P0, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let opp_zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);
    let opp_bolt = in_hand(&e, lk::P1, index::LIGHTNING_BOLT).unwrap();
    let opp_plains = in_hand(&e, lk::P1, plains()).unwrap();

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    cast_with_floating(&mut e, lk::P0, doomsday_specter());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let specter = lk::obj(&e, lk::P0, doomsday_specter());
    assert!(keywords(&e, specter).contains(KeywordSet::FLYING));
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
    assert!(
        options.contains(&merfolk),
        "blue creature you control is offered"
    );
    assert!(
        options.contains(&specter),
        "Doomsday Specter itself is offered"
    );
    assert!(!options.contains(&bears), "green creature is excluded");
    assert!(
        !options.contains(&opp_zombies),
        "opponent's black creature is excluded"
    );

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![merfolk],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert!(in_hand(&e, lk::P0, index::MERFOLK_OF_THE_PEARL_TRIDENT).is_some());

    // Next turn, Doomsday Specter flies over Scathe Zombies, deals 2, and strips Lightning Bolt.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[specter]);
    assert!(
        !lk::may_block(&offer, opp_zombies, specter),
        "ground Zombies cannot block flying Doomsday Specter"
    );
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player: chooser,
        options: hand_cards,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(
        chooser,
        lk::P0,
        "Specter's controller chooses which card is discarded"
    );
    assert!(hand_cards.contains(&opp_bolt));
    assert!(hand_cards.contains(&opp_plains));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![opp_bolt],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
    assert!(in_graveyard(&e, lk::P1, index::LIGHTNING_BOLT).is_some());
    assert!(in_hand(&e, lk::P1, plains()).is_some());
}

/// With no other blue or black creature you control, Doomsday Specter must
/// return itself to your hand.
#[test]
fn doomsday_specter_returns_itself_when_alone() {
    let mut e = lk::game(SEED, &[], &[], &[doomsday_specter()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    cast_with_floating(&mut e, lk::P0, doomsday_specter());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let specter = lk::obj(&e, lk::P0, doomsday_specter());
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![specter]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![specter],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, doomsday_specter()).is_none());
    assert!(in_hand(&e, lk::P0, doomsday_specter()).is_some());
}
