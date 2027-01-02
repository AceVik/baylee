//! "+1/+1 for each player who has lost the game"
//! (`Amount::PlayersWhoHaveLost`).

use super::*;
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{Amount, Filter, Modifier, PtCount};

const VULTURE: u32 = 99_720;

static VULTURES: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::ModifyPTByCount(PtCount::Of(&Amount::Times {
        base: &Amount::PlayersWhoHaveLost,
        factor: 3,
    }))
)];

/// Each loss counts at once and for good, for whoever controls the creature.
#[test]
fn each_player_who_has_lost_counts() {
    let vulture = card(
        VULTURE,
        creature_face("Vulture", "{0}", 1, 1),
        KeywordSet::EMPTY,
        VULTURES,
    );
    let mut engine = bench_now(
        99_720,
        vec![vulture],
        [
            Seat::with(&[VULTURE]),
            Seat::with(&[VULTURE]),
            Seat::default(),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let size = |engine: &Bench| {
        objects(engine, ZoneLocation::Battlefield, VULTURE)
            .into_iter()
            .map(|id| {
                let seen = engine.state().object(id).expect("a creature");
                let seen = seen.characteristics();
                (seen.power, seen.toughness)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(size(&engine), [(Some(1), Some(1)); 2]);
    for (lost, expected) in [(3, 4), (2, 7)] {
        engine
            .apply(PlayerId::new(lost), PlayerAction::Concede)
            .expect("anybody may concede");
        assert_eq!(size(&engine), [(Some(expected), Some(expected)); 2]);
    }
}
