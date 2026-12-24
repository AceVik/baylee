//! The room's page as the lobby draws it, for the tests of the chat's window
//! that is laid over it: drawn anew whenever the lobby changes.

use super::*;
use crate::hud::UiFonts;
use client_core::lobby::{GameListing, GameSeat, LobbyEvent, SeatHandover};

/// The page's root.
#[derive(Component)]
pub(crate) struct Drawn;

/// Seats the signed-in player as the host of `game`, with a house
/// player in each other chair and a deck of whose reasons every seat warns.
pub(crate) fn host(state: &mut LobbyState, game: &str, seats: u32) {
    state.lobby.set_lang(Lang::De);
    let seat = |at: u32| GameSeat {
        seat: at,
        taken: true,
        ready: true,
        you: at == 0,
        host: at == 0,
        player: (at == 0).then(|| "Wanderer".into()),
        kind: if at == 0 {
            SeatKind::Human
        } else {
            SeatKind::Ai
        },
        deck: "Ein ausgesprochen langer Name für ein Deck".into(),
        format: "commander".into(),
        deck_warning: Some(baylee_cardtext::DeckWarning {
            format: "commander".into(),
            problems: vec![baylee_cardtext::Problem::Leaders { have: 0 }],
            ..default()
        }),
        ..default()
    };
    state.lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: game.into(),
        seat: 0,
        seat_token: "seat".into(),
        local: false,
    }));
    state
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
            id: game.into(),
            state: "waiting".into(),
            yours: true,
            places: Some(default()),
            seats: (0..seats).map(seat).collect(),
            ..default()
        }])));
}

/// Draws the page between the lobby's header and its foot.
pub(crate) fn draw_page(
    mut commands: Commands,
    state: Res<LobbyState>,
    fonts: Res<UiFonts>,
    shell: Res<crate::social::zoom::Shell>,
    windows: Query<&Window>,
    drawn: Query<Entity, With<Drawn>>,
) {
    if !state.is_changed() && !shell.is_changed() {
        return;
    }
    for page in &drawn {
        commands.entity(page).despawn();
    }
    let window = windows.iter().next().expect("a window");
    let m = shell.0;
    let root = commands
        .spawn((
            Drawn,
            Node {
                position_type: PositionType::Absolute,
                top: m.px(64.0),
                width: px_fixed(window.width()),
                height: px_fixed(window.height() - m.scaled(108.0)),
                flex_direction: FlexDirection::Column,
                ..default()
            },
        ))
        .id();
    let kit = Kit {
        fonts: &fonts,
        m,
        language: state.lobby.lang(),
    };
    draw(
        &mut commands,
        root,
        &state,
        Metrics::of(window.width()).at_scale(m.scale),
        kit,
        &Scrolled::default(),
        0,
    );
}
