//! `instants/mv_6/aethersnatch.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Rebound asks whether the spell was cast from the hand of the player who
/// controls it as it resolves (CR 109.5, 702.88a). Survival Cache, taken over,
/// does its work for the new controller and goes to its owner's graveyard.
#[test]
fn a_stolen_spell_does_not_rebound() {
    // COMPAT(rules_revision 10): an older game let any hand do.
    for (revision, zone) in [
        (9, Zone::Exile),
        (baylee_core::preset::RULES_REVISION, Zone::Graveyard),
    ] {
        let mut e = Duel::new(SEED, plains())
            .hand(0, &[index::SURVIVAL_CACHE])
            .hand(1, &[index::AETHERSNATCH])
            .at_revision(revision)
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let cache = in_hand(&e, P0, index::SURVIVAL_CACHE).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        cast_with_floating(&mut e, P0, index::SURVIVAL_CACHE);
        kit::pass_once(&mut e);
        kit::float(&mut e, P1, &[(ManaColor::Blue, 6)]);
        kit::cast_at(&mut e, P1, index::AETHERSNATCH, &[cache], &[]);
        assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 22));
        assert_eq!(kit::zone_of(&e, cache), zone, "revision {revision}");
        assert_eq!(e.state().object(cache).unwrap().owner, P0);
    }
}

/// Without a thief it rebounds as it says.
#[test]
fn a_spell_from_its_controllers_hand_rebounds() {
    let mut e = kit::game_now(SEED, &[], &[], &[index::SURVIVAL_CACHE], &[]);
    let cache = in_hand(&e, P0, index::SURVIVAL_CACHE).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, index::SURVIVAL_CACHE);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit::life(&e, P0), 22);
    assert_eq!(kit::zone_of(&e, cache), Zone::Exile);
}
