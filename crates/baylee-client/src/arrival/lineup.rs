//! The people and decks the viewer is already entitled to see at this table.

use super::{Destination, Journey};
#[cfg(not(target_arch = "wasm32"))]
use crate::rank_art::RankArt;
use crate::{
    Duel,
    hud::{UiFonts, palette, tf, tf_bold},
    shellkit::avatar,
};
use baylee_client_core::{
    i18n::{Lang, Phrase},
    lobby::{GameSummary, SeatKind},
};
use bevy::{prelude::*, window::PrimaryWindow};

#[cfg(not(target_arch = "wasm32"))]
mod ranked;

#[derive(Component)]
pub(super) struct Lineup;

/// This disc wears the frame of the format being played.
#[derive(Component)]
pub(crate) struct Portrait;

#[derive(Component)]
pub(super) struct Readiness {
    own: bool,
    local_ai: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct Seat {
    handle: String,
    own: bool,
    local_ai: bool,
    ai: Option<baylee_client_core::aiplayers::AiKind>,
    role: String,
    player: Award,
    deck: String,
    deck_award: Award,
}

#[derive(Clone, Default, PartialEq, Eq)]
struct Award {
    label: String,
    #[cfg(not(target_arch = "wasm32"))]
    badge: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))]
    frame: Option<RankArt>,
}

#[derive(Default, PartialEq, Eq)]
pub(super) struct Painted {
    seats: Vec<Seat>,
    columns: usize,
    compact: bool,
}

