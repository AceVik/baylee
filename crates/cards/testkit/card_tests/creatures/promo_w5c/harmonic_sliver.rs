//! `cards/sets/2006/src/tsp/harmonic_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn harmonic_sliver() -> CardIndex {
    card_index("1c06c093-18ab-49e6-a82d-38e826d25016")
}

#[test]
fn harmonic_sliver_destroys_artifact_on_own_etb_and_on_subsequent_slivers() {
    let mut e = lk::game(
        SEED,
        &[index::METALLIC_SLIVER],
        &[sol_ring(), mind_stone()],
        &[harmonic_sliver(), plated_sliver()],
        &[],
    );
    let ring = lk::obj(&e, lk::P1, sol_ring());
    let stone = lk::obj(&e, lk::P1, mind_stone());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::White, 3)],
    );
    cast_with_floating(&mut e, lk::P0, harmonic_sliver());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[ring], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, sol_ring()).is_some());

    // Subsequent Sliver entering triggers Harmonic Sliver's granted ETB too.
    cast_with_floating(&mut e, lk::P0, plated_sliver());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[stone], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, mind_stone()).is_some());
}
