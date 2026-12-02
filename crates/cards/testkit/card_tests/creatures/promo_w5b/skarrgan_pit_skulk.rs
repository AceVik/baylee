//! `crates/cards/sets/2006/src/gpt/skarrgan_pit_skulk.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn skarrgan_pit_skulk() -> CardIndex {
    card_index("e2ce99b9-7098-4de1-95bf-609bd448848d")
}

/// Skarrgan Pit-Skulk ({G} 1/1 Human Warrior):
/// "Bloodthirst 1."
/// "Creatures with power less than this creature's power can't block it."
#[test]
fn skarrgan_pit_skulk_bloodthirst_1_evades_smaller_blockers() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::MERFOLK_OF_THE_PEARL_TRIDENT, index::GRIZZLY_BEARS],
        &[index::LIGHTNING_BOLT, skarrgan_pit_skulk()],
        &[],
    );
    let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Green, 1)],
    );
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    lk::cast_at(&mut e, lk::P0, skarrgan_pit_skulk(), &[], &[]);

    let skulk = lk::obj(&e, lk::P0, skarrgan_pit_skulk());
    assert_eq!(counters_on(&e, skulk, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, skulk), (2, 2));

    // Next turn: power-1 Merfolk cannot block power-2 Pit-Skulk; power-2 Bears can.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[skulk]);
    assert!(
        !lk::may_block(&offer, merfolk, skulk),
        "power 1 < Pit-Skulk power 2 -> cannot block"
    );
    assert!(
        lk::may_block(&offer, bears, skulk),
        "power 2 == Pit-Skulk power 2 -> can block"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}
