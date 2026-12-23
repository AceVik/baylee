//! Surge to Victory — {4}{R}{R} — Sorcery
//! The exiled spell sets the power, and every hit casts it again.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8ea414c1-88cf-46d4-9a54-6dee9847c537")
}

/// "Exile target instant or sorcery card from your graveyard. Creatures you
/// control get +X/+0 until end of turn, where X is that card's mana value.
/// Whenever a creature you control deals combat damage to a player this turn,
/// copy the exiled card. You may cast the copy without paying its mana cost."
/// Two creatures connect, and each of them is one bolt.
#[test]
fn two_hits_are_two_copies() {
    let (bears, elf, bolt) = (
        index::GRIZZLY_BEARS,
        index::LLANOWAR_ELVES,
        index::LIGHTNING_BOLT,
    );
    let mut e = kit::game_now(SEED, &[bears, elf], &[], &[card(), bolt], &[]);
    let spent = kit::into_graveyard(&mut e, P0, bolt);
    let (bears, elf) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, elf));
    let before = kit::life(&e, P1);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 4)],
    );
    kit::cast_at(&mut e, P0, card(), &[spent], &[]);
    assert_eq!(kit::zone_of(&e, spent), Zone::Exile);
    assert_eq!(pt(&e, bears), (3, 2));
    assert_eq!(pt(&e, elf), (2, 1));
    kit::attack(&mut e, &[bears, elf]);
    kit::block(&mut e, &[]);
    let mut copies = 0;
    drive(
        &mut e,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| match pending {
            Pending::ChooseCards { options, .. } => {
                assert_eq!(options.as_slice(), [spent], "what is copied");
                copies += 1;
                Some(PlayerAction::ChooseObjects {
                    objects: options.clone(),
                })
            }
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![P1],
            }),
            _ => None,
        },
    );
    assert_eq!(copies, 2);
    assert_eq!(kit::life(&e, P1), before - 3 - 2 - 3 - 3);
    assert_eq!(kit::zone_of(&e, spent), Zone::Exile);
}
