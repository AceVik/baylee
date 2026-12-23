//! Gluntch, the Bestower — {1}{G}{W} — Legendary Creature — Jellyfish (0/5)
//! Three gifts for three different players.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_card_testkit::card_tests::token_helpers::named;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0222dc7c-459b-4909-a037-72b2eb248599")
}

const P2: PlayerId = PlayerId::new(2);

/// "At the beginning of your end step, choose a player. They put two +1/+1
/// counters on a creature they control. Choose a second player to draw a card.
/// Then choose a third player to create two Treasure tokens." Nobody is offered
/// a second gift, and the creature is the receiver's own choice.
#[test]
fn each_gift_goes_to_another_player() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let rules = baylee_core::preset::HouseRules {
        rules_revision: baylee_core::preset::RULES_REVISION,
        ..baylee_core::preset::HouseRules::default()
    };
    let mut e = Duel::table(SEED, forest(), 3)
        .house_rules(rules)
        .battlefield(0, &[card()])
        .battlefield(1, &[bears, giant])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let (small, big) = (kit::obj(&e, P1, bears), kit::obj(&e, P1, giant));
    let held = [P0, P1, P2].map(|seat| kit::cards_in_hand(&e, seat));
    let mut gifts = 0;
    drive(
        &mut e,
        |e| e.state().turn.step == Step::Cleanup || e.state().turn.active != P0,
        |_, pending| match pending {
            Pending::ChoosePlayer { player, options } => {
                assert_eq!(*player, P0);
                gifts += 1;
                let (left, to): (&[PlayerId], _) = match gifts {
                    1 => (&[P0, P1, P2], P1),
                    2 => (&[P0, P2], P2),
                    _ => panic!("the last player needs no question"),
                };
                assert_eq!(options.as_slice(), left);
                Some(PlayerAction::ChoosePlayer(to))
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                assert_eq!(*player, P1, "they put the counters");
                assert!(options.contains(&small) && options.contains(&big));
                Some(PlayerAction::ChooseObjects { objects: vec![big] })
            }
            _ => None,
        },
    );
    assert_eq!(gifts, 2);
    assert_eq!(pt(&e, big), (5, 5));
    assert_eq!(pt(&e, small), (2, 2));
    let now = [P0, P1, P2].map(|seat| kit::cards_in_hand(&e, seat));
    assert_eq!(now, [held[0], held[1], held[2] + 1]);
    let treasures = named(&e, "Treasure");
    assert_eq!(treasures.len(), 2);
    for id in treasures {
        assert_eq!(e.state().object(id).unwrap().controller, P0);
    }
}
