//! The Council of Four — {3}{W}{U} — Legendary Creature — Human Noble (0/8)
//! It watches the second card and the second spell of whoever has the turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::token_helpers::named;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3dfb006f-6620-4602-ac3c-d40a5a15a981")
}

/// "Whenever a player draws their second card during their turn, you draw a
/// card." Divination's two cards hold exactly one second card.
#[test]
fn the_second_card_of_a_turn_is_one_more_for_you() {
    let divination = index::DIVINATION;
    let mut e = kit::game_now(SEED, &[card()], &[], &[divination], &[]);
    let held = kit::cards_in_hand(&e, P0);
    let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 2)];
    kit::float(&mut e, P0, &mana);
    kit::cast_at(&mut e, P0, divination, &[], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), held - 1 + 2 + 1);
}

/// "Whenever a player casts their second spell during their turn, you create a
/// 2/2 white Knight creature token." Yours and theirs alike, not the third,
/// and not a spell cast during another player's turn.
#[test]
fn the_second_spell_of_a_players_own_turn_is_a_knight_for_you() {
    let (memnite, ornithopter) = (index::MEMNITE, index::ORNITHOPTER);
    let mine = [memnite; 3];
    let theirs = [ornithopter, ornithopter];
    let mut e = kit::game_now(SEED, &[card()], &[], &mine, &theirs);
    for knights in [0, 1, 1] {
        kit::cast_at(&mut e, P0, memnite, &[], &[]);
        assert_eq!(named(&e, "Knight").len(), knights);
    }
    kit::next_main(&mut e, P1);
    for knights in [1, 2] {
        kit::cast_at(&mut e, P1, ornithopter, &[], &[]);
        assert_eq!(named(&e, "Knight").len(), knights);
    }
    for knight in named(&e, "Knight") {
        assert_eq!(e.state().object(knight).unwrap().controller, P0);
        assert_eq!(pt(&e, knight), (2, 2));
    }
}
