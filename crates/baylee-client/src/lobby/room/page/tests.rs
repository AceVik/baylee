//! Where the table's chat stands on the page: under the seats, with room
//! for five lines, inside the window; and what holds the start up.

use super::*;
use crate::shellkit::{ShellMetrics, TextSize, Viewport};
use crate::social::window::{RoomChat, RoomSlot};
use client_core::lobby::{GameListing, GameSeat, LobbyEvent};

const TABLE: &str = "0199c000-0000-7000-8000-000000000001";

/// What of the page was laid out.
struct Page {
    root: Rect,
    /// The place kept for the chat.
    chat: Option<Rect>,
    /// The list of seats, and the rules' where it has its own.
    seats: Rect,
    rules: Option<Rect>,
    scale: f32,
}

/// The room of four seats, `warned` of them with a deck warning, in a window
/// of this size without the header and the foot of the lobby.
fn page(width: f32, height: f32, warned: usize, chat: Option<bool>) -> Page {
    let (mut app, fonts) = crate::face::testing::layout_app();
    let m = ShellMetrics::of(Viewport::desktop(width, height), TextSize::M);
    let mut state = LobbyState::default();
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "session".into(),
        username: Some("alice".into()),
    });
    let seats = (0..4)
        .map(|i| GameSeat {
            seat: i,
            taken: true,
            player: Some(format!("Player {i}")),
            deck: format!("Deck {i}"),
            you: i == 0,
            host: i == 0,
            deck_warning: ((i as usize) < warned).then(|| baylee_cardtext::DeckWarning {
                format: "commander".into(),
                problems: vec![baylee_cardtext::Problem::Leaders { have: 0 }],
                catalog_missing: true,
                ..default()
            }),
            ..default()
        })
        .collect();
    state
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
            id: TABLE.into(),
            state: "waiting".into(),
            yours: true,
            seats,
            ..default()
        }])));
    state.room_chat = chat.map(|folded| RoomChat {
        folded,
        ..RoomChat::at(TABLE, m, height)
    });
    let kit = Kit {
        fonts: &fonts,
        m,
        language: Lang::De,
    };
    let mut commands = app.world_mut().commands();
    let root = commands
        .spawn(Node {
            width: px_fixed(width),
            height: px_fixed(height - 100.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    let fields = Metrics::of(width);
    draw(
        &mut commands,
        root,
        &state,
        fields,
        kit,
        &Scrolled::default(),
        0,
    );
    app.world_mut().flush();
    for _ in 0..4 {
        app.update();
    }
    let world = app.world_mut();
    let at = |world: &World, e| crate::shellkit::header::testing::bounds(world, e);
    let mut slots = world.query_filtered::<Entity, With<RoomSlot>>();
    let slot = slots.iter(world).next();
    let mut lists = world.query::<(Entity, &Scrollable)>();
    let lists: Vec<_> = lists.iter(world).map(|(e, list)| (e, list.0)).collect();
    let list = |wanted| lists.iter().find_map(|&(e, l)| (l == wanted).then_some(e));
    Page {
        root: at(world, root),
        chat: slot.map(|e| at(world, e)),
        seats: at(world, list(List::Table).expect("the seats scroll")),
        rules: list(List::RoomRules).map(|e| at(world, e)),
        scale: m.factor,
    }
}

#[test]
fn the_chat_has_five_lines_and_deck_warnings_take_none_of_its_room() {
    for (width, height) in [(1920.0, 1080.0), (1280.0, 720.0), (1000.0, 720.0)] {
        let few = page(width, height, 0, Some(false));
        let many = page(width, height, 4, Some(false));
        for page in [&few, &many] {
            let (chat, seats) = (page.chat.unwrap(), page.seats);
            let rules = page.rules.expect("the rules scroll by themselves");
            let at = format!("{width}x{height}: {chat:?} under {seats:?} beside {rules:?}");
            assert!(chat.min.y >= seats.max.y, "{at}");
            assert!(chat.min.x >= rules.max.x, "{at}");
            assert!(chat.max.y <= page.root.max.y + 0.5, "{at}");
            assert!(chat.height() >= 224.0 * page.scale - 0.5, "{at}");
            assert!(seats.height() >= 150.0, "the seats stay in sight: {at}");
        }
        let (few, many) = (few.chat.unwrap(), many.chat.unwrap());
        let same = (few.min - many.min).abs().cmplt(Vec2::splat(0.5)).all();
        assert!(same, "a warning stands at its deck: {few:?} {many:?}");
    }
}

/// The gateway turns a start away while a deck is off the table's list; the
/// button says which chair before anyone presses it.
#[test]
fn a_deck_that_blocks_the_start_is_named_at_the_button() {
    let reason = |off_list: bool, warned: bool| {
        let mut state = LobbyState::default();
        let seat = |at: u32| GameSeat {
            seat: at,
            taken: true,
            ready: true,
            you: at == 0,
            host: at == 0,
            deck: "Deck".into(),
            off_list: off_list && at == 1,
            deck_warning: warned.then(baylee_cardtext::DeckWarning::default),
            ..default()
        };
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: TABLE.into(),
                state: "waiting".into(),
                yours: true,
                startable: true,
                seats: (0..2).map(seat).collect(),
                ..default()
            }])));
        // The host's room has asked for its profiles.
        state.lobby.apply(LobbyEvent::HostedProfiles(Vec::new()));
        let game = state.lobby.games()[0].clone();
        start_reason(&state, &game, Lang::De)
    };
    assert_eq!(reason(false, true), None, "a warning alone starts");
    assert_eq!(
        reason(true, true).as_deref(),
        Some("Platz 2 · von der Liste abgelehnt")
    );
}

#[test]
fn a_phone_has_it_folded_beneath_the_seats_and_a_room_without_one_keeps_nothing_free() {
    for (width, height) in [(844.0, 390.0), (390.0, 844.0)] {
        let folded = page(width, height, 4, Some(true));
        let open = page(width, height, 4, Some(false));
        for page in [&folded, &open] {
            let chat = page.chat.unwrap();
            assert!(chat.min.y >= page.seats.max.y, "{chat:?} {:?}", page.seats);
            assert!(chat.max.y <= page.root.max.y + 0.5, "{chat:?}");
        }
        assert!(folded.chat.unwrap().height() < 60.0);
        assert!(folded.seats.height() > open.seats.height());
    }
    let none = page(1280.0, 720.0, 4, None);
    assert!(none.chat.is_none() && none.rules.is_none());
    assert!(none.seats.height() > 400.0, "the whole page scrolls as one");
}
