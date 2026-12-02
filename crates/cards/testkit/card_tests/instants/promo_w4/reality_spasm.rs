//! `cards/instants/mv_2/reality_spasm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "34a2fc4c-ab56-4ecd-95d9-04316046843c"
fn reality_spasm() -> CardIndex {
    card_index("34a2fc4c-ab56-4ecd-95d9-04316046843c")
}

/// Reality Spasm (`{X}{U}{U}`): mode 0 taps X target permanents; mode 1 untaps
/// X target permanents.
#[test]
fn reality_spasm_taps_or_untaps_x_target_permanents() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::SOL_RING],
        &[reality_spasm(), reality_spasm()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let ring = lk::obj(&engine, P1, index::SOL_RING);

    // Mode 0 with X = 2 ({2}{U}{U}): tap both Grizzly Bears and Sol Ring.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 4)]);
    lk::cast_modal(&mut engine, P0, reality_spasm(), 0, 2, &[bears, ring], &[]);
    assert!(lk::tapped(&engine, bears));
    assert!(lk::tapped(&engine, ring));

    // Mode 1 with X = 2 ({2}{U}{U}): untap both permanents.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 4)]);
    lk::cast_modal(&mut engine, P0, reality_spasm(), 1, 2, &[bears, ring], &[]);
    assert!(!lk::tapped(&engine, bears));
    assert!(!lk::tapped(&engine, ring));
}
