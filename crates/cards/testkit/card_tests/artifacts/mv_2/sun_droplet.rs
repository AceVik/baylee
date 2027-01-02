//! `sun_droplet.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "At the beginning of each upkeep, you may remove a charge counter" asks for
/// none to trigger; below rules revision 10 it did.
#[test]
fn it_triggers_without_a_counter() {
    let droplet = index::SUN_DROPLET;
    for (revision, triggers) in [(9, false), (10, true)] {
        let mut e = lk::game_at(revision, SEED, &[droplet], &[], &[], &[]);
        lk::to_step(&mut e, P1, Step::Upkeep);
        assert_eq!(!stack_is_empty(&e), triggers, "revision {revision}");
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P0), 20);

        let id = lk::obj(&e, P0, droplet);
        lk::set_counters(&mut e, id, CounterKind::Charge, 2);
        pass_until(&mut e, |e| e.state().turn.step != Step::Upkeep);
        lk::to_step(&mut e, P0, Step::Upkeep);
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P0), 21);
        assert_eq!(counters_on(&e, id, CounterKind::Charge), 1);
    }
}
