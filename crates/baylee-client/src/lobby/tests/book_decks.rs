//! The decks in the profile's book: that everything a player does with them
//! can be done there, by hand and by the keys, in a large window and on a
//! phone, and that a long shelf is as quick as a short one.

#[allow(clippy::wildcard_imports)]
use super::*;

use super::front_keys::press_key;

use crate::lobby::decks::{DecksTab, organizer};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::library::{HouseDeck, Reply};
use bevy::window::PrimaryWindow;

/// The sizes the book has a form of its own for: a spread, one column with a
/// picture behind it, and a phone as it is held.
const SIZES: [(f32, f32); 4] = [
    (1600.0, 960.0),
    (1000.0, 760.0),
    (844.0, 390.0),
    (915.0, 412.0),
];

/// So many decks on the shelf, in a window of this size, and the book open at
/// them.
fn shelf(size: (f32, f32), decks: usize) -> App {
    let mut app = headless();
    let mut window = Window::default();
    window.resolution.set(size.0, size.1);
    app.world_mut().spawn((window, PrimaryWindow));
    stocked(&mut app);
    hands_out_decks(&mut app);
    let decks = (0..decks)
        .map(|n| DeckSummary {
            id: format!("d{n}"),
            name: format!("Deck number {n}"),
            cards: 60,
            ..Default::default()
        })
        .collect();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::Decks(decks));
        // The list of tables ends what the lobby was asking for.
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    settle(&mut app);
    to_decks(&mut app);
    app
}

fn state(app: &App) -> &LobbyState {
    app.world().resource::<LobbyState>()
}

/// The name of the deck a press belongs to.
fn deck(app: &App, at: usize) -> &str {
    &state(app).lobby.decks()[at].name
}

/// What can be pressed on the leaf that lies open and on the ones after it.
fn over_the_leaves(app: &mut App) -> Vec<Press> {
    crate::lobby::profilebook::lay_the_filters_open(app.world_mut());
    looked_at(app);
    let mut all = presses(app);
    for _ in 0..40 {
        press_key(app, KeyCode::PageDown, Key::PageDown, &[]);
        looked_at(app);
        if !state(app).reads(Chapter::Decks) {
            break;
        }
        all.extend(presses(app));
    }
    all
}

/// Every control the page of decks had stands in the chapter, whatever the
/// window: nothing was lost with the page.
#[test]
fn everything_the_decks_page_did_is_done_in_the_book() {
    use DecksPress as D;
    let of_the_shelf = [
        D::Tab(DecksTab::Mine),
        D::Tab(DecksTab::House),
        D::NewDeck,
        D::Import,
        D::Filing(organizer::Action::Open),
        D::ToggleColor(1),
        D::ToggleColor(1 << 5),
        D::ToggleFavouritesOnly,
        D::TogglePlayableOnly,
    ];
    let of_the_deck = [
        D::Edit(0),
        D::Rename(0),
        D::Duplicate(0),
        D::History(0),
        D::Favourite(0),
        D::Filing(organizer::Action::File(0)),
        D::Delete(0),
    ];
    for size in SIZES {
        let mut app = shelf(size, 1);
        let there = over_the_leaves(&mut app);
        for wanted in of_the_shelf.into_iter().chain(of_the_deck) {
            let wanted = Press::Decks(wanted);
            assert!(there.contains(&wanted), "{wanted:?} missing at {size:?}");
        }
        assert!(there.contains(&Press::Shared(SharedPress::Focus(Field::DeckSearch))));
        assert!(
            there
                .iter()
                .any(|press| matches!(press, Press::Decks(D::Sort(_)))),
            "the order at {size:?}"
        );
    }
}

/// The house's decks are read, taken and taken to play, and none of them can
/// be written.
#[test]
fn a_house_deck_is_looked_at_and_taken_and_never_written() {
    use DecksPress as D;
    for size in SIZES {
        let mut app = shelf(size, 1);
        let house = HouseDeck {
            id: "h1".into(),
            name: "Starter".into(),
            format: "commander".into(),
            version: 1,
            cards: 100,
            commanders: vec!["Marwyn, the Nurturer".into()],
            ..Default::default()
        };
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.browse_house();
            let house = LobbyEvent::Library(Reply::House(vec![house]));
            state.lobby.apply(house);
        }
        press(&mut app, Press::Decks(D::Tab(DecksTab::House)));
        looked_at(&mut app);
        let there = over_the_leaves(&mut app);
        for wanted in [D::Preview(0), D::Add(0), D::AddAndUse(0)] {
            let wanted = Press::Decks(wanted);
            assert!(there.contains(&wanted), "{wanted:?} missing at {size:?}");
        }
        assert!(!there.iter().any(|press| matches!(
            press,
            Press::Decks(D::Edit(_) | D::Delete(_) | D::Rename(_) | D::Duplicate(_))
        )));
    }
}

