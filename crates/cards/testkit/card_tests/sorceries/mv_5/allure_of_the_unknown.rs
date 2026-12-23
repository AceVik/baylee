//! Allure of the Unknown — {3}{B}{R} — Sorcery
//! Five cards for you, and the sixth goes to whoever you let look.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("252d9b25-45a1-40ca-b563-4cdefc791a44")
}

/// Turns over a Bolt, a Giant and four Forests; the opponent exiles the Bolt and
/// casts it or not. Returns the Bolt and the Giant.
fn reveal(cast_it: bool) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (giant, bolt) = (index::HILL_GIANT, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), giant, bolt], &[]);
    let bolt = kit::put_on_top(&mut e, P0, bolt);
    let giant = kit::put_on_top(&mut e, P0, giant);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    cast_with_floating(&mut e, P0, card());
    let mut asked = 0;
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::ChoosePlayer { player, options } => {
            assert_eq!((*player, options.as_slice()), (P0, &[P1][..]));
            Some(PlayerAction::ChoosePlayer(P1))
        }
        Pending::ChooseCards {
            player,
            options,
            min,
            ..
        } => {
            assert_eq!(*player, P1, "the opponent picks and the opponent casts");
            asked += 1;
            if asked == 1 {
                assert_eq!((*min, options.len()), (1, 2), "the two nonland cards");
                return Some(PlayerAction::ChooseObjects {
                    objects: vec![bolt],
                });
            }
            assert_eq!((*min, options.as_slice()), (0, &[bolt][..]));
            Some(PlayerAction::ChooseObjects {
                objects: if cast_it { vec![bolt] } else { vec![] },
            })
        }
        Pending::ChooseTargets { player, .. } => {
            assert_eq!(*player, P1);
            Some(PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![P0],
            })
        }
        _ => None,
    });
    assert_eq!(asked, 2);
    (e, bolt, giant)
}

/// "Reveal the top six cards of your library. An opponent exiles a nonland card
/// from among them, then you put the rest into your hand. That opponent may cast
/// the exiled card without paying its mana cost."
#[test]
fn the_opponent_casts_the_bolt_and_you_keep_five() {
    let (e, bolt, giant) = reveal(true);
    assert_eq!(kit::life(&e, P0), 17);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, giant), Zone::Hand);
    assert_eq!(kit::cards_in_hand(&e, P0), 5);
}

/// Left uncast it stays in exile, and it is not offered again.
#[test]
fn a_card_that_is_not_cast_stays_exiled() {
    let (mut e, bolt, _) = reveal(false);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Exile);
    assert_eq!(kit::life(&e, P0), 20);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(!priority_offer(&e).castable.contains(&bolt));
}
