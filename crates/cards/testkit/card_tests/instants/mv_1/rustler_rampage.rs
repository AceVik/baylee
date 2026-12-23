//! Rustler Rampage: both of its costs, both of its effects.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ef0c0f28-e1ee-42a1-9878-95a0ceb0a9fa")
}

/// "Untap all creatures target player controls" and "Target creature gains
/// double strike until end of turn", each for {1}.
#[test]
fn an_attacker_untaps_and_strikes_twice() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    strike(&mut e, &[mine]);
    assert!(kit::tapped(&e, mine));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    loop {
        match e.pending().clone() {
            Pending::ChooseCastMode { .. } => {
                let both = choose_cast_kind(&e, CastModeKind::Modes(0b11));
                e.apply(P0, PlayerAction::ChooseMode(both)).unwrap();
            }
            Pending::ChooseTargets { options, .. } if options.is_empty() => {
                kit::aim(&mut e, &[], &[P0]);
            }
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[mine], &[]),
            _ => break,
        }
    }
    assert_eq!(
        kit::pool_total(&e, P0),
        0,
        "one white, and one more for each choice"
    );
    kit::settle(&mut e);
    assert!(!kit::tapped(&e, mine));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 16);
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}