/// A deck is found, pointed at and opened in as few presses as it took on the
/// page: a word in the search, then Enter for the keys and one press on the
/// pencil for the hand.
#[test]
fn one_of_eighty_decks_is_found_and_opened_at_once() {
    for by_key in [true, false] {
        let mut app = shelf(SIZES[0], 80);
        // The search is a press of its own key away, wherever the keys are.
        press_key(&mut app, KeyCode::Slash, Key::Character("/".into()), &[]);
        looked_at(&mut app);
        for ch in "number 73".chars() {
            app.world_mut()
                .resource_mut::<Messages<KeyboardInput>>()
                .write(typed(ch));
        }
        looked_at(&mut app);
        let at = state(&app)
            .lobby
            .decks()
            .iter()
            .position(|deck| deck.name == "Deck number 73")
            .expect("the deck");
        assert!(presses(&mut app).contains(&Press::Decks(DecksPress::Edit(at))));
        if by_key {
            // Out of the search onto the first row, and into it.
            press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
            looked_at(&mut app);
            press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
        } else {
            press(&mut app, Press::Decks(DecksPress::Edit(at)));
        }
        looked_at(&mut app);
        assert_eq!(state(&app).lobby.screen(), &Screen::Build, "keys: {by_key}");
        assert_eq!(deck(&app, at), "Deck number 73");
        // And back to the shelf as it was left.
        press(&mut app, Press::Build(BuildPress::CloseBuilder));
        looked_at(&mut app);
        assert!(state(&app).reads(Chapter::Decks));
        assert!(presses(&mut app).contains(&Press::Decks(DecksPress::Edit(at))));
    }
}

/// The decks that are on the open leaf, by name.
fn left(app: &mut App) -> Vec<String> {
    let mut at: Vec<usize> = presses(app)
        .into_iter()
        .filter_map(|press| match press {
            Press::Decks(DecksPress::Edit(at)) => Some(at),
            _ => None,
        })
        .collect();
    at.sort_unstable();
    at.dedup();
    at.into_iter().map(|at| deck(app, at).to_owned()).collect()
}

/// Presses what a screen reader calls by this name.
fn press_named(app: &mut App, name: Phrase) {
    let name = name.text(Lang::En);
    let mut named = app
        .world_mut()
        .query_filtered::<(Entity, &bevy::a11y::AccessibilityNode), With<Press>>();
    let (at, _) = named
        .iter(app.world())
        .find(|(_, node)| node.label() == Some(name))
        .unwrap_or_else(|| panic!("nothing is called {name}"));
    tap(app, at);
    looked_at(app);
}

/// A word over the shelf does what it says: it is found by its name, and what
/// it leaves is looked at.
#[test]
fn a_word_over_the_shelf_does_what_it_says() {
    let mut app = shelf(SIZES[0], 0);
    let decks = [
        ("W", "commander"),
        ("U", "standard"),
        ("B", ""),
        ("R", ""),
        ("G", ""),
        ("", ""),
    ];
    let decks = decks.map(|(identity, format)| DeckSummary {
        id: format!("d{identity}"),
        name: format!("Deck {identity}"),
        cards: 60,
        identity: identity.into(),
        format: format.into(),
        ..Default::default()
    });
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::Decks(decks.to_vec()));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    looked_at(&mut app);
    assert_eq!(left(&mut app).len(), 6);
    for (word, leaves) in [
        (Phrase::ColorWhite, "Deck W"),
        (Phrase::ColorBlue, "Deck U"),
        (Phrase::ColorBlack, "Deck B"),
        (Phrase::ColorRed, "Deck R"),
        (Phrase::ColorGreen, "Deck G"),
        (Phrase::ColorColourless, "Deck "),
        (Phrase::PlayFormatCommander, "Deck W"),
    ] {
        press_named(&mut app, word);
        assert_eq!(left(&mut app), [leaves], "{word:?}");
        press_named(&mut app, Phrase::FilterClear);
        assert_eq!(left(&mut app).len(), 6, "{word:?}");
    }
    press_in_the_book(&mut app, "row-04");
    press(&mut app, Press::Decks(DecksPress::Favourite(3)));
    looked_at(&mut app);
    press_named(&mut app, Phrase::DecksFavouritesFilter);
    assert_eq!(left(&mut app), ["Deck R"]);
}

