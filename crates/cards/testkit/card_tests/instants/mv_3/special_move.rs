//! Special Move — {2}{R} — Instant
//! Two of three moves, and the kick costs the creature that lands it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7564afbb-b29e-4234-a3b2-3354c6f5c90a")
}

/// "Destroy target artifact." with "Target creature you control deals damage
/// equal to its power to any other target. Then sacrifice it." The player is
/// one of the other targets, the creature itself is not, and it is gone after
/// the damage was dealt.
#[test]
fn the_kick_hits_a_player_and_costs_the_creature() {
    let (bears, ring) = (index::GRIZZLY_BEARS, index::SOL_RING);
    let mut e = kit::game_now(SEED, &[bears], &[ring], &[card()], &[]);
    let (kicker, stone) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, ring));
    let before = kit::life(&e, P1);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    // Nothing attacks or blocks, so the second mode has no target.
    let offered = choose_modes(&mut e, P0, 0b101);
    assert_eq!(offered.len(), 1);
    kit::aim(&mut e, &[stone], &[]);
    kit::aim(&mut e, &[kicker], &[]);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        panic!("the damage wants its target, got {:?}", e.pending());
    };
    assert!(!options.contains(&kicker), "any other target");
    assert!(player_options.contains(&P1));
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, stone), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, kicker), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), before - 2);
}

/// "Put two +1/+1 counters on target attacking or blocking creature you
/// control." comes first, so the kick that follows is the stronger for it.
#[test]
fn the_dash_strengthens_the_kick() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears], &[giant], &[card()], &[]);
    let (kicker, foe) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, giant));
    kit::attack(&mut e, &[kicker]);
    kit::block(&mut e, &[]);
    kit::to_step(&mut e, P0, Step::DeclareBlockers);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    choose_modes(&mut e, P0, 0b110);
    kit::aim(&mut e, &[kicker], &[]);
    kit::aim(&mut e, &[kicker], &[]);
    kit::aim(&mut e, &[foe], &[]);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, foe),
        Zone::Graveyard,
        "four damage, not two"
    );
    assert_eq!(kit::zone_of(&e, kicker), Zone::Graveyard);
}
