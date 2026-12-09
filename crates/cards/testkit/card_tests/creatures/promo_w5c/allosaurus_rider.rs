//! `cards/sets/2006/src/pcsp/allosaurus_rider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn allosaurus_rider() -> CardIndex {
    card_index("176508ba-c107-4694-8dd7-ea34fca3b299")
}

#[test]
fn allosaurus_rider_casts_by_exiling_two_green_cards_and_scales_pt_with_lands() {
    let mut e = lk::game(
        SEED,
        &[forest(), forest()],
        &[plains(), plains()],
        &[
            allosaurus_rider(),
            llanowar_elves(),
            grizzly_bears(),
            lightning_bolt(),
            forest(),
        ],
        &[],
    );
    let rider_card = in_hand(&e, lk::P0, allosaurus_rider()).unwrap();
    assert_eq!(
        pt(&e, rider_card),
        (3, 3),
        "1 + 2 lands you control in hand"
    );

    let extra_forest = in_hand(&e, lk::P0, forest()).unwrap();
    e.apply(lk::P0, PlayerAction::PlayLand { card: extra_forest })
        .unwrap();
    assert_eq!(pt(&e, rider_card), (4, 4), "CDA updates to 4/4 in hand");

    e.apply(lk::P0, PlayerAction::CastSpell { card: rider_card })
        .unwrap();
    let mut pitched = [llanowar_elves(), grizzly_bears()].into_iter();
    for _ in 0..8 {
        match e.pending().clone() {
            Pending::ChooseCastMode { options, .. } => {
                let alt = options
                    .iter()
                    .position(|o| matches!(o.kind, CastModeKind::Alternative(_)))
                    .expect("alternative exile cost offered");
                e.apply(lk::P0, PlayerAction::ChooseMode(alt)).unwrap();
            }
            Pending::ChooseCards { options, max, .. } => {
                assert_eq!(max, 1);
                assert!(options.iter().all(|id| {
                    e.state().object(*id).and_then(|o| o.card).is_some_and(|c| {
                        c.index != lightning_bolt() && c.index != allosaurus_rider()
                    })
                }));
                let target_idx = pitched.next().unwrap();
                let pick = options
                    .iter()
                    .copied()
                    .find(|id| {
                        e.state()
                            .object(*id)
                            .and_then(|o| o.card)
                            .is_some_and(|c| c.index == target_idx)
                    })
                    .unwrap();
                e.apply(
                    lk::P0,
                    PlayerAction::ChooseObjects {
                        objects: vec![pick],
                    },
                )
                .unwrap();
            }
            _ => break,
        }
    }
    assert!(pitched.next().is_none(), "two green cards were pitched");
    lk::settle(&mut e);

    let rider = lk::obj(&e, lk::P0, allosaurus_rider());
    assert_eq!(pt(&e, rider), (4, 4));
    assert!(in_hand(&e, lk::P0, lightning_bolt()).is_some());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Exile(lk::P0)).len(),
        2,
        "two green cards in exile"
    );
}

#[test]
fn allosaurus_rider_cannot_pitch_with_only_one_other_green_card() {
    let e = lk::game(
        SEED,
        &[],
        &[],
        &[allosaurus_rider(), llanowar_elves(), lightning_bolt()],
        &[],
    );
    assert!(
        !lk::castable(&e, lk::P0, allosaurus_rider()),
        "only one other green card and no mana"
    );
}
