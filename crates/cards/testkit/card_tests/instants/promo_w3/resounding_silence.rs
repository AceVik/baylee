//! `cards/instants/mv_4/resounding_silence.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "6eefa487-1542-4d24-80bd-4893d9d908c8"
fn resounding_silence() -> CardIndex {
    card_index("6eefa487-1542-4d24-80bd-4893d9d908c8")
}

/// Resounding Silence (`{3}{W}`): casting exiles target attacking creature;
/// cycling (`{5}{G}{W}{U}`) exiles up to two target attacking creatures and
/// draws a card.
#[test]
fn resounding_silence_exiles_one_on_cast_and_up_to_two_on_cycle() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SERRA_ANGEL, index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[resounding_silence(), resounding_silence()],
        &[],
    );
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    // Not castable outside combat when no creature is attacking.
    lk::float(&mut engine, P0, &[(ManaColor::White, 4)]);
    assert!(!lk::castable(&engine, P0, resounding_silence()));

    // P1 attacks with all three creatures.
    reach_their_main_phase(&mut engine, P1);
    let _ = lk::attack(&mut engine, &[angel, bears, giant]);
    lk::block(&mut engine, &[]);
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);

    // Direct cast: exiles attacking Serra Angel.
    lk::float(&mut engine, P0, &[(ManaColor::White, 4)]);
    lk::cast_at(&mut engine, P0, resounding_silence(), &[angel], &[]);
    assert_eq!(lk::zone_of(&engine, angel), Zone::Exile);

    // Pass active player P1's priority so P0 can cycle in DeclareBlockers.
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);
    let lib_before = library_size(&engine, P0);

    // Cycling ({5}{G}{W}{U}): exiles both remaining attackers and draws 1.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Green, 6),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
        ],
    );
    activate(&mut engine, P0, resounding_silence(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[bears, giant], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, bears), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, giant), Zone::Exile);
    assert_eq!(library_size(&engine, P0), lib_before - 1);
}
