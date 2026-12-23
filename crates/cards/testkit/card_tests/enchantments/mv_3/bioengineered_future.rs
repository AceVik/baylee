//! Bioengineered Future: a Lander, and a land dropped is a creature grown.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

const FUTURE: CardIndex = index::BIOENGINEERED_FUTURE;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ARBOR: CardIndex = index::DRYAD_ARBOR;

/// "Create a Lander token. … Each creature you control enters with an
/// additional +1/+1 counter on it for each land that entered the battlefield
/// under your control this turn": one land played, one counter; a land that is
/// a creature is not counted by itself as it enters.
#[test]
fn a_land_this_turn_is_a_counter() {
    let mut e = kit::game_now(SEED, &[], &[], &[FUTURE, BEARS, BEARS, ARBOR], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    kit::cast_at(&mut e, P0, FUTURE, &[], &[]);
    assert_eq!(tokens_of(&e, P0).len(), 1);
    kit::cast_at(&mut e, P0, BEARS, &[], &[]);
    let first = kit::obj(&e, P0, BEARS);
    assert_eq!(pt(&e, first), (2, 2), "no land yet");
    let arbor = in_hand(&e, P0, ARBOR).unwrap();
    e.apply(P0, PlayerAction::PlayLand { card: arbor }).unwrap();
    assert_eq!(pt(&e, arbor), (1, 1), "nothing entered before it");
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, BEARS, &[], &[]);
    let sizes: Vec<(i16, i16)> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter(|id| {
            e.state()
                .object(**id)
                .unwrap()
                .card
                .is_some_and(|c| c.index == BEARS)
        })
        .map(|id| pt(&e, *id))
        .collect();
    assert_eq!(sizes, [(2, 2), (3, 3)]);
}
