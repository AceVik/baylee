//! `cards/sets/2008/src/ala/salvage_titan.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn salvage_titan() -> CardIndex {
    card_index("823cd586-92db-4e44-ba1f-394b2404cafc")
}

#[test]
fn salvage_titan_casts_by_sacrificing_three_artifacts_and_returns_from_graveyard() {
    let mut e = lk::game(
        SEED,
        &[
            sol_ring(),
            mind_stone(),
            index::ORNITHOPTER,
            index::CARRION_FEEDER,
        ],
        &[],
        &[salvage_titan()],
        &[],
    );
    assert!(lk::castable(&e, lk::P0, salvage_titan()));

    let titan_card = in_hand(&e, lk::P0, salvage_titan()).unwrap();
    e.apply(lk::P0, PlayerAction::CastSpell { card: titan_card })
        .unwrap();
    for _ in 0..8 {
        match e.pending().clone() {
            Pending::ChooseCastMode { .. } => {
                let slot = choose_cast_kind(&e, CastModeKind::Alternative(0));
                e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
            }
            Pending::ChooseCards { options, max, .. } => {
                let picks: Vec<ObjectId> = options.into_iter().take(max as usize).collect();
                e.apply(lk::P0, PlayerAction::ChooseObjects { objects: picks })
                    .unwrap();
            }
            _ => break,
        }
    }
    lk::settle(&mut e);

    let titan = lk::obj(&e, lk::P0, salvage_titan());
    assert_eq!(pt(&e, titan), (6, 4));
    assert!(in_graveyard(&e, lk::P0, sol_ring()).is_some());
    assert!(in_graveyard(&e, lk::P0, mind_stone()).is_some());
    assert!(in_graveyard(&e, lk::P0, index::ORNITHOPTER).is_some());

    // Sacrifice Titan to Carrion Feeder, then exile 3 artifact cards from GY to bounce it.
    activate(&mut e, lk::P0, index::CARRION_FEEDER, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![titan],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let titan_gy = in_graveyard(&e, lk::P0, salvage_titan()).unwrap();
    activate(&mut e, lk::P0, salvage_titan(), 0);
    for _ in 0..6 {
        let Pending::ChooseCards { options, max, .. } = e.pending().clone() else {
            break;
        };
        let picks: Vec<ObjectId> = options
            .into_iter()
            .filter(|id| *id != titan_gy)
            .take(max as usize)
            .collect();
        e.apply(lk::P0, PlayerAction::ChooseObjects { objects: picks })
            .unwrap();
    }
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, salvage_titan()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P0)).len(), 3);
}

#[test]
fn salvage_titan_cannot_sacrifice_only_two_artifacts() {
    let e = lk::game(
        SEED,
        &[sol_ring(), mind_stone()],
        &[],
        &[salvage_titan()],
        &[],
    );
    assert!(!lk::castable(&e, lk::P0, salvage_titan()));
}
