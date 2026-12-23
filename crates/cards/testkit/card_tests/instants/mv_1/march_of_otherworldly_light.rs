//! March of Otherworldly Light: white cards exiled from hand for {2} each,
//! and X is what was announced, not what was exiled.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ed06e421-480c-40c8-8c3e-1e466e5327b2")
}

/// "You may exile any number of white cards from your hand. This spell costs
/// {2} less to cast for each card exiled this way."
#[test]
fn two_white_cards_pay_four_of_x() {
    let (lions, knight) = (index::SAVANNAH_LIONS, index::WHITE_KNIGHT);
    let hand = [card(), lions, knight, island()];
    let mut e = kit::game_now(SEED, &[], &[gray_ogre()], &hand, &[lions]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    let lions = in_hand(&e, P0, lions).unwrap();
    let knight = in_hand(&e, P0, knight).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    let (asked, prompt, count, options) = pay::asked(&e);
    assert_eq!(
        (asked, prompt, count),
        (P0, ChoicePrompt::CostExile, (0, 2))
    );
    assert!(
        options.contains(&lions) && options.contains(&knight),
        "white cards of your hand"
    );
    kit::choose(&mut e, &[lions, knight]);
    assert_eq!(
        pay::number(&e).2,
        (0, 4),
        "the two cards and {{W}} pay for X = 4"
    );
    pay::say(&mut e, 4);
    kit::aim(&mut e, &[ogre], &[]);
    pay::is_cast(&e, P0, spell);
    assert_eq!(kit::zone_of(&e, lions), Zone::Exile, "a cost, paid at once");
    assert_eq!(kit::zone_of(&e, knight), Zone::Exile);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
}

/// "With mana value X or less": X is the announced number. The cards exiled
/// take mana off the cost and add nothing to it.
#[test]
fn a_card_exiled_does_not_raise_x() {
    let lions = index::SAVANNAH_LIONS;
    let board = [gray_ogre(), index::SOL_RING, forest()];
    let mut e = kit::game_now(SEED, &[], &board, &[card(), lions], &[]);
    let (ogre, ring) = (
        kit::obj(&e, P1, gray_ogre()),
        kit::obj(&e, P1, index::SOL_RING),
    );
    let named = in_hand(&e, P0, lions).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    kit::choose(&mut e, &[named]);
    pay::say(&mut e, 2);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen, got {:?}", e.pending());
    };
    assert_eq!(
        options,
        [ring],
        "mana value 1; the Ogre's is 3 and a land is none of the three"
    );
    kit::aim(&mut e, &[ring], &[]);
    pay::is_cast(&e, P0, spell);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ring), Zone::Exile);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
}

/// None exiled is a number too, and without a white card nothing is asked.
#[test]
fn it_is_cast_for_its_mana_alone() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[gray_ogre()],
        &[card(), index::SAVANNAH_LIONS],
        &[],
    );
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    kit::choose(&mut e, &[]);
    pay::say(&mut e, 3);
    kit::aim(&mut e, &[ogre], &[]);
    pay::is_cast(&e, P0, spell);
    assert_eq!(kit::cards_in_hand(&e, P0), 1, "the Lions stay in hand");

    let mut e = kit::game_now(SEED, &[], &[gray_ogre()], &[card(), island()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    assert_eq!(pay::number(&e).2, (0, 3), "X is the first question");
}

/// The colored part of the cost is never paid by the cards.
#[test]
fn the_white_mana_is_still_owed() {
    let lions = index::SAVANNAH_LIONS;
    let mut e = kit::game_now(SEED, &[], &[gray_ogre()], &[card(), lions, lions], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    assert!(!kit::castable(&e, P0, card()), "no {{W}}");
}
