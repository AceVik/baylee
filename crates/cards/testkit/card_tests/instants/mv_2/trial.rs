//! Trial // Error: the creatures fighting one creature leave, or a
//! multicolored spell is countered.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a40bebe3-6f00-4754-9f70-351055e3b524")
}

/// Casts a half of the card in player 0's hand: 0 is the first.
#[track_caller]
fn cast_half(e: &mut Engine<RegistryLookup>, face: usize) {
    cast_with_floating(e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let half = choose_cast_kind(e, CastModeKind::Face(face));
        e.apply(P0, PlayerAction::ChooseMode(half)).unwrap();
    }
}

/// "Return all creatures blocking or blocked by target creature to their
/// owner's hand."
#[test]
fn trial_returns_every_blocker_of_the_target() {
    let (bears, ogre, giant) = (index::GRIZZLY_BEARS, index::GRAY_OGRE, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears, ogre], &[giant, giant, bears], &[card()], &[]);
    let (attacker, other) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre));
    let giants = all_on_battlefield(&e, P1, giant);
    let guard = kit::obj(&e, P1, bears);
    kit::attack(&mut e, &[attacker, other]);
    kit::block(
        &mut e,
        &[(giants[0], attacker), (giants[1], attacker), (guard, other)],
    );
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Blue, 1)]);
    cast_half(&mut e, 0);
    kit::aim(&mut e, &[attacker], &[]);
    kit::settle(&mut e);
    for id in giants {
        assert_eq!(kit::zone_of(&e, id), Zone::Hand);
    }
    assert_eq!(kit::zone_of(&e, attacker), Zone::Battlefield);
    assert_eq!(
        kit::zone_of(&e, guard),
        Zone::Battlefield,
        "it blocks another creature"
    );
}

/// "Counter target multicolored spell."
#[test]
fn error_counters_a_multicolored_spell_only() {
    let (wing, bolt) = (index::AZORIUS_FIRST_WING, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), wing, bolt], &[]);
    let spell = in_hand(&e, P0, wing).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::announce(&mut e, P0, bolt, 0, 0, &[], &[P1]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    assert!(
        !kit::castable(&e, P0, card()),
        "Lightning Bolt has one color"
    );
    kit::settle(&mut e);

    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, wing);
    if kit::pool_of(&e, P0, ManaColor::Black) == 0 {
        kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    }
    cast_half(&mut e, 1);
    kit::aim(&mut e, &[spell], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, spell), Zone::Graveyard);
}
