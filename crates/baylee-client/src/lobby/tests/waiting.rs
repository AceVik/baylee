//! A deck with a card no game takes yet: it is refused before a request
//! leaves, the way to repair it is offered, and it says when it plays.

use super::*;
use crate::lobby::build_press::BuildPress;
use crate::lobby::confirm::Destructive;
use crate::lobby::play::PlayPress;
use crate::settings::ClientSettings;
use baylee_client_core::deckbuilder::{PoolCard, Zone};

/// Every real card, with the deck `d1` holding one that never comes.
fn with_an_orb() -> App {
    let mut app = headless();
    app.insert_resource(ClientSettings::default());
    sized(&mut app, 1280.0);
    stocked(&mut app);
    listed(&mut app, 2);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.apply(LobbyEvent::Pool {
        cards: baylee_cards::pool::every_row()
            .iter()
            .filter(|card| {
                ["Chaos Orb", "Mountain", "Mind Stone", "Fellwar Stone"]
                    .contains(&card.english_name.as_str())
            })
            .map(PoolCard::from_registry)
            .collect(),
        has_text: true,
        keeps_waiting: true,
    });
    app.update();
    app
}

/// The list as the gateway sends it, with so many copies missing.
fn listed(app: &mut App, unplayable: u32) {
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Decks(vec![DeckSummary {
            id: "d1".to_string(),
            name: "Allytifact".to_string(),
            cards: 60,
            copies: 60,
            updated_at: 7,
            unplayable,
            missing: baylee_cards::decks::known_by_name("Chaos Orb")
                .filter(|_| unplayable > 0)
                .map(baylee_core::ids::CardIndex::get)
                .into_iter()
                .collect(),
            ..Default::default()
        }]));
    app.update();
}

#[test]
fn a_deck_that_waits_is_repaired_instead_of_played() {
    let mut app = with_an_orb();
    press(&mut app, Press::Play(PlayPress::CreateTable));
    let state = app.world_mut().resource_mut::<LobbyState>();
    assert!(state.play.sheet.is_none(), "it opens no table");
    assert!(
        matches!(&state.confirmation, Some(Destructive::NotReady { deck }) if deck == "d1"),
        "and asks"
    );
    app.update();
    let asked = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .any(|text| text.0.contains("2 cards") && text.0.contains("Chaos Orb"));
    assert!(asked, "the question names the card");

    // "Repair" opens the deck on its first missing card.
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let request = crate::lobby::confirm::accept(&mut state);
    assert!(
        matches!(&request, Some(LobbyRequest::LoadDeck { deck_id }) if deck_id == "d1"),
        "{request:?}"
    );
    state.lobby.apply(LobbyEvent::DeckLoaded {
        id: "d1".to_string(),
        name: "Allytifact".to_string(),
        cards: vec!["2 Chaos Orb".to_string(), "20 Mountain".to_string()],
        sideboard: vec!["1 Chaos Orb".to_string()],
        commanders: Vec::new(),
        format: "freeform".to_string(),
    });
    app.update();
    app.update();
    let state = app.world().resource::<LobbyState>();
    let deck = state.lobby.builder();
    let orb = deck.slot_of("Chaos Orb").expect("a real card");
    assert_eq!(
        deck.replacing()
            .map(baylee_client_core::deckbuilder::replace::Replacing::slot),
        Some(orb)
    );

    // One press takes every copy, and one brings them back.
    let stone = deck.slot_of("Mind Stone").expect("a real card");
    press(&mut app, Press::Build(BuildPress::ReplaceTake(stone)));
    let held = |app: &App, slot| {
        let deck = app.world().resource::<LobbyState>().lobby.builder();
        (
            deck.count_of(slot, Zone::Main),
            deck.count_of(slot, Zone::Side),
        )
    };
    assert_eq!((held(&app, orb), held(&app, stone)), ((0, 0), (2, 1)));
    // Nothing is missing any more, so the sheet is away and the toast has it.
    press(&mut app, Press::Decks(DecksPress::Undo));
    assert_eq!((held(&app, orb), held(&app, stone)), ((2, 1), (0, 0)));
}

