//! `cards/instants/mv_3/bant_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "324889d6-c857-41ed-bb60-408809fc9964"
fn bant_charm() -> CardIndex {
    card_index("324889d6-c857-41ed-bb60-408809fc9964")
}

/// Bant Charm (`{G}{W}{U}`): mode 0 destroys target artifact; mode 1 puts
/// target creature on the bottom of its owner's library.
#[test]
fn bant_charm_destroys_artifact_or_tucks_creature() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SOL_RING, index::GRIZZLY_BEARS],
        &[bant_charm(), bant_charm()],
        &[],
    );
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let p1_lib_before = library_size(&engine, P1);

    // Mode 0: destroy target artifact.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Green, 1),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
        ],
    );
    lk::cast_modal(&mut engine, P0, bant_charm(), 0, 0, &[ring], &[]);
    assert_eq!(lk::zone_of(&engine, ring), Zone::Graveyard);

    // Mode 1: put target creature on bottom of owner's library.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Green, 1),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
        ],
    );
    lk::cast_modal(&mut engine, P0, bant_charm(), 1, 0, &[bears], &[]);
    assert_eq!(lk::zone_of(&engine, bears), Zone::Library);
    assert_eq!(library_size(&engine, P1), p1_lib_before + 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(P1)).first(),
        Some(&bears),
        "creature placed on the bottom of P1's library"
    );
}

/// Bant Charm (`{G}{W}{U}`): mode 2 counters target instant spell.
#[test]
fn bant_charm_counters_instant_spell() {
    let mut engine = lk::game(SEED, &[], &[], &[bant_charm()], &[index::SHOCK]);
    reach_their_main_phase(&mut engine, P1);

    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Green, 1),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
        ],
    );
    lk::cast_modal(&mut engine, P0, bant_charm(), 2, 0, &[shock_id], &[]);

    assert_eq!(lk::zone_of(&engine, shock_id), Zone::Graveyard);
    assert_eq!(lk::life(&engine, P0), 20, "countered Shock dealt no damage");
}
