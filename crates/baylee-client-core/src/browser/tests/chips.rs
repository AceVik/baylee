//! The quick filters over a list, and what is new in a pile.

use super::super::chips::Chip;
use super::super::seen::Seen;
use super::*;
use crate::deckbuilder::Group as Kind;
use baylee_core::color::ColorSet;

/// Six creatures, four instants and two lands, of cost 0 to 5.
fn pile() -> Vec<PublicObject> {
    (0..12u32)
        .map(|at| {
            let mut card = printed(10 + at, 0, &format!("Card {at}"), at as u16);
            card.types = match at {
                0..6 => TypeSet::CREATURE,
                6..10 => TypeSet::INSTANT,
                _ => TypeSet::LAND,
            };
            card.mana_value = if at < 10 { at % 6 } else { 0 };
            card.colors = if at.is_multiple_of(2) && at < 10 {
                ColorSet::of(Color::Red)
            } else {
                ColorSet::EMPTY
            };
            card
        })
        .collect()
}

fn looking_at(pile: Vec<PublicObject>) -> (PlayerView, Browser) {
    let view = ViewBuilder::new(2).with_graveyard(0, pile).build();
    let mut browser = Browser::new();
    browser.open_at(BrowseZone::Graveyard(me()));
    (view, browser)
}

/// A chip says how many cards it leaves, and leaves that many: what it counts
/// and what its word finds are one thing.
#[test]
fn every_chip_leaves_the_cards_it_counts() {
    let (view, mut browser) = looking_at(pile());
    let fresh = |_: BrowseZone, card: ObjectId| card == obj(11) || card == obj(12);
    let castable = |card: ObjectId| card == obj(16);
    let names = Names {
        castable: &castable,
        fresh: &fresh,
        ..Names::projected()
    };
    browser.show_every_chip();
    let chips = browser.chips(&view, None, names, false);
    assert_eq!(chips.more, 0);
    let said: Vec<Chip> = chips.drawn.iter().map(|offer| offer.chip).collect();
    assert_eq!(
        said,
        [
            Chip::Castable,
            Chip::Fresh,
            Chip::Kind(Kind::Creature),
            Chip::Kind(Kind::Instant),
            Chip::Kind(Kind::Land),
            Chip::Cost(1),
            Chip::Colour(Some(Color::Red)),
            Chip::Colour(None),
        ]
    );
    for offer in chips.drawn {
        let mut pressed = browser.clone();
        pressed.press_chip(offer.chip);
        assert_eq!(pressed.filter(), offer.chip.word());
        let left = pressed.rows(&view, None, names).len();
        assert_eq!(left, offer.cards, "{:?}", offer.chip);
        let on = pressed.chips(&view, None, names, false);
        let again = on.drawn.iter().find(|it| it.chip == offer.chip);
        assert!(again.is_some_and(|it| it.on), "{:?}", offer.chip);
        pressed.press_chip(offer.chip);
        assert_eq!(pressed.filter(), "", "{:?}", offer.chip);
    }
}

/// Two kinds are "either", a cost beside them is "and", and a second cost
/// takes the place of the first. What was typed stays.
#[test]
fn chips_go_into_the_text_a_player_could_have_typed() {
    let (view, mut browser) = looking_at(pile());
    browser.set_filter("card");
    browser.press_chip(Chip::Kind(Kind::Creature));
    browser.press_chip(Chip::Kind(Kind::Land));
    assert_eq!(browser.filter(), "card (t:creature or t:land)");
    assert_eq!(browser.rows(&view, None, Names::projected()).len(), 8);
    browser.press_chip(Chip::Cost(3));
    browser.press_chip(Chip::Cost(1));
    assert_eq!(browser.filter(), "card (t:creature or t:land) mv<=1");
    browser.press_chip(Chip::Kind(Kind::Creature));
    assert_eq!(browser.filter(), "card t:land mv<=1");
    browser.press_chip(Chip::Cost(1));
    browser.press_chip(Chip::Kind(Kind::Land));
    assert_eq!(browser.filter(), "card");
}

#[test]
fn a_short_list_has_no_chips_and_a_long_one_says_how_many_more() {
    let (view, browser) = looking_at(pile().into_iter().take(8).collect());
    let names = Names::projected();
    assert!(browser.chips(&view, None, names, false).drawn.is_empty());
    let (view, mut browser) = looking_at(pile());
    let phone = browser.chips(&view, None, names, true);
    assert_eq!((phone.drawn.len(), phone.more), (4, 2));
    // One that is on is drawn wherever it stands.
    browser.press_chip(Chip::Colour(None));
    let phone = browser.chips(&view, None, names, true);
    assert_eq!((phone.drawn.len(), phone.more), (5, 1));
}

/// A pile looked at for the first time has nothing new in it; what comes
/// while it is shut is new until it was looked at again.
#[test]
fn what_came_since_the_last_look_is_new() {
    let zone = BrowseZone::Graveyard(me());
    let (view, mut browser) = looking_at(pile().into_iter().take(3).collect());
    let mut seen = Seen::default();
    seen.follow(&browser, &view);
    assert!(!seen.is_new(zone, obj(10)));
    browser.close();
    assert!(seen.follow(&browser, &view), "the pile is written down");
    let (later, _) = looking_at(pile().into_iter().take(5).collect());
    seen.follow(&browser, &later);
    browser.open_at(zone);
    seen.follow(&browser, &later);
    let new: Vec<bool> = (10..15).map(|id| seen.is_new(zone, obj(id))).collect();
    assert_eq!(new, [false, false, false, true, true]);
    browser.close();
    seen.follow(&browser, &later);
    assert!(!seen.is_new(zone, obj(14)));
}
