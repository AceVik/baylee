//! `cards/instants/mv_4/permafrost_trap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "f037b319-e559-42ad-bcfe-d43d07ce05e7"
fn permafrost_trap() -> CardIndex {
    card_index("f037b319-e559-42ad-bcfe-d43d07ce05e7")
}

/// Permafrost Trap (`{2}{U}{U}`, Trap `{U}`): uncastable for `{U}` until an
/// opponent has a green creature enter this turn; then casts for `{U}`, taps
/// up to two creatures, and keeps both tapped through their controller's next
/// untap step.
#[test]
fn permafrost_trap_triggers_on_opponents_green_creature_and_freezes_two() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT, index::SERRA_ANGEL],
        &[permafrost_trap()],
        &[index::GRIZZLY_BEARS],
    );
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);

    // On P1's main phase before any green creature enters, {U} is not enough.
    reach_their_main_phase(&mut engine, P1);
    lk::pass_once(&mut engine);
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    assert!(
        !lk::castable(&engine, P0, permafrost_trap()),
        "trap cost unmet before opponent's green creature enters"
    );

    // P1 casts Grizzly Bears (green creature enters under P1's control).
    reach_their_main_phase(&mut engine, P0);
    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P1, index::GRIZZLY_BEARS);
    lk::settle(&mut engine);
    lk::pass_once(&mut engine);

    // Now P0 can cast Permafrost Trap for {U} targeting both Giant and Angel.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    assert!(lk::castable(&engine, P0, permafrost_trap()));
    cast_with_floating(&mut engine, P0, permafrost_trap());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let trap = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Alternative(_)))
            .expect("Trap alternative cost offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(trap.index).unwrap()),
            )
            .unwrap();
    }
    lk::aim(&mut engine, &[giant, angel], &[]);
    lk::settle(&mut engine);

    assert!(lk::tapped(&engine, giant));
    assert!(lk::tapped(&engine, angel));

    // Advance to P1's NEXT untap/main: both stay tapped!
    reach_their_main_phase(&mut engine, P0);
    reach_their_main_phase(&mut engine, P1);
    assert!(
        lk::tapped(&engine, giant),
        "Hill Giant skipped its next untap step"
    );
    assert!(
        lk::tapped(&engine, angel),
        "Serra Angel skipped its next untap step"
    );

    // On P1's following untap step, both untap normally.
    reach_their_main_phase(&mut engine, P0);
    reach_their_main_phase(&mut engine, P1);
    assert!(!lk::tapped(&engine, giant));
    assert!(!lk::tapped(&engine, angel));
}