/// Eighty decks lie on more than one leaf, and every one of them can be
/// opened from the leaf it is on.
#[test]
fn every_deck_of_a_long_shelf_stands_on_a_leaf() {
    for size in SIZES {
        let mut app = shelf(size, 80);
        let there = over_the_leaves(&mut app);
        let stands = |at: usize| {
            there.contains(&Press::Decks(DecksPress::Edit(at)))
                || there.contains(&Press::Decks(DecksPress::Preview(at)))
        };
        let missing: Vec<usize> = (0..80).filter(|at| !stands(*at)).collect();
        assert!(missing.is_empty(), "{missing:?} at {size:?}");
    }
}

/// The keys the page had: a new deck, the search, delete and undo, and the
/// name.
#[test]
fn the_keys_of_the_decks_page_work_in_the_book() {
    let mut app = shelf(SIZES[0], 3);
    // Down from the bookmarks onto the rows, and away with the second one.
    press_key(&mut app, KeyCode::Slash, Key::Character("/".into()), &[]);
    looked_at(&mut app);
    press_key(&mut app, KeyCode::ArrowDown, Key::ArrowDown, &[]);
    looked_at(&mut app);
    press_key(&mut app, KeyCode::Delete, Key::Delete, &[]);
    looked_at(&mut app);
    let gone = state(&app).lobby.staged_delete().map(ToOwned::to_owned);
    assert!(gone.is_some(), "Delete takes the deck the keys are on");
    assert!(state(&app).undo.is_some());
    press(&mut app, Press::Decks(DecksPress::Undo));
    looked_at(&mut app);
    assert_eq!(state(&app).lobby.staged_delete(), None);

    press_key(&mut app, KeyCode::KeyN, Key::Character("n".into()), &[]);
    looked_at(&mut app);
    assert_eq!(state(&app).lobby.screen(), &Screen::Build, "n begins one");
}

/// Two presses in a row where Delete stands take one deck, and Undo brings it
/// back: nothing is sent, and no other deck is offered in its place.
#[test]
fn two_presses_on_delete_take_one_deck_and_undo_brings_it_back() {
    for (size, keys) in [(SIZES[0], false), (SIZES[0], true), (SIZES[2], false)] {
        let mut app = shelf(size, 5);
        if keys {
            press_key(&mut app, KeyCode::Slash, Key::Character("/".into()), &[]);
            looked_at(&mut app);
            press_key(&mut app, KeyCode::ArrowDown, Key::ArrowDown, &[]);
            looked_at(&mut app);
            for _ in 0..2 {
                press_key(&mut app, KeyCode::Delete, Key::Delete, &[]);
                looked_at(&mut app);
            }
        } else {
            press_in_the_book(&mut app, "row-02");
            let delete = |press: &Press| matches!(press, Press::Decks(DecksPress::Delete(_)));
            // On a phone it stands on the next leaf.
            if !presses(&mut app).iter().any(delete) {
                press_key(&mut app, KeyCode::PageDown, Key::PageDown, &[]);
                looked_at(&mut app);
            }
            let first = presses(&mut app).into_iter().find(delete);
            let first = first.unwrap_or_else(|| panic!("no Delete at {size:?}"));
            let target = press_target(&mut app, first);
            tap(&mut app, target);
            app.update();
            // The same place once more, whatever is drawn there by now.
            if app.world().get_entity(target).is_ok() {
                tap(&mut app, target);
            }
            looked_at(&mut app);
            let there = presses(&mut app);
            assert!(!there.iter().any(delete), "{size:?}: {there:?}");
        }
        assert!(state(&app).lobby.staged_delete().is_some());
        assert_eq!(state(&app).lobby.decks().len(), 5, "nothing was sent");
        press(&mut app, Press::Decks(DecksPress::Undo));
        looked_at(&mut app);
        assert_eq!(state(&app).lobby.staged_delete(), None);
        if size == SIZES[0] {
            assert_eq!(left(&mut app).len(), 5, "by keys: {keys}");
        }
    }
}

