//! Brazen Bluff — {R}{R} — Instant
//! Give up your spell, or watch a free one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9ac20f38-adc4-40a9-95c9-bbdc689b928b")
}

/// P1's bolt is answered with the bluff; P1 gives the bolt up if `fold`, and P0
/// takes `free` if anything is offered. Returns the engine, the bolt and what
/// was offered.
fn bluff(fold: bool) -> (Engine<RegistryLookup>, ObjectId, Vec<Vec<ObjectId>>) {
    let (bolt, study, bears) = (
        index::LIGHTNING_BOLT,
        index::DIVINATION,
        index::GRIZZLY_BEARS,
    );
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), study, bears, index::SWAMP],
        &[bolt],
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::pass_once(&mut e);
    let spell = in_hand(&e, P1, bolt).unwrap();
    cast_with_floating(&mut e, P1, bolt);
    kit::aim(&mut e, &[], &[P0]);
    kit::pass_once(&mut e);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[spell], &[]);
    let study = in_hand(&e, P0, study).unwrap();
    let mut offers = Vec::new();
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::YesNo { player, .. } => {
            assert_eq!(*player, P1, "that player decides");
            Some(PlayerAction::YesNo(fold))
        }
        Pending::ChooseCards {
            player, options, ..
        } => {
            assert_eq!(*player, P0);
            offers.push(options.clone());
            Some(PlayerAction::ChooseObjects {
                objects: vec![study],
            })
        }
        _ => None,
    });
    (e, spell, offers)
}

/// "That player may exile it."
#[test]
fn a_spell_given_up_is_the_whole_effect() {
    let (e, spell, offers) = bluff(true);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
    assert!(offers.is_empty());
    assert_eq!(kit::cards_in_hand(&e, P0), 3);
}

/// "If they don't, you may cast a noncreature spell from your hand without
/// paying its mana cost." The creature and the land are no such spells, and the
/// bolt that was kept still strikes.
#[test]
fn a_spell_kept_is_answered_with_a_free_one() {
    let (e, spell, offers) = bluff(false);
    assert_eq!(kit::zone_of(&e, spell), Zone::Graveyard);
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].len(), 1, "no creature and no land");
    assert_eq!(kit::cards_in_hand(&e, P0), 2 + 2, "two cards drawn");
}
