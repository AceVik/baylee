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

#[test]
fn a_deck_can_be_carried_from_its_leaf_to_an_existing_folder() {
    use crate::lobby::focusing::TileOf;
    use bevy::picking::pointer::PointerId;
    let mut app = shelf((1440., 900.), 2);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .edit_labels("d1", |labels| {
            labels.folder = "League".into();
        });
    settle(&mut app);
    let row = app
        .world_mut()
        .query::<(Entity, &TileOf)>()
        .iter(app.world())
        .find_map(|(e, t)| (t.0 == 0).then_some(e))
        .expect("first deck");
    let target = super::carrying::middle(&mut app);
    super::carrying::start(&mut app, row, PointerId::Mouse);
    super::carrying::step(&mut app, PointerId::Mouse, target, false);
    super::carrying::step(&mut app, PointerId::Mouse, target, true);
    let prefs = app.world().resource::<crate::prefs::Prefs>();
    assert_eq!(prefs.all().deck_labels["d0"].folder, "League");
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

/// Wherever a picture stands, in a row of the list or large, the one who
/// painted it is named beside it.
#[test]
fn every_picture_on_the_shelf_names_its_artist() {
    let artists = ["Ada Abel", "Bo Brandt", "Cyprian Constantin Castellan"];
    for size in SIZES {
        let mut app = shelf(size, 0);
        let decks = artists.iter().enumerate().map(|(n, artist)| DeckSummary {
            id: format!("d{n}"),
            name: format!("Grove {n}"),
            format: "commander".into(),
            cards: 100,
            signature: Some(baylee_core::deckdigest::Leader {
                name: "Marwyn, the Nurturer".into(),
                scryfall_id: format!("01958c3a-6c00-7000-8000-00000000000{n}"),
                artist: (*artist).into(),
                ..Default::default()
            }),
            ..Default::default()
        });
        let decks = decks.collect();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.apply(LobbyEvent::Decks(decks));
            state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        }
        looked_at(&mut app);
        let (mut named, mut leaves) = (std::collections::BTreeSet::new(), 0);
        while state(&app).reads(Chapter::Decks) && leaves < 9 {
            let mut roles = app.world_mut().query::<&crate::shellkit::Role>();
            let art = |role: &&crate::shellkit::Role| **role == crate::shellkit::Role::Art;
            let pictures = roles.iter(app.world()).filter(art).count();
            let said = labels(&mut app);
            let brush = crate::hud::glyph::ARTIST.to_string();
            let brushes = said.iter().filter(|line| **line == brush).count();
            assert_eq!(pictures, brushes, "{size:?}, leaf {leaves}: {said:?}");
            // A long name may be cut, but not to nothing.
            named.extend(artists.into_iter().filter(|artist| {
                said.iter().any(|line| {
                    let line = line.trim_end_matches('\u{2026}').trim_end();
                    line.chars().count() > 3 && artist.starts_with(line)
                })
            }));
            press_key(&mut app, KeyCode::PageDown, Key::PageDown, &[]);
            looked_at(&mut app);
            leaves += 1;
        }
        assert_eq!(named.len(), 3, "{size:?}: {named:?}");
    }
}

/// A list that changed while another chapter was open is read as soon as
/// somebody turns to it, by the header or by its bookmark: the page never shows
/// the list as it was.
#[test]
fn a_list_is_read_before_the_leaf_has_turned_to_it() {
    for by_mark in [false, true] {
        let mut app = shelf(SIZES[0], 1);
        to_chapter(&mut app, Chapter::Overview);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(10),
        ));
        let decks = ["a", "b"].map(|id| DeckSummary {
            id: id.into(),
            name: format!("Deck {id}"),
            cards: 60,
            ..Default::default()
        });
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.apply(LobbyEvent::Decks(decks.to_vec()));
            state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        }
        app.update();
        if by_mark {
            key_in_the_book(&mut app, "mark-3");
        } else {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.read_book(Chapter::Decks);
        }
        let deck = |at| Press::Decks(DecksPress::Edit(at));
        let there = (0..200).find_map(|_| {
            app.update();
            Some(presses(&mut app)).filter(|there| there.contains(&deck(0)))
        });
        let there = there.unwrap_or_else(|| panic!("no shelf, by its mark: {by_mark}"));
        assert!(there.contains(&deck(1)), "its mark: {by_mark}: {there:?}");
    }
}

/// A sheet over the book wrote its own presses: they mean what the sheet
/// says and not what the book says below it. And a book that is opened while
/// the table's sheets are up is seen.
#[test]
fn a_sheet_over_the_book_presses_for_itself() {
    let mut app = shelf(SIZES[0], 2);
    let house = LobbyEvent::Library(Reply::House(vec![HouseDeck {
        id: "h1".into(),
        name: "Starter".into(),
        ..Default::default()
    }]));
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.browse_house();
    state.lobby.apply(house);
    let taken = Press::Decks(DecksPress::AddAndUse(0));
    assert_eq!(state.as_meant(taken), None, "the shelf shows no such deck");
    state.play.picker = true;
    assert_eq!(state.as_meant(taken), Some(taken));
    state.read_book(Chapter::Overview);
    assert!(!state.play.picker, "the picker makes way");
    assert!(state.reads(Chapter::Overview));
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

/// The page of a deck that waits for cards leads to their replacement in one
/// press, and the page of one that plays has no such way.
#[test]
fn a_waiting_deck_is_repaired_from_its_page() {
    for size in [SIZES[0], (844.0, 390.0)] {
        let mut app = shelf(size, 1);
        let repair = Press::Decks(DecksPress::Repair(0));
        assert!(!presses(&mut app).contains(&repair), "{size:?}");
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let mut decks = state.lobby.decks().to_vec();
            decks[0].unplayable = 3;
            state.lobby.apply(LobbyEvent::Decks(decks));
        }
        settle(&mut app);
        press(&mut app, repair);
        assert!(state(&app).build.repair, "{size:?}");
    }
}