/// The library is read again between the moment a page was written and a press
/// on it: the press goes to the deck it was written for, and nowhere once that
/// is gone.
#[test]
fn a_press_on_a_deck_means_the_one_it_was_written_for() {
    let named = |id: &str| DeckSummary {
        id: id.into(),
        name: format!("Deck {id}"),
        cards: 60,
        ..Default::default()
    };
    for gone in [false, true] {
        for wanted in [
            DecksPress::Delete(0),
            DecksPress::Rename(0),
            DecksPress::Favourite(0),
        ] {
            let mut app = shelf(SIZES[0], 0);
            let read = |app: &mut App, ids: &[&str]| {
                let decks = ids.iter().map(|id| named(id)).collect();
                let mut state = app.world_mut().resource_mut::<LobbyState>();
                state.lobby.apply(LobbyEvent::Decks(decks));
                state.lobby.apply(LobbyEvent::Games(GameListing::default()));
            };
            read(&mut app, &["a", "b"]);
            looked_at(&mut app);
            // The right page tells of the first one.
            let target = press_target(&mut app, Press::Decks(wanted));
            read(&mut app, if gone { &["b", "c"] } else { &["b", "c", "a"] });
            tap(&mut app, target);
            app.update();
            let hit = match wanted {
                DecksPress::Delete(_) => state(&app).lobby.staged_delete().map(str::to_owned),
                DecksPress::Favourite(_) => {
                    let prefs = app.world().resource::<crate::prefs::Prefs>();
                    prefs.all().favourites.first().cloned()
                }
                _ => {
                    looked_at(&mut app);
                    let state = state(&app);
                    let open = *state.lobby.screen() == Screen::Build;
                    // The test's gateway calls a deck by its id.
                    open.then(|| state.lobby.builder().name().to_owned())
                }
            };
            assert_eq!(hit.as_deref(), (!gone).then_some("a"), "{wanted:?}");
        }
    }
}

/// The picture in a row is too small for its artist's name: the page's foot
/// says it while the row is pointed at.
#[test]
fn a_row_with_a_picture_names_its_artist_at_the_foot() {
    let mut app = shelf(SIZES[0], 0);
    let deck = DeckSummary {
        id: "a".into(),
        name: "Grove".into(),
        cards: 60,
        signature: Some(baylee_core::deckdigest::Leader {
            name: "Marwyn, the Nurturer".into(),
            scryfall_id: "01958c3a-6c00-7000-8000-000000000001".into(),
            artist: "Example Artist".into(),
            ..Default::default()
        }),
        ..Default::default()
    };
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::Decks(vec![deck]));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    looked_at(&mut app);
    press_key(&mut app, KeyCode::Slash, Key::Character("/".into()), &[]);
    looked_at(&mut app);
    press_key(&mut app, KeyCode::ArrowDown, Key::ArrowDown, &[]);
    looked_at(&mut app);
    let said = labels(&mut app);
    let credit = Phrase::ArtCredit.fill(Lang::En, &["Example Artist"]);
    assert!(said.contains(&credit), "{said:?}");
}

/// A shelf without a deck is no bare page.
#[test]
fn an_empty_shelf_says_so_and_offers_the_ways_to_a_deck() {
    for size in SIZES {
        let mut app = shelf(size, 0);
        let said = labels(&mut app);
        let empty = Phrase::DecksEmptyTitle.text(state(&app).lobby.lang());
        assert!(
            said.iter()
                .any(|line| empty.starts_with(line.as_str()) && !line.is_empty()),
            "{size:?}: {said:?}"
        );
        let there = presses(&mut app);
        for wanted in [DecksPress::NewDeck, DecksPress::Import] {
            assert!(there.contains(&Press::Decks(wanted)), "{wanted:?}");
        }
    }
}

/// A deck with everything a page can say of one, in a client of this language.
fn told_in(lang: Lang) -> std::collections::BTreeSet<String> {
    let mut app = shelf(SIZES[0], 0);
    let now = crate::lobby::parts::now_secs();
    let deck = |n: u8, name: &str| DeckSummary {
        id: format!("d{n}"),
        name: name.into(),
        format: "commander".into(),
        cards: 99,
        copies: 100,
        commanders: vec!["Marwyn, the Nurturer".into()],
        updated_at: now - u64::from(n) * 24 * 60 * 60,
        unplayable: u32::from(n) * 3,
        style: Some(baylee_client_core::lobby::shelf::portrait::Style::Tokens),
        ..Default::default()
    };
    {
        let mut prefs = app.world_mut().resource_mut::<crate::prefs::Prefs>();
        for won in [true, true, true, false] {
            prefs.record_deck_game("d1", won);
        }
        prefs.edit().favourites.push("d1".into());
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.set_lang(lang);
        let decks = vec![deck(1, "Grove"), deck(3, "Tide")];
        state.lobby.apply(LobbyEvent::Decks(decks));
    }
    looked_at(&mut app);
    read_through(&mut app, Chapter::Decks)
}

/// The words of a deck's page are the reader's language's, all of them.
#[test]
fn a_german_client_says_nothing_of_its_decks_in_english() {
    let alike = said_alike(
        &told_in(Lang::En),
        &told_in(Lang::De),
        &[
            "Marwyn, the Nurturer",
            "DECKS",
            "Gateway",
            "online",
            "Grove",
            "Tide",
            "Decks",
            "Commander",
            "Standard",
            "Replays",
            "Lobby",
            "Baylee",
        ],
    );
    assert!(alike.is_empty(), "in both languages: {alike:?}");
}
