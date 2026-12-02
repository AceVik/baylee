//! `cards/instants/mv_1/veteran_s_reflexes.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "efee0ca0-0897-4972-99c4-432561b6e9f8"
fn veteran_s_reflexes() -> CardIndex {
    card_index("efee0ca0-0897-4972-99c4-432561b6e9f8")
}

/// Veteran's Reflexes (`{W}`): gives target creature +1/+1 until end of turn
/// and untaps it, reverting its P/T after cleanup.
#[test]
fn veteran_s_reflexes_pumps_plus_1_1_uot_and_untaps_target_creature() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[veteran_s_reflexes()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    // Attack with Grizzly Bears so it becomes tapped.
    let _ = lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert!(lk::tapped(&engine, bears));

    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut engine, P0, veteran_s_reflexes(), &[bears], &[]);

    assert!(
        !lk::tapped(&engine, bears),
        "Veteran's Reflexes untapped Bears"
    );
    assert_eq!(pt(&engine, bears), (3, 3));

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
}
