//! March of Wretched Sorrow: black cards exiled from hand for {2} each, X
//! damage and X life.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6e638332-fba1-4e91-9237-fdff23826640")
}

/// One black card and {B}: X is 2. "Deals X damage to target creature or
/// planeswalker and you gain X life."
#[test]
fn a_black_card_pays_two_of_x() {
    let ritual = index::DARK_RITUAL;
    let hand = [card(), ritual, index::SAVANNAH_LIONS];
    let mut e = kit::game_now(SEED, &[], &[index::GRIZZLY_BEARS], &hand, &[]);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let named = in_hand(&e, P0, ritual).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    let before = kit::life(&e, P0);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    let (_, prompt, count, options) = pay::asked(&e);
    assert_eq!((prompt, count), (ChoicePrompt::CostExile, (0, 1)));
    assert_eq!(options, [named], "the white card is not offered");
    kit::choose(&mut e, &[named]);
    pay::say(&mut e, 2);
    kit::aim(&mut e, &[bears], &[]);
    pay::is_cast(&e, P0, spell);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), before + 2);
    assert_eq!(kit::zone_of(&e, named), Zone::Exile);
}

/// The spell countered, what was exiled for it stays exiled, and with its
/// target gone it gains no life.
#[test]
fn a_lost_target_gives_no_life_and_no_card_back() {
    let ritual = index::DARK_RITUAL;
    let board = [index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &[], &board, &[card(), ritual], &[index::SHOCK]);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let named = in_hand(&e, P0, ritual).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    let before = kit::life(&e, P0);
    pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    kit::choose(&mut e, &[named]);
    pay::say(&mut e, 2);
    kit::aim(&mut e, &[bears], &[]);
    pay::priority_to(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, index::SHOCK, &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), before, "nothing of it happens");
    assert_eq!(
        kit::zone_of(&e, named),
        Zone::Exile,
        "a cost is not given back"
    );
}
