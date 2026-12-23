//! Suspend Aggression: two cards wait in exile, each for its owner.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const AGGRESSION: CardIndex = index::SUSPEND_AGGRESSION;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ELVES: CardIndex = index::LLANOWAR_ELVES;

/// Seat 1's Bears and the top card of seat 0, the Elves, are in exile.
#[track_caller]
fn suspended() -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[BEARS, index::FOREST],
        &[AGGRESSION, ELVES],
        &[],
    );
    let elves = kit::put_on_top(&mut e, P0, ELVES);
    let bears = kit::obj(&e, P1, BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, AGGRESSION, &[bears], &[]);
    assert_eq!(
        [bears, elves].map(|id| kit::zone_of(&e, id)),
        [Zone::Exile; 2]
    );
    (e, bears, elves)
}

fn may_cast(e: &mut Engine<RegistryLookup>, card: ObjectId, seat: PlayerId) -> bool {
    kit::float(e, seat, &[(ManaColor::Green, 2)]);
    let Pending::Priority { player, legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    *player == seat && legal.castable.contains(&card)
}

/// "For each of those cards, its owner may play it until the end of their next
/// turn": the other's card is theirs to cast on their turn and not yours.
#[test]
fn each_card_is_played_by_its_owner() {
    let (mut e, bears, elves) = suspended();
    assert!(may_cast(&mut e, elves, P0) && !may_cast(&mut e, bears, P0));
    kit::next_main(&mut e, P1);
    assert!(may_cast(&mut e, bears, P1) && !may_cast(&mut e, elves, P1));
}

/// Your own card waits through your next turn, theirs is gone by then.
#[test]
fn each_owner_has_until_the_end_of_their_own_next_turn() {
    let (mut e, _, elves) = suspended();
    kit::next_main(&mut e, P1);
    kit::next_main(&mut e, P0);
    assert!(may_cast(&mut e, elves, P0));
    kit::next_main(&mut e, P1);
    let bears = e.state().zones.list(ZoneLocation::Exile(P1)).to_vec();
    assert!(
        !bears.iter().any(|card| may_cast(&mut e, *card, P1)),
        "their next turn is over"
    );
    kit::next_main(&mut e, P0);
    assert!(!may_cast(&mut e, elves, P0));
}
