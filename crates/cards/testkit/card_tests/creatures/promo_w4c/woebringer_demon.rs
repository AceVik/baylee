//! Woebringer Demon — {3}{B}{B} — Creature — Demon (4/4)
//! "Flying; At the beginning of each player's upkeep, that player sacrifices a creature
//!  of their choice. If the player can't, sacrifice this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn woebringer_demon() -> CardIndex {
    card_index("21ea9501-9a0f-43a3-a2cc-e9648325c45e")
}

#[test]
fn woebringer_demon_forces_upkeep_creature_sacrifice_or_sacrifices_itself() {
    let mut e = lk::game(
        53,
        &[savannah_lions()],
        &[grizzly_bears()],
        &[woebringer_demon()],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, woebringer_demon());
    lk::settle(&mut e);
    let demon = lk::obj(&e, lk::P0, woebringer_demon());
    assert!(keywords(&e, demon).contains(KeywordSet::FLYING));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        panic!("expected P1 upkeep sacrifice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P1);
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P1);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P0, woebringer_demon()).is_some());

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { player, .. } = e.pending().clone() else {
        panic!("expected P0 upkeep sacrifice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![lions],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P0);
    assert!(in_graveyard(&e, lk::P0, savannah_lions()).is_some());
    assert!(on_battlefield(&e, lk::P0, woebringer_demon()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert!(in_graveyard(&e, lk::P0, woebringer_demon()).is_some());
}
