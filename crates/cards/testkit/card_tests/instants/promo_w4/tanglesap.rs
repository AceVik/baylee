//! `cards/instants/mv_2/tanglesap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "a533df83-782f-4f77-a0be-312ae56f6447"
fn tanglesap() -> CardIndex {
    card_index("a533df83-782f-4f77-a0be-312ae56f6447")
}

/// Tanglesap (`{1}{G}`): prevents combat damage dealt by creatures without
/// trample, lets creatures with trample deal combat damage normally, and does
/// not prevent noncombat damage from creatures without trample.
#[test]
fn tanglesap_prevents_non_trample_combat_damage_only() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[
            index::GRIZZLY_BEARS,
            index::WAR_MAMMOTH,
            index::PRODIGAL_SORCERER,
        ],
        &[tanglesap()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let mammoth = lk::obj(&engine, P1, index::WAR_MAMMOTH);

    // P1 attacks with Bears (2/2, no trample) and War Mammoth (3/3, trample).
    reach_their_main_phase(&mut engine, P1);
    let _ = lk::attack(&mut engine, &[bears, mammoth]);
    lk::block(&mut engine, &[]);
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P0, tanglesap());
    lk::settle(&mut engine);
    lk::through_combat(&mut engine);

    assert_eq!(
        lk::life(&engine, P0),
        17,
        "only War Mammoth's 3 trample damage got through (Bears' 2 prevented)"
    );

    // Noncombat damage from non-trample Prodigal Sorcerer is NOT prevented.
    lk::use_ability(&mut engine, P1, index::PRODIGAL_SORCERER, 0, &[], &[P0]);
    assert_eq!(lk::life(&engine, P0), 16);
}
