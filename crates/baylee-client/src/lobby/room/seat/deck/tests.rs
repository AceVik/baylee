//! A chair with several decks, laid out at the widths a room gives it.

use super::*;
use crate::lobby::shell::Metrics;
use crate::shellkit::{ShellMetrics, TextSize, Viewport};
use baylee_client_core::lobby::{
    ChairDecks, DeckSummary, GameListing, GameMode, GameSeat, Reading, SeatHandover, TableDecks,
};
use baylee_core::deckdigest::Leader;

/// A room of this many, the host's to arrange, whose second chair draws one
/// of three decks.
fn room(chairs: u32) -> LobbyState {
    let mut state = LobbyState::default();
    state.lobby.set_lang(Lang::De);
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "local".into(),
        username: None,
    });
    let deck = |name: &str, artist: &str| DeckSummary {
        id: name.into(),
        name: name.into(),
        format: "commander".into(),
        leaders: vec![Leader {
            artist: artist.into(),
            scryfall_id: "0190a000-0000-7000-8000-0000000000aa".into(),
            ..Leader::default()
        }],
        ..DeckSummary::default()
    };
    let decks = vec![
        deck("Elves", "A Painter Known"),
        deck("Goblins", "Somebody Else Entirely"),
        deck("Merfolk", "A Third One"),
    ];
    let listed = |deck: &DeckSummary| ListedDeck {
        deck_id: Some(deck.id.clone()),
        format: deck.format.clone(),
        name: deck.name.clone(),
    };
    let table = TableDecks {
        chairs: vec![ChairDecks {
            seat: 1,
            decks: decks.iter().map(listed).collect(),
        }],
        ..TableDecks::default()
    };
    state.lobby.apply(LobbyEvent::Decks(decks));
    let _ = state.lobby.host(GameMode::Open);
    state.lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: "t".into(),
        seat: 0,
        seat_token: "seat".into(),
        local: false,
    }));
    let seat = |at: u32| GameSeat {
        seat: at,
        you: at == 0,
        host: at == 0,
        taken: true,
        kind: if at == 0 {
            SeatKind::Human
        } else {
            SeatKind::Ai
        },
        deck: "Elves / Goblins / Merfolk".into(),
        format: "commander".into(),
        ..GameSeat::default()
    };
    state
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
            id: "t".into(),
            state: "waiting".into(),
            yours: true,
            seats: (0..chairs).map(seat).collect(),
            ..GameSummary::default()
        }])));
    state.lobby.apply(LobbyEvent::HostedProfiles(Vec::new()));
    assert!(state.lobby.read_chair_decks().is_some());
    state
        .lobby
        .apply(LobbyEvent::ChairDecks(Reading::Table(table)));
    state
}

/// That room on a page of this width: the words the chair shows and how many
/// pictures.
fn shown(chairs: u32, window: f32, page: f32) -> (Vec<String>, usize) {
    let (mut app, fonts) = crate::face::testing::layout_app();
    let state = room(chairs);
    let kit = Kit {
        fonts: &fonts,
        m: ShellMetrics::of(Viewport::desktop(window, 720.), TextSize::M),
        language: Lang::De,
    };
    let (kit, fields) = crate::lobby::form::table_targets(kit, Metrics::of(window));
    let mut commands = app.world_mut().commands();
    let root = commands
        .spawn(Node {
            width: px_fixed(page),
            height: px_fixed(580.),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    let details = commands.spawn(Node::default()).id();
    super::super::grid::draw(&mut commands, root, details, &state, kit, fields, 0);
    app.world_mut().flush();
    app.insert_resource(state).add_systems(
        PostUpdate,
        (fit_set_faces, crate::buildui::focus::elide_cells)
            .chain()
            .after(bevy::ui::UiSystems::Layout),
    );
    for _ in 0..8 {
        app.update();
    }
    let world = app.world_mut();
    let face = world
        .query_filtered::<Entity, With<SetFace>>()
        .single(world)
        .expect("one chair has a set");
    let mut words = Vec::new();
    let mut pictures = 0;
    let mut next = vec![face];
    while let Some(entity) = next.pop() {
        if world
            .get::<Node>(entity)
            .is_some_and(|n| n.display == Display::None)
        {
            continue;
        }
        if let Some(text) = world.get::<Text>(entity) {
            words.push(text.0.clone());
        }
        let picture = Some(&crate::shellkit::Role::Art);
        pictures += usize::from(world.get::<crate::shellkit::Role>(entity) == picture);
        next.extend(world.get::<Children>(entity).into_iter().flatten());
    }
    (words, pictures)
}

#[test]
fn a_wide_chair_pictures_its_set_and_names_the_painter_in_full() {
    for chairs in [2, 4] {
        let (words, pictures) = shown(chairs, 1920., 1480.);
        let has = |want: &str| words.iter().any(|word| word == want);
        assert!(has("Eines von 3 Decks"), "{chairs}: {words:?}");
        assert!(has("A Painter Known"), "{chairs}: {words:?}");
        assert!(!words.iter().any(|word| word.ends_with('…')), "{words:?}");
        assert_eq!(pictures, 1, "the second painter's name has no room");
    }
}

/// On a small desktop four chairs are too narrow for a picture with its
/// painter: they say how many decks there are instead of a row of dots.
#[test]
fn a_narrow_chair_says_how_many_decks_and_draws_no_picture() {
    let (words, pictures) = shown(4, 1280., 890.);
    assert!(words.iter().any(|word| word == "3 Decks"), "{words:?}");
    assert!(!words.iter().any(|word| word.contains('…')), "{words:?}");
    assert_eq!(pictures, 0, "no picture without its painter");
}
