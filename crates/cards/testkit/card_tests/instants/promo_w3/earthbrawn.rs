//! `cards/instants/mv_2/earthbrawn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "91edf44a-0f46-4936-909a-934e2c4fe176"
fn earthbrawn() -> CardIndex {
    card_index("91edf44a-0f46-4936-909a-934e2c4fe176")
}

/// Earthbrawn (`{1}{G}`): casting gives target creature +3/+3 until end of
/// turn; activating Reinforce 1 (`{1}{G}`, discard) puts a permanent +1/+1
/// counter on target creature.
#[test]
fn earthbrawn_casts_for_plus_three_uot_and_reinforces_for_persistent_counter() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[earthbrawn(), earthbrawn()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);

    // Cast first Earthbrawn on Grizzly Bears -> 5/5 until end of turn.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut engine, P0, earthbrawn(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (5, 5));

    // Activate Reinforce 1 (ability 0 from hand) targeting Savannah Lions.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    activate(&mut engine, P0, earthbrawn(), 0);
    lk::aim(&mut engine, &[lions], &[]);
    lk::settle(&mut engine);

    assert_eq!(counters_on(&engine, lions, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, lions), (3, 2));

    // Next turn: +3/+3 pump expires, +1/+1 counter from Reinforce persists.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(counters_on(&engine, lions, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, lions), (3, 2));
}
