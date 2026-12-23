//! Hurska Sweet-Tooth: a Food for the attack, and the life gained as power.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8d49b6a1-4ae2-4443-a6b3-9ef806cb6fc4")
}

/// "Whenever Hurska attacks, create a Food token."
#[test]
fn the_attack_brings_a_food() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let hurska = kit::obj(&e, P0, card());
    strike(&mut e, &[hurska]);
    kit::settle(&mut e);
    let made = tokens_of(&e, P0);
    assert_eq!(made.len(), 1);
    assert!(
        e.state()
            .object(made[0])
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::ARTIFACT)
    );
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
}

/// "Whenever you gain life, you may pay {G/W}. When you do, target creature
/// gets +X/+X until end of turn, where X is the amount of life you gained."
#[test]
fn the_life_gained_is_the_bonus() {
    let (bears, nectar) = (index::GRIZZLY_BEARS, index::SACRED_NECTAR);
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[nectar], &[]);
    let mine = kit::obj(&e, P0, bears);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, nectar);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::resolve_with(&mut e, &[mine]);
    assert_eq!(kit::life(&e, P0), 24);
    assert_eq!(kit::pool_total(&e, P0), 0, "the hybrid mana was paid");
    assert_eq!(pt(&e, mine), (6, 6), "four life, four more");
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
