//! `crates/cards/sets/2006/src/gpt/vertigo_spawn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn vertigo_spawn() -> CardIndex {
    card_index("c1b8cfe9-e8fc-4321-94ce-86ab1f1ae2d0")
}

/// Vertigo Spawn ({1}{U} 0/3 Illusion):
/// "Defender."
/// "Whenever this creature blocks a creature, tap that creature. That creature
/// doesn't untap during its controller's next untap step."
#[test]
fn vertigo_spawn_defends_and_taps_and_freezes_blocked_creature() {
    let mut e = lk::game(
        SEED,
        &[vertigo_spawn()],
        &[index::STANDING_TROOPS],
        &[],
        &[],
    );
    let spawn = lk::obj(&e, lk::P0, vertigo_spawn());
    let troops = lk::obj(&e, lk::P1, index::STANDING_TROOPS);

    assert!(keywords(&e, spawn).contains(KeywordSet::DEFENDER));
    assert!(!lk::attackers_offered(&mut e).contains(&spawn));

    // P1 attacks with Vigilance 1/4 Standing Troops (stays untapped when attacking).
    // Blocking with Vertigo Spawn taps Standing Troops and suppresses its next untap step.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[troops]);
    assert!(
        !lk::tapped(&e, troops),
        "Vigilance attacker starts untapped"
    );
    assert!(lk::may_block(&offer, spawn, troops));
    lk::block(&mut e, &[(spawn, troops)]);
    lk::through_combat(&mut e);

    assert!(
        lk::tapped(&e, troops),
        "blocking trigger tapped Standing Troops"
    );

    // Through P1's next untap step, Standing Troops remains tapped.
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(
        lk::tapped(&e, troops),
        "does not untap during its controller's next untap step"
    );

    // On P1's following untap step, Standing Troops untaps normally.
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!lk::tapped(&e, troops), "untaps on the turn after");
}
