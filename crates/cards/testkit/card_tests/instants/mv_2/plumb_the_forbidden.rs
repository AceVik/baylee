//! Plumb the Forbidden: a copy for each creature sacrificed, and the
//! creatures are a cost.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b099fc54-cdbc-46cb-b4e4-7c2ca77b115b")
}

/// "You may sacrifice one or more creatures. When you do, copy this spell
/// for each creature sacrificed this way."
#[test]
fn two_creatures_make_two_copies() {
    let board = [index::GRIZZLY_BEARS, index::HILL_GIANT, gray_ogre()];
    let mut e = kit::game_now(SEED, &board, &[index::SERRA_ANGEL], &[card()], &[]);
    let (bears, giant) = (kit::obj(&e, P0, board[0]), kit::obj(&e, P0, board[1]));
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    let (hand, before) = (kit::cards_in_hand(&e, P0) - 1, kit::life(&e, P0));
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    let (asked, prompt, count, options) = pay::asked(&e);
    assert_eq!(
        (asked, prompt, count),
        (P0, ChoicePrompt::CostSacrifice, (0, 3))
    );
    assert_eq!(options.len(), 3, "your creatures only");
    kit::choose(&mut e, &[bears, giant]);
    pay::is_cast(&e, P0, spell);
    assert_eq!(
        kit::zone_of(&e, bears),
        Zone::Graveyard,
        "gone before anything resolves"
    );
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    kit::settle(&mut e);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        hand + 3,
        "the spell and two copies"
    );
    assert_eq!(kit::life(&e, P0), before - 3);
    assert!(on_battlefield(&e, P0, gray_ogre()).is_some());
}

/// None sacrificed is no copy, and without a creature nothing is asked.
#[test]
fn without_a_sacrifice_it_draws_one() {
    let mut e = kit::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    let before = kit::life(&e, P0);
    pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(
        (kit::cards_in_hand(&e, P0), kit::life(&e, P0)),
        (1, before - 1)
    );

    let mut e = kit::game_now(SEED, &[], &[index::SERRA_ANGEL], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    pay::is_cast(&e, P0, spell);
}

/// Countered with its copies on the stack, only the spell is lost; the
/// creature does not come back.
#[test]
fn a_counterspell_leaves_the_copy() {
    let board = [index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &board, &[], &[card()], &[index::COUNTERSPELL]);
    let bears = kit::obj(&e, P0, board[0]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    let before = kit::life(&e, P0);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    kit::choose(&mut e, &[bears]);
    pay::priority_to(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P1, index::COUNTERSPELL, &[spell], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, spell), Zone::Graveyard);
    assert_eq!(
        (kit::cards_in_hand(&e, P0), kit::life(&e, P0)),
        (1, before - 1),
        "the copy's"
    );
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
}