pub(super) fn mount(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Lineup,
        Node {
            position_type: PositionType::Absolute,
            top: percent(13),
            width: percent(94),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    journey: Res<Journey>,
    duel: Res<Duel>,
    time: Res<Time<Real>>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Option<Res<UiFonts>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    mut roots: Query<(Entity, &mut Visibility, &mut Node), With<Lineup>>,
    mut readiness: Query<(&Readiness, &mut Text, &mut TextColor)>,
    mut painted: Local<Painted>,
    #[cfg(not(target_arch = "wasm32"))] (socket, book, mut deck): ranked::Sources,
) {
    let Ok((root, mut visible, mut node)) = roots.single_mut() else {
        return;
    };
    if journey.destination != Destination::Table || journey.progress(time.elapsed_secs_f64()) > 0.0
    {
        visible.set_if_neq(Visibility::Hidden);
        if journey.destination != Destination::Table && !painted.seats.is_empty() {
            commands.entity(root).despawn_children();
            *painted = Painted::default();
        }
        return;
    }
    let Some(fonts) = fonts else { return };
    let lang = settings.map_or(Lang::En, |settings| Lang::of(&settings.lang));
    let canvas = windows.single().map_or(Vec2::new(1280.0, 720.0), |w| {
        crate::hud::scale::space(w, scale.as_deref())
    });
    let statics = duel.display_statics();
    let handover = lobby.as_ref().and_then(|lobby| lobby.lobby.table());
    let room = lobby.as_ref().and_then(|lobby| {
        let id = handover
            .map(|hand| hand.game_id.as_str())
            .or_else(|| statics.map(|statics| statics.game_id.as_str()))?;
        lobby.lobby.games().iter().find(|room| room.id == id)
    });

    #[cfg(not(target_arch = "wasm32"))]
    let enrich = {
        let socket = socket.as_deref().filter(|socket| {
            statics.is_none_or(|statics| {
                uuid::Uuid::parse_str(&statics.game_id)
                    .is_ok_and(|id| id.into_bytes() == socket.game_id)
            })
        });
        deck.poll(socket, lobby.as_deref(), time.elapsed_secs_f64());
        ranked::Details {
            socket,
            book: book.as_deref(),
            deck: deck.value(),
            lobby: lobby.as_deref(),
        }
    };

    let mut seats = seats(
        &duel,
        statics,
        handover,
        room,
        lang,
        #[cfg(not(target_arch = "wasm32"))]
        &enrich,
    );
    seats.sort_by_key(|seat| !seat.own);
    visible.set_if_neq(if seats.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    let compact = canvas.y < 590.0 || canvas.x < 710.0;
    let columns = ((canvas.x * 0.94 / if compact { 168.0 } else { 246.0 }) as usize)
        .clamp(1, if canvas.y < 460.0 { 7 } else { 4 });
    let next = Painted {
        seats,
        columns,
        compact,
    };
    if *painted != next {
        node.top = percent(if compact { 15 } else { 13 });
        node.row_gap = px(if compact { 5.0 } else { 12.0 });
        commands.entity(root).despawn_children();
        draw(
            &mut commands,
            root,
            &fonts,
            &next,
            lang,
            &journey,
            duel.ready_sent,
        );
        *painted = next;
    }
    for (state, mut label, mut color) in &mut readiness {
        let (word, tint) = ready(state, &journey, duel.ready_sent, lang);
        if label.0 != word {
            word.clone_into(&mut label.0);
        }
        color.set_if_neq(TextColor(tint));
    }
}

fn seats(
    duel: &Duel,
    statics: Option<&baylee_view::GameStatic>,
    handover: Option<&baylee_client_core::lobby::SeatHandover>,
    room: Option<&GameSummary>,
    lang: Lang,
    #[cfg(not(target_arch = "wasm32"))] enrich: &ranked::Details<'_>,
) -> Vec<Seat> {
    if let Some(statics) = statics {
        statics
            .seats
            .iter()
            .map(|identity| {
                let id = u32::from(identity.player.get());
                let seat = seat(
                    &identity.display_name,
                    !duel.watching && duel.replay.is_none() && statics.your_seat == identity.player,
                    identity.is_ai,
                    identity.team,
                    room.and_then(|room| listed_seat(room, id)),
                    lang,
                );
                #[cfg(not(target_arch = "wasm32"))]
                let mut seat = seat;
                #[cfg(not(target_arch = "wasm32"))]
                if duel.replay.is_none() {
                    enrich.seat(
                        &mut seat,
                        room.and_then(|room| listed_seat(room, id)),
                        duel.ai_badge(identity.player),
                        lang,
                    );
                }
                seat
            })
            .collect::<Vec<_>>()
    } else if let Some(room) = room {
        room.seats
            .iter()
            .filter(|chair| chair.taken || chair.kind == SeatKind::Ai)
            .map(|chair| {
                let seat = seat(
                    chair
                        .player
                        .as_deref()
                        .or(chair.ai.as_deref())
                        .unwrap_or(""),
                    handover.is_some_and(|hand| hand.seat == chair.seat),
                    chair.kind == SeatKind::Ai,
                    chair.team,
                    Some(chair),
                    lang,
                );
                #[cfg(not(target_arch = "wasm32"))]
                let mut seat = seat;
                #[cfg(not(target_arch = "wasm32"))]
                enrich.seat(&mut seat, Some(chair), None, lang);
                seat
            })
            .collect()
    } else {
        #[cfg(not(target_arch = "wasm32"))]
        {
            enrich.waiting_seats(lang)
        }
        #[cfg(target_arch = "wasm32")]
        {
            Vec::new()
        }
    }
}

fn listed_seat(room: &GameSummary, id: u32) -> Option<&baylee_client_core::lobby::GameSeat> {
    room.seats.iter().find(|chair| chair.seat == id)
}

fn seat(
    handle: &str,
    own: bool,
    ai: bool,
    team: Option<u8>,
    chair: Option<&baylee_client_core::lobby::GameSeat>,
    lang: Lang,
) -> Seat {
    let role = if own {
        Phrase::You.text(lang).into()
    } else if let Some(team) = team {
        Phrase::ArrivalTeam.fill(lang, &[&(u16::from(team) + 1).to_string()])
    } else if ai {
        Phrase::ArrivalSeatAi.text(lang).into()
    } else {
        String::new()
    };
    Seat {
        handle: if handle.is_empty() {
            Phrase::ArrivalWaiting.text(lang).into()
        } else {
            handle.into()
        },
        own,
        local_ai: ai,
        ai: ai.then_some(baylee_client_core::aiplayers::AiKind::House),
        role,
        player: Award::default(),
        deck: chair.filter(|chair| !chair.deck.is_empty()).map_or_else(
            || Phrase::ArrivalDeckUndisclosed.text(lang).into(),
            |chair| chair.deck.clone(),
        ),
        deck_award: Award::default(),
    }
}

fn rows(seats: &[Seat], columns: usize) -> impl Iterator<Item = &[Seat]> {
    let own = usize::from(seats.first().is_some_and(|seat| seat.own));
    let (own, others) = seats.split_at(own);
    let rows = (1..=others.len().div_ceil(columns))
        .rev()
        .scan(others, |left, rows| {
            let (row, rest) = left.split_at(left.len().div_ceil(rows));
            *left = rest;
            Some(row)
        });
    std::iter::once(own)
        .filter(|own| !own.is_empty())
        .chain(rows)
}

#[cfg(test)]
#[test]
fn the_viewer_has_a_row_and_the_seven_other_seats_form_balanced_rows() {
    let seats = (0..8)
        .map(|index| seat(&index.to_string(), index == 0, false, None, None, Lang::En))
        .collect::<Vec<_>>();
    let divided = rows(&seats, 3).collect::<Vec<_>>();
    assert_eq!(
        divided.iter().map(|row| row.len()).collect::<Vec<_>>(),
        [1, 3, 2, 2]
    );
    assert!(divided[0][0].own);
    assert_eq!(
        divided
            .into_iter()
            .flatten()
            .map(|seat| seat.handle.as_str())
            .collect::<Vec<_>>(),
        ["0", "1", "2", "3", "4", "5", "6", "7"],
    );
}

fn draw(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    board: &Painted,
    lang: Lang,
    journey: &Journey,
    local_ready: bool,
) {
    let compact = board.compact;
    for row in rows(&board.seats, board.columns) {
        let line = commands
            .spawn((
                Node {
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    column_gap: px(if compact { 5.0 } else { 12.0 }),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(line);
        for seat in row {
            let card = card(commands, fonts, seat, compact, lang, journey, local_ready);
            commands.entity(line).add_child(card);
        }
    }
}

fn ready(
    state: &Readiness,
    journey: &Journey,
    local_ready: bool,
    lang: Lang,
) -> (&'static str, Color) {
    let all = journey.total > 0 && journey.ready >= journey.total;
    if state.local_ai || all || (state.own && local_ready) {
        (
            Phrase::ArrivalSeatReady.text(lang),
            Color::srgb(0.55, 0.83, 0.69),
        )
    } else if state.own {
        (Phrase::ArrivalPreparing.text(lang), palette::ACCENT)
    } else {
        (Phrase::ArrivalWaiting.text(lang), palette::MUTED)
    }
}

fn card(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat: &Seat,
    compact: bool,
    lang: Lang,
    journey: &Journey,
    local_ready: bool,
) -> Entity {
    let accent = Color::srgb(0.89, 0.73, 0.47);
    let rim = if seat.own {
        accent.with_alpha(0.68)
    } else {
        Color::srgba(0.48, 0.49, 0.66, 0.5)
    };
    let card = commands
        .spawn((
            Node {
                width: px(if compact { 248.0 } else { 324.0 }),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                row_gap: px(if compact { 2.0 } else { 5.0 }),
                padding: UiRect::axes(
                    px(if compact { 6.0 } else { 11.0 }),
                    px(if compact { 4.0 } else { 8.0 }),
                ),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(10.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(if seat.own {
                Color::srgb(0.092, 0.081, 0.139)
            } else {
                Color::srgb(0.052, 0.057, 0.102)
            }),
            BorderColor::all(rim),
            crate::hud::soft_shadow(),
            Pickable::IGNORE,
        ))
        .id();
    let disc = portrait(commands, fonts, seat, compact);
    let status = readiness_label(commands, fonts, seat, compact, lang, journey, local_ready);
    let main = commands
        .spawn((
            Node {
                column_gap: px(7.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(disc)
        .id();
    commands.entity(main).with_children(|row| {
        row.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_width: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|text| {
            text.spawn((
                Text::new(seat.ai.map_or(seat.handle.as_str(), |_| {
                    baylee_client_core::aiplayers::display_name(&seat.handle)
                })),
                tf_bold(fonts, if compact { 13.0 } else { 17.0 }),
                TextColor(palette::INK),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
            let details = [&seat.role, &seat.player.label]
                .into_iter()
                .filter(|text| !text.is_empty())
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" · ");
            label(
                text,
                &details,
                fonts,
                if compact { 10.0 } else { 12.0 },
                if seat.own { accent } else { palette::MUTED },
            );
        });
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(art) = seat.player.badge {
            badge(row, art, if compact { 21.0 } else { 32.0 });
        }
    });
    commands.entity(card).add_child(main).with_children(|card| {
        deck_line(card, fonts, seat, compact, accent, rim, status);
    });
    card
}

fn readiness_label(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat: &Seat,
    compact: bool,
    lang: Lang,
    journey: &Journey,
    local_ready: bool,
) -> Entity {
    let state = Readiness {
        own: seat.own,
        local_ai: seat.local_ai,
    };
    let (word, tint) = ready(&state, journey, local_ready, lang);
    commands
        .spawn((
            state,
            Text::new(word),
            tf(fonts, if compact { 9.0 } else { 11.0 }),
            TextColor(tint),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
}

fn portrait(commands: &mut Commands, fonts: &UiFonts, seat: &Seat, compact: bool) -> Entity {
    let size = if compact { 34.0 } else { 53.0 };
    let disc = if let Some(kind) = seat.ai {
        let tint = crate::aibadge::ink(kind);
        commands
            .spawn((
                Node {
                    width: px(size),
                    height: px(size),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(size / 2.0)),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.13)),
                BorderColor::all(tint.with_alpha(0.65)),
                Pickable::IGNORE,
            ))
            .with_children(|disc| {
                disc.spawn((
                    Text::new(crate::aibadge::glyph(kind).to_string()),
                    crate::hud::icon_tf(fonts, size * 0.40),
                    TextColor(tint),
                    Pickable::IGNORE,
                ));
            })
            .id()
    } else {
        avatar::disc(commands, fonts, &seat.handle, size)
    };
    commands.entity(disc).insert(Portrait);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(frame) = seat.player.frame {
        commands.entity(disc).with_children(|disc| {
            disc.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                frame,
                ZIndex(1),
                Pickable::IGNORE,
            ));
        });
        commands.queue(move |world: &mut World| {
            if let Some(avatar) = world.get::<avatar::Avatar>(disc) {
                world
                    .entity_mut(avatar.plate)
                    .insert(bevy::ui::UiTransform::from_scale(Vec2::splat(
                        frame.portrait_scale(),
                    )));
            }
        });
    }
    disc
}

fn deck_line(
    card: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    seat: &Seat,
    compact: bool,
    accent: Color,
    rim: Color,
    status: Entity,
) {
    card.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(5.0),
            border: UiRect::top(px(1.0)),
            padding: UiRect::top(px(if compact { 2.0 } else { 4.0 })),
            ..default()
        },
        BorderColor::all(rim.with_alpha(0.30)),
        Pickable::IGNORE,
    ))
    .with_children(|bar| {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(art) = seat.deck_award.badge {
            badge(bar, art, if compact { 16.0 } else { 23.0 });
        }
        bar.spawn((
            Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                min_width: px(0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|text| {
            label(
                text,
                &seat.deck,
                fonts,
                if compact { 10.0 } else { 13.0 },
                palette::INK,
            );
            if !seat.deck_award.label.is_empty() {
                label(
                    text,
                    &seat.deck_award.label,
                    fonts,
                    if compact { 9.0 } else { 11.0 },
                    accent,
                );
            }
        });
    })
    .add_child(status);
}

#[cfg(not(target_arch = "wasm32"))]
fn badge(parent: &mut ChildSpawnerCommands, art: RankArt, size: f32) {
    parent.spawn((
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            ..default()
        },
        art,
        Pickable::IGNORE,
    ));
}

fn label(parent: &mut ChildSpawnerCommands, value: &str, fonts: &UiFonts, size: f32, ink: Color) {
    parent.spawn((
        Text::new(value),
        tf(fonts, size),
        TextColor(ink),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    ));
}
