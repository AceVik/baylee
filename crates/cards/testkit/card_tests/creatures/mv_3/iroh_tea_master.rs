//! Iroh, Tea Master — {1}{R}{W} — Legendary Creature — Human Citizen Ally (2/2)
//! Every gift across the table makes the next guest stronger.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_card_testkit::card_tests::token_helpers::named;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("87adda41-113b-4126-8978-25a258b31bdd")
}

/// One beginning of combat on P0's turn: `gift` goes to P1 if `give`.
fn at_the_table(e: &mut Engine<RegistryLookup>, gift: ObjectId, give: bool) {
    let mut asked = 0;
    drive(
        e,
        |e| {
            e.state().turn.phase == Phase::Combat
                && stack_is_empty(e)
                && matches!(e.pending(), Pending::Priority { .. })
        },
        |_, pending| match pending {
            Pending::ChooseTargets {
                options,
                player_options,
                ..
            } => {
                let player = !player_options.is_empty();
                assert!(player || options.contains(&gift));
                Some(PlayerAction::ChooseTargets {
                    objects: if player { vec![] } else { vec![gift] },
                    players: if player { vec![P1] } else { vec![] },
                })
            }
            Pending::YesNo { player, .. } => {
                assert_eq!(*player, P0);
                asked += 1;
                Some(PlayerAction::YesNo(give))
            }
            _ => None,
        },
    );
    assert_eq!(asked, 1);
}

/// "When Iroh enters, create a Food token." and "At the beginning of combat on
/// your turn, you may have target opponent gain control of target permanent you
/// control. When you do, create a 1/1 white Ally creature token. Put a +1/+1
/// counter on that token for each permanent you own that your opponents
/// control." The second gift finds the first one still over there.
#[test]
fn each_gift_brings_an_ally_who_counts_all_of_them() {
    let ring = index::SOL_RING;
    let mut e = kit::game_now(SEED, &[ring], &[], &[card()], &[]);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::White, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let food = named(&e, "Food");
    assert_eq!(food.len(), 1);
    at_the_table(&mut e, food[0], true);
    assert_eq!(e.state().object(food[0]).unwrap().controller, P1);
    let first = named(&e, "Ally");
    assert_eq!(first.len(), 1);
    assert_eq!(pt(&e, first[0]), (2, 2));

    kit::next_main(&mut e, P0);
    let stone = kit::obj(&e, P0, ring);
    at_the_table(&mut e, stone, true);
    assert_eq!(e.state().object(stone).unwrap().controller, P1);
    let allies = named(&e, "Ally");
    assert_eq!(allies.len(), 2);
    let second = *allies.iter().find(|id| **id != first[0]).unwrap();
    assert_eq!(pt(&e, second), (3, 3));
    assert_eq!(pt(&e, first[0]), (2, 2), "that token alone");
}

/// The offer is an offer.
#[test]
fn nothing_given_brings_nobody() {
    let ring = index::SOL_RING;
    let mut e = kit::game_now(SEED, &[card(), ring], &[], &[], &[]);
    let stone = kit::obj(&e, P0, ring);
    at_the_table(&mut e, stone, false);
    assert_eq!(e.state().object(stone).unwrap().controller, P0);
    assert!(named(&e, "Ally").is_empty());
}
