//! Urza Assembles the Titans: a planeswalker found, put in place and used
//! twice.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0d406496-e1c3-4e1c-976c-618d5ad67d0b")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// Casts the Saga and begins with `chapter`; the chapter waits on the stack.
fn read_ahead(e: &mut Engine<RegistryLookup>, chapter: u32) {
    kit::float(e, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(e, P0, card());
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseNumber { .. }));
    e.apply(P0, PlayerAction::ChooseNumber(chapter)).unwrap();
}

fn at_rest(e: &Engine<RegistryLookup>) -> bool {
    stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. })
}

/// "I — Scry 4, then you may reveal the top card of your library. If a
/// planeswalker card is revealed this way, put it into your hand."
#[test]
fn chapter_one_finds_a_planeswalker() {
    for (top, found) in [(index::AJANI_RESOLUTE, true), (index::SOL_RING, false)] {
        let mut e = kit::game_now(SEED, &[], &[], &[card(), top], &[]);
        let top = kit::put_on_top(&mut e, P0, top);
        read_ahead(&mut e, 1);
        wk::drive(&mut e, at_rest, |_, pending| match pending {
            Pending::Arrange { cards, .. } => {
                assert_eq!((cards.len(), cards[0]), (4, top));
                Some(look_answer(cards, &[]))
            }
            Pending::YesNo { .. } => Some(PlayerAction::YesNo(true)),
            _ => None,
        });
        let zone = if found { Zone::Hand } else { Zone::Library };
        assert_eq!(kit::zone_of(&e, top), zone);
    }
}

/// "II — You may put a planeswalker card with mana value 6 or less from your
/// hand onto the battlefield." Kaya, Intangible Slayer costs seven.
#[test]
fn chapter_two_puts_one_of_six_or_less_in_place() {
    let kaya = index::KAYA_INTANGIBLE_SLAYER;
    let hand = [card(), index::AJANI_RESOLUTE, kaya, index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    read_ahead(&mut e, 2);
    let ajani = in_hand(&e, P0, index::AJANI_RESOLUTE).unwrap();
    wk::drive(&mut e, at_rest, |_, pending| match pending {
        Pending::ChooseCards { options, .. } => {
            assert_eq!(options, &[ajani]);
            Some(PlayerAction::ChooseObjects {
                objects: vec![ajani],
            })
        }
        Pending::YesNo { .. } => Some(PlayerAction::YesNo(true)),
        _ => None,
    });
    assert_eq!(kit::zone_of(&e, ajani), Zone::Battlefield);
    assert_eq!(wk::loyalty(&e, ajani), 2);
}

/// "III — You may activate the loyalty abilities of planeswalkers you control
/// twice this turn rather than only once." Ajani's 0 is used twice, not three
/// times, and once in the next turn.
#[test]
fn chapter_three_lets_each_be_used_twice_this_turn() {
    let ajani = index::AJANI_RESOLUTE;
    let mut e = kit::game_now(SEED, &[ajani], &[], &[card()], &[]);
    let ajani = kit::obj(&e, P0, ajani);
    read_ahead(&mut e, 3);
    kit::settle(&mut e);
    for used in 0..3 {
        let offered = wk::offered(&e, ajani).contains(&1);
        assert_eq!(offered, used < 2, "after {used} uses");
        if offered {
            wk::activate_object(&mut e, P0, ajani, 1);
            kit::settle(&mut e);
        }
    }
    kit::next_main(&mut e, P0);
    wk::activate_object(&mut e, P0, ajani, 1);
    kit::settle(&mut e);
    assert!(!wk::offered(&e, ajani).contains(&1), "once again");
}
