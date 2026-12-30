//! The statistics as they are drawn.

use super::*;
use crate::hud::tray::TrayAct;
use baylee_core::ids::CardIndex;

/// The number a card of the pool goes by.
fn of_pool(name: &str) -> CardIndex {
    baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("{name} is in the pool"))
}

/// A look at the seat's own graveyard with the statistics open, `deck` being
/// the seat's list, and all they say.
fn said(pile: &[&str], deck: &[(&str, usize)], library: u32) -> (App, Vec<String>) {
    let cards = (1..).zip(pile).map(|(n, name)| {
        let mut card = printed(n, 0, name, 1);
        card.card.as_mut().expect("a card").index = of_pool(name);
        card
    });
    let mut view = ViewBuilder::new(2)
        .with_graveyard(0, cards.collect())
        .build();
    view.seats[0].library_count = library;
    let mut app = App::new();
    app.add_plugins(AssetPlugin::default());
    let mut duel = crate::Duel {
        statics: Some(statics()),
        own_deck: deck
            .iter()
            .flat_map(|(name, copies)| std::iter::repeat_n(of_pool(name), *copies))
            .collect(),
        ..Default::default()
    };
    duel.browser
        .open_at(BrowseZone::Graveyard(PlayerId::new(0)));
    duel.browser.toggle_figures();
    duel.view = Some(view.clone());
    app.insert_resource(duel);
    spawn_as(&mut app, &view, standing(), &SaidKeys::default(), None);
    let words = all_words(&mut app);
    (app, words)
}

/// What the library still holds, and the chance of a land.
#[test]
fn the_statistics_count_the_library_from_the_own_list() {
    let pile = [
        "Lightning Bolt",
        "Grizzly Bears",
        "Forest",
        "Island",
        "Shock",
        "Opt",
    ];
    let mut deck: Vec<(&str, usize)> = pile.iter().map(|name| (*name, 1)).collect();
    deck.extend([("Forest", 17), ("Grizzly Bears", 43)]);
    let (_, words) = said(&pile, &deck, 60);
    let says = |line: &str| words.iter().any(|it| it.contains(line));
    assert!(says("17 lands are left among 60"), "{words:?}");
    assert!(says("28 %"), "{words:?}");
}

/// Without a list there is nothing to count, and nothing is guessed.
#[test]
fn a_library_whose_list_is_unknown_is_not_counted() {
    let pile = [
        "Lightning Bolt",
        "Grizzly Bears",
        "Forest",
        "Island",
        "Shock",
        "Opt",
    ];
    let (_, words) = said(&pile, &[], 60);
    assert!(!words.iter().any(|it| it.contains('%')), "{words:?}");
    assert!(
        words
            .iter()
            .any(|it| it == Phrase::BuildManaCurve.text(Lang::En))
    );
}

/// Under five cards a sentence says it, and no chart.
#[test]
fn a_handful_of_cards_is_a_sentence() {
    let (_, words) = said(&["Shock", "Forest"], &[], 60);
    let chart = Phrase::BuildManaCurve.text(Lang::En);
    assert!(!words.iter().any(|it| it == chart), "{words:?}");
    assert!(words.iter().any(|it| it.contains(" \u{b7} ")), "{words:?}");
}

/// They close by the button that opens them and by their own.
#[test]
fn the_statistics_close_where_they_opened_and_at_their_own_head() {
    let (mut app, _) = said(&["Shock", "Forest"], &[], 60);
    let world = app.world_mut();
    let mut acts = world.query::<&TrayAct>();
    let closing = acts
        .iter(world)
        .filter(|act| matches!(act, TrayAct::Figures))
        .count();
    assert_eq!(closing, 2);
}