/// An update is a new start, so what waited is in the settings.
#[test]
fn a_deck_whose_card_came_says_so_once() {
    let mut app = with_an_orb();
    let waited = |app: &App| {
        app.world()
            .resource::<ClientSettings>()
            .waiting_decks
            .clone()
    };
    assert_eq!(waited(&app).get("d1"), Some(&7));
    let said = |app: &App| {
        let lobby = &app.world().resource::<LobbyState>().lobby;
        lobby.status().to_owned()
    };
    let note = Phrase::DeckReadyNow.fill(Lang::En, &["Allytifact"]);
    assert_ne!(said(&app), note);
    listed(&mut app, 0);
    assert_eq!(said(&app), note);
    assert!(waited(&app).is_empty(), "and not again at the next start");
}

/// How often the page says that the cards in decks are written first.
fn says_soon(app: &mut App) -> usize {
    let said = [Phrase::CardSoon, Phrase::CardsSoon].map(|phrase| phrase.text(Lang::En));
    let mut texts = app.world_mut().query::<&Text>();
    let texts = texts.iter(app.world());
    texts
        .map(|text| said.iter().filter(|said| text.0.contains(**said)).count())
        .sum()
}

/// A card that is not written yet and will be, and one that stays out.
fn one_to_come() -> [&'static baylee_cards::pool::PoolCard; 2] {
    let waits = |never: bool| {
        baylee_cards::pool::every_row().iter().find(|card| {
            let index = baylee_core::ids::CardIndex::new(card.index);
            card.never.is_some() == never && !baylee_cards::plays(index)
        })
    };
    [false, true].map(|never| waits(never).expect("such a card"))
}

/// Puts a deck that waits for these cards on the shelf.
fn waits_for(app: &mut App, cards: &[u32]) {
    let deck = DeckSummary {
        id: "d1".to_string(),
        name: "Allytifact".to_string(),
        cards: 60,
        copies: 60,
        unplayable: u32::try_from(cards.len()).unwrap(),
        missing: cards.to_vec(),
        ..Default::default()
    };
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.apply(LobbyEvent::Decks(vec![deck]));
    app.update();
}

#[test]
fn a_card_that_comes_is_said_to_come_soon_once_and_another_never() {
    let [comes, never] = one_to_come().map(|card| card.index);
    for (cards, said) in [(vec![never, comes], 1), (vec![never], 0)] {
        // Where the deck is turned away.
        let mut app = with_an_orb();
        waits_for(&mut app, &cards);
        press(&mut app, Press::Play(PlayPress::CreateTable));
        app.update();
        assert!(app.world().resource::<LobbyState>().confirmation.is_some());
        assert_eq!(says_soon(&mut app), said, "turned away: {cards:?}");
        // On its own page, in a large window and on a phone.
        for size in [(1600.0, 960.0), (844.0, 390.0)] {
            let mut app = headless();
            let mut window = Window::default();
            window.resolution.set(size.0, size.1);
            app.world_mut().spawn((window, bevy::window::PrimaryWindow));
            stocked(&mut app);
            waits_for(&mut app, &cards);
            to_decks(&mut app);
            looked_at(&mut app);
            assert_eq!(says_soon(&mut app), said, "its page at {size:?}: {cards:?}");
        }
    }
}

/// The report of an import.
#[test]
fn an_import_says_once_that_its_cards_come() {
    let [comes, never] = one_to_come();
    for (named, said) in [(vec![comes, never], 1), (vec![never], 0)] {
        let mut app = headless();
        app.insert_resource(ClientSettings::default());
        sized(&mut app, 1280.0);
        stocked(&mut app);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.apply(LobbyEvent::Pool {
                cards: named.iter().copied().map(PoolCard::from_registry).collect(),
                has_text: true,
                keeps_waiting: true,
            });
        }
        app.update();
        to_decks(&mut app);
        press(&mut app, Press::Decks(DecksPress::Import));
        let rows: Vec<String> = named
            .iter()
            .map(|card| format!("1 {}", card.english_name))
            .collect();
        super::transfer::paste(&mut app, &rows.join("\n"));
        press(&mut app, Press::Build(BuildPress::ImportTake));
        app.update();
        assert_eq!(says_soon(&mut app), said, "{rows:?}");
        for card in &named {
            let deck = app.world().resource::<LobbyState>().lobby.builder();
            let slot = deck.slot_of(&card.english_name).expect("in the pool");
            let why = deck.card(slot).and_then(PoolCard::waiting).expect("waits");
            assert_eq!(why.soon().is_some(), card.never.is_none());
        }
    }
}
