//! Molten Hydra: it grows, and all its +1/+1 counters come off for damage.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use kit::{P0, P1};

fn molten_hydra() -> CardIndex {
    card_index("cd5bc95d-4915-4c5a-9b57-2730adf69797")
}

/// The Hydra on the battlefield at `revision`, grown twice.
fn grown_twice(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_at(revision, SEED, &[molten_hydra()], &[], &[], &[]);
    let hydra = kit::obj(&e, P0, molten_hydra());
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    for _ in 0..2 {
        kit::use_ability(&mut e, P0, molten_hydra(), 0, &[], &[]);
    }
    assert_eq!(pt(&e, hydra), (3, 3));
    (e, hydra)
}

/// Every counter comes off, unasked, and the damage is their number.
#[test]
fn molten_hydra_removes_all_its_counters_for_that_much_damage() {
    let (mut e, hydra) = grown_twice(RULES_REVISION);
    activate(&mut e, P0, molten_hydra(), 1);
    assert!(
        matches!(e.pending(), Pending::ChooseTargets { .. }),
        "no number is asked for, only the target: {:?}",
        e.pending()
    );
    kit::aim(&mut e, &[], &[P1]);
    assert!(kit::tapped(&e, hydra));
    assert_eq!(pt(&e, hydra), (1, 1), "all of them are the cost");
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
}

/// Without a counter it may still be used, and deals none.
#[test]
fn molten_hydra_without_counters_deals_no_damage() {
    let mut e = kit::game_now(SEED, &[molten_hydra()], &[], &[], &[]);
    kit::use_ability(&mut e, P0, molten_hydra(), 1, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 20);
}

/// Below revision 6 the second ability is missing, as those games played it.
#[test]
fn molten_hydra_had_one_ability_before_revision_6() {
    let (e, _) = grown_twice(RULES_REVISION - 1);
    assert!(!kit::offered(&e, molten_hydra(), P0, 1));
}

/// The number is read as it is activated: a third counter counts too.
#[test]
fn molten_hydra_can_kill_a_creature_with_three_counters() {
    let mut e = kit::game_now(SEED, &[molten_hydra()], &[index::HILL_GIANT], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 9)]);
    for _ in 0..3 {
        kit::use_ability(&mut e, P0, molten_hydra(), 0, &[], &[]);
    }
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::use_ability(&mut e, P0, molten_hydra(), 1, &[giant], &[]);
    assert_eq!(on_battlefield(&e, P1, index::HILL_GIANT), None);
}
