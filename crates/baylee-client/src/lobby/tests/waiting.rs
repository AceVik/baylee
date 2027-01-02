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
