//! `crates/cards/sets/2004/src/chk/akki_underminer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn akki_underminer() -> CardIndex {
    card_index("8358f65a-7572-430d-b4f0-4fba7a372bd9")
}

/// Akki Underminer ({3}{R} 1/1 Goblin Rogue Shaman):
/// "Whenever this creature deals combat damage to a player, that player
/// sacrifices a permanent of their choice."
#[test]
fn akki_underminer_makes_damaged_player_sacrifice_a_permanent() {
    let mut e = lk::game(
        SEED,
        &[akki_underminer()],
        &[island(), index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let akki = lk::obj(&e, lk::P0, akki_underminer());
    let opp_island = lk::obj(&e, lk::P1, island());
    let opp_bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    let _ = lk::attack(&mut e, &[akki]);
    lk::block(&mut e, &[]);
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
    assert_eq!(
        player,
        lk::P1,
        "damaged player chooses which permanent to sacrifice"
    );
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&opp_island) && options.contains(&opp_bears));
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![opp_island],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    assert!(in_graveyard(&e, lk::P1, island()).is_some());
    assert!(on_battlefield(&e, lk::P1, index::GRIZZLY_BEARS).is_some());
}
