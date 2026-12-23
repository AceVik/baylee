//! Rikku: whatever gets a counter slips past them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const RIKKU: CardIndex = index::RIKKU_RESOURCEFUL_GUARDIAN;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const SERRA: CardIndex = index::SERRA_ANGEL;

/// "Steal — {1}, {T}: Move a counter from target creature an opponent controls
/// onto target creature you control", and what gets it "can't be blocked by
/// creatures your opponents control" this turn. The creature beside it can.
#[test]
fn a_stolen_counter_carries_its_new_owner_past_the_blockers() {
    let mut e = kit::game_now(SEED, &[RIKKU, BEARS, SERRA], &[BEARS, SERRA], &[], &[]);
    let [bears, serra] = [BEARS, SERRA].map(|c| kit::obj(&e, P0, c));
    let [victim, guard] = [BEARS, SERRA].map(|c| kit::obj(&e, P1, c));
    kit::set_counters(&mut e, victim, CounterKind::Charge, 1);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e, P0, RIKKU, 1);
    kit::aim(&mut e, &[victim], &[]);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    let charge = |id| {
        e.state()
            .object(id)
            .unwrap()
            .counters
            .get(CounterKind::Charge)
    };
    assert_eq!([victim, bears].map(charge), [0, 1]);
    let offer = kit::attack(&mut e, &[bears, serra]);
    assert!(!kit::may_block(&offer, guard, bears));
    assert!(kit::may_block(&offer, guard, serra));
}
