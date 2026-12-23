//! `Effect::RemoveSourceFromCombat` against a made-up card: "Target creature …
//! . Remove this creature from combat."

use super::*;
use baylee_cards_dsl::{Filter, TargetSpec};
use baylee_core::ids::Defender;

const COWARD: u32 = 99_827;
const FRIEND: u32 = 99_828;

static FLEES: &[AbilityDef] = &[free(
    &[Effect::RemoveSourceFromCombat],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];

fn cards() -> Vec<&'static CardDef> {
    let none = KeywordSet::EMPTY;
    vec![
        card(COWARD, creature_face("Coward", "{0}", 4, 4), none, FLEES),
        card(FRIEND, creature_face("Friend", "{0}", 1, 1), none, &[]),
    ]
}

/// The source goes, and the target of the ability fights on.
#[test]
fn the_source_leaves_and_the_target_stays() {
    let seats = [Seat::with(&[COWARD, FRIEND]), Seat::default()];
    let mut engine = bench(0xF1EE, cards(), seats);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let [coward, friend] = [COWARD, FRIEND].map(|c| the(&engine, ZoneLocation::Battlefield, c));
    let attackers = [coward, friend]
        .map(|id| (id, Defender::Player(them())))
        .to_vec();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    activate(&mut engine, me(), coward, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![friend],
                players: vec![],
            },
        )
        .unwrap();
    walk_until(&mut engine, |e| {
        e.state().turn.phase == crate::turn::Phase::SecondMain
    });
    assert_eq!(life(&engine, them()), 19);
}
