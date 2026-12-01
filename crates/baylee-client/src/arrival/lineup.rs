//! The people and decks the viewer is already entitled to see at this table.
//!
//! Built once per structural [`LayoutKey`] (seat count, layout mode, viewport
//! dimensions, language) and updated strictly **in place** when async data
//! (handles, profiles, awards, deck ratings, readiness) arrives — never calling
//! `despawn_children()` on data enrichment — with fixed-geometry reserved slots
//! for rank emblems, portrait frames, awards, and deck stats so frame 1 renders
//! rock-solid with zero flicker or layout shift.

use super::{Destination, Journey};
#[cfg(not(target_arch = "wasm32"))]
use crate::rank_art::RankArt;
use crate::{
    Duel,
    hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold},
    shellkit::avatar,
};
use baylee_client_core::{
    i18n::{Lang, Phrase},
    lobby::{GameSummary, SeatKind},
};
use bevy::{prelude::*, window::PrimaryWindow};

#[cfg(not(target_arch = "wasm32"))]
mod ranked;

const GOLD_ACCENT: Color = Color::srgb(0.90, 0.74, 0.45);
const SURFACE_OWN: Color = Color::srgba(0.088, 0.080, 0.132, 0.92);
const SURFACE_OTHER: Color = Color::srgba(0.052, 0.058, 0.098, 0.90);
const INSET_BG: Color = Color::srgba(0.028, 0.032, 0.056, 0.82);
const CHIP_BG: Color = Color::srgba(0.11, 0.10, 0.16, 0.86);
const CHIP_GOLD_BG: Color = Color::srgba(0.18, 0.14, 0.07, 0.88);
const EMERALD: Color = Color::srgb(0.49, 0.84, 0.65);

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

#[derive(Component)]
pub(super) struct ReadinessText {
    own: bool,
    local_ai: bool,
}

#[derive(Component)]
pub(super) struct ReadinessIcon {
    own: bool,
    local_ai: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotField {
    CardFrame,
    TopBar,
    Name,
    IdentityPill,
    IdentityIcon,
    IdentityText,
    PlayerBadgeHolder,
    PlayerBadgeArt,
    PlayerBadgeFallback,
    PortraitFrameArt,
    PlayerRank,
    PlayerElo,
    SeasonRecord,
    CareerRecord,
    AwardsEmpty,
    PlayerAwardChip(u8),
    PlayerAwardBadge(u8),
    PlayerAwardIcon(u8),
    PlayerAwardText(u8),
    DeckBadgeHolder,
    DeckBadgeArt,
    DeckFallbackIcon,
    DeckName,
    DeckRank,
    DeckRecord,
    DeckAwardChip(u8),
    DeckAwardBadge(u8),
    DeckAwardText(u8),
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct SeatSlot {
    seat: usize,
    field: SlotField,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Honour {
    pub(super) label: String,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) badge: Option<RankArt>,
    pub(super) gold: bool,
}

#[derive(Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(super) struct Seat {
    pub(super) handle: String,
    pub(super) own: bool,
    pub(super) local_ai: bool,
    pub(super) ai: Option<baylee_client_core::aiplayers::AiKind>,
    pub(super) identity_badge: String,
    pub(super) is_ranked: bool,
    pub(super) format_label: String,
    pub(super) tier_index: Option<u8>,
    pub(super) player_rank: String,
    pub(super) player_elo: String,
    pub(super) season_record: String,
    pub(super) career_record: String,
    pub(super) player_awards: Vec<Honour>,
    pub(super) deck_name: String,
    pub(super) deck_private: bool,
    pub(super) deck_rank: String,
    pub(super) deck_record: String,
    pub(super) deck_awards: Vec<Honour>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) player_badge: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) player_frame: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) deck_badge: Option<RankArt>,
}

/// Structural layout signature: only when this changes do card skeletons get
/// rebuilt. All async seat/rank/award/deck enrichment updates slots in place.
#[derive(Clone, PartialEq, Eq)]
struct LayoutKey {
    count: usize,
    versus: bool,
    columns: usize,
    compact: bool,
    lang: Lang,
    card_w: u16,
    card_h: u16,
    stage_w: u16,
    top_px: u16,
    bottom_px: u16,
    vs_top_px: u16,
    ai_kinds: Vec<Option<baylee_client_core::aiplayers::AiKind>>,
    portrait_handles: Vec<String>,
}

#[derive(Default)]
pub(super) struct Painted {
    layout: Option<LayoutKey>,
    seats: Vec<Seat>,
}

/// Computed responsive geometry for the lineup band inside `Cover`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    versus: bool,
    columns: usize,
    compact: bool,
    card_w: f32,
    card_h: f32,
    stage_w: f32,
    top_px: f32,
    bottom_px: f32,
    /// Offset from the top of `Lineup` (`top_px`) to the top of the `VS` pill,
    /// anchored cleanly below `loading.wesl`'s three milestone lights (`0.675 * h`).
    vs_top_px: f32,
}

fn compute_metrics(canvas: Vec2, seat_count: usize) -> Metrics {
    let w = canvas.x.max(320.0);
    let h = canvas.y.max(320.0);
    let compact = h < 600.0 || w < 940.0;
    let top_px = if compact {
        (h * 0.13).clamp(58.0, 92.0)
    } else {
        (h * 0.125).clamp(84.0, 126.0)
    };
    let bottom_px = if compact {
        (h * 0.25).clamp(118.0, 172.0)
    } else {
        (h * 0.235).clamp(164.0, 214.0)
    };
    let band_h = (h - top_px - bottom_px).max(180.0);
    // In `loading.wesl`, the astrolabe is centered at `0.44 * h` and the three
    // preparation milestone lights sit at `(0.44 + 0.235) * h = 0.675 * h`.
    // Placing `VS` 16px below the lights guarantees zero collision at 720p/900p/1080p.
    let vs_top_px = (h * 0.675 + 16.0 - top_px).max(0.0);

    // 1v1 flanking Versus layout on desktop widths (including 1280x720, 1440x900, 1920x1080):
    // leaves the central astrolabe (`0.428 * h` diameter) completely unobstructed!
    let versus = seat_count == 2 && !compact;
    if versus {
        let astrolabe_clear = (h * 0.43 + 28.0).clamp(260.0, 504.0);
        let stage_w = (w - 64.0).clamp(860.0, 1520.0);
        let max_card_for_astrolabe = ((stage_w - astrolabe_clear) * 0.5).floor();
        let card_w = max_card_for_astrolabe.clamp(370.0, 488.0);
        let card_h = (band_h - 16.0).clamp(330.0, 436.0);
        return Metrics {
            versus: true,
            columns: 2,
            compact: false,
            card_w,
            card_h,
            stage_w,
            top_px,
            bottom_px,
            vs_top_px,
        };
    }

    let columns = if seat_count <= 2 {
        seat_count.max(1)
    } else if seat_count <= 4 {
        2
    } else if w >= 1200.0 && seat_count <= 6 {
        3
    } else if w >= 1360.0 {
        4
    } else {
        ((w * 0.92 / if compact { 210.0 } else { 310.0 }) as usize).clamp(2, 4)
    };
    let rows_needed = seat_count.max(1).div_ceil(columns).max(1);
    let stage_w = (w - 48.0).clamp(300.0, 1440.0);
    let col_gap = if compact { 8.0 } else { 14.0 };
    #[expect(clippy::cast_precision_loss, reason = "columns is 1..=4")]
    let col_f = columns as f32;
    let card_w = ((stage_w - col_gap * (col_f - 1.0)) / col_f)
        .floor()
        .clamp(if compact { 210.0 } else { 290.0 }, 440.0);
    let row_gap = if compact { 8.0 } else { 12.0 };
    #[expect(clippy::cast_precision_loss, reason = "rows_needed is 1..=8")]
    let row_f = rows_needed as f32;
    let card_h = ((band_h - row_gap * (row_f - 1.0)) / row_f)
        .floor()
        .clamp(124.0, if rows_needed <= 2 { 196.0 } else { 172.0 });

    Metrics {
        versus: false,
        columns,
        compact,
        card_w,
        card_h,
        stage_w,
        top_px,
        bottom_px,
        vs_top_px,
    }
}

pub(super) fn mount(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Lineup,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(90.0),
            bottom: Val::Px(170.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

fn lineup_fonts_ready(fonts: &UiFonts, assets: &AssetServer) -> bool {
    assets.is_loaded_with_dependencies(fonts.text.id())
        && assets.is_loaded_with_dependencies(fonts.bold.id())
        && assets.is_loaded_with_dependencies(fonts.icons.id())
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) type SlotRow<'w> = (
    Entity,
    &'w SeatSlot,
    &'w mut Node,
    Option<&'w mut Text>,
    Option<&'w mut TextColor>,
    Option<&'w mut BorderColor>,
    Option<&'w mut BackgroundColor>,
    Option<&'w mut Visibility>,
    Option<&'w RankArt>,
);

#[cfg(target_arch = "wasm32")]
pub(super) type SlotRow<'w> = (
    Entity,
    &'w SeatSlot,
    &'w mut Node,
    Option<&'w mut Text>,
    Option<&'w mut TextColor>,
    Option<&'w mut BorderColor>,
    Option<&'w mut BackgroundColor>,
    Option<&'w mut Visibility>,
);

pub(super) type SlotFilter = (
    Without<Lineup>,
    Without<ReadinessText>,
    Without<ReadinessIcon>,
);

#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)]
pub(super) fn sync(
    mut commands: Commands,
    journey: Res<Journey>,
    duel: Res<Duel>,
    time: Res<Time<Real>>,
    (lobby, settings, fonts, assets, scale): (
        Option<Res<crate::lobby::LobbyState>>,
        Option<Res<crate::settings::ClientSettings>>,
        Option<Res<UiFonts>>,
        Option<Res<AssetServer>>,
        Option<Res<UiScale>>,
    ),
    windows: Query<&Window, With<PrimaryWindow>>,
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))] dev_preview: Option<
        Res<super::DevPreview>,
    >,
    mut roots: Query<(Entity, &mut Visibility, &mut Node), With<Lineup>>,
    (mut readiness_pills, mut readiness_texts, mut readiness_icons): (
        Query<(&Readiness, &mut BorderColor, &mut BackgroundColor), Without<SeatSlot>>,
        Query<(&ReadinessText, &mut Text, &mut TextColor), Without<SeatSlot>>,
        Query<
            (&ReadinessIcon, &mut Text, &mut TextColor),
            (Without<ReadinessText>, Without<SeatSlot>),
        >,
    ),
    mut slot_nodes: Query<SlotRow<'_>, SlotFilter>,
    mut painted: Local<Painted>,
    #[cfg(not(target_arch = "wasm32"))] (socket, book, mut deck): ranked::Sources,
) {
    let Ok((root, mut visible, mut node)) = roots.single_mut() else {
        return;
    };
    if journey.destination != Destination::Table || journey.progress(time.elapsed_secs_f64()) > 0.0
    {
        visible.set_if_neq(Visibility::Hidden);
        if journey.destination != Destination::Table && painted.layout.is_some() {
            commands.entity(root).despawn_children();
            *painted = Painted::default();
        }
        return;
    }
    let Some(fonts) = fonts else { return };
    if let Some(assets) = assets.as_deref()
        && !lineup_fonts_ready(&fonts, assets)
    {
        visible.set_if_neq(Visibility::Hidden);
        return;
    }

    let lang = settings.map_or(Lang::En, |settings| Lang::of(&settings.lang));
    let canvas = windows.single().map_or(Vec2::new(1280.0, 720.0), |w| {
        crate::hud::scale::space(w, scale.as_deref())
    });

    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    let preview_seats = dev_preview
        .as_deref()
        .and_then(|p| p.mode)
        .map(|mode| ranked::dev_preview_seats(mode, lang));

    #[cfg(not(all(feature = "dev-control", not(target_arch = "wasm32"))))]
    let preview_seats: Option<Vec<Seat>> = None;

    let mut seats = if let Some(preview) = preview_seats {
        preview
    } else {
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

        collect_seats(
            &duel,
            statics,
            handover,
            room,
            lobby.as_deref(),
            lang,
            #[cfg(not(target_arch = "wasm32"))]
            &enrich,
        )
    };
    seats.sort_by_key(|seat| !seat.own);

    #[cfg(not(target_arch = "wasm32"))]
    if let Some(assets) = assets.as_deref() {
        ranked::warm_seat_art(&seats, assets);
    }

    if seats.is_empty() {
        visible.set_if_neq(Visibility::Hidden);
        return;
    }

    let m = compute_metrics(canvas, seats.len());
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let key = LayoutKey {
        count: seats.len(),
        versus: m.versus,
        columns: m.columns,
        compact: m.compact,
        lang,
        card_w: m.card_w.round() as u16,
        card_h: m.card_h.round() as u16,
        stage_w: m.stage_w.round() as u16,
        top_px: m.top_px.round() as u16,
        bottom_px: m.bottom_px.round() as u16,
        vs_top_px: m.vs_top_px.round() as u16,
        ai_kinds: seats.iter().map(|s| s.ai).collect(),
        portrait_handles: seats
            .iter()
            .map(|s| {
                if s.ai.is_some() {
                    String::new()
                } else {
                    s.handle.clone()
                }
            })
            .collect(),
    };

    if painted.layout.as_ref() != Some(&key) {
        node.top = Val::Px(m.top_px);
        node.bottom = Val::Px(m.bottom_px);
        node.row_gap = Val::Px(if m.compact { 8.0 } else { 12.0 });
        commands.entity(root).despawn_children();
        draw_layout(
            &mut commands,
            root,
            &fonts,
            &seats,
            m,
            lang,
            &journey,
            duel.ready_sent,
        );
        painted.layout = Some(key);
        painted.seats = seats;
    } else if painted.seats != seats {
        // In-place update: ZERO despawns, ZERO layout rebuilds, ZERO flicker!
        apply_slot_updates(&mut commands, &mut slot_nodes, &seats, lang);
        painted.seats = seats;
    }

    visible.set_if_neq(Visibility::Inherited);

    for (state, mut border, mut bg) in &mut readiness_pills {
        let (_, _, tint) = ready_state(state.own, state.local_ai, &journey, duel.ready_sent, lang);
        border.set_if_neq(BorderColor::all(tint.with_alpha(0.45)));
        bg.set_if_neq(BackgroundColor(tint.with_alpha(0.11)));
    }
    for (state, mut text, mut color) in &mut readiness_texts {
        let (_, word, tint) =
            ready_state(state.own, state.local_ai, &journey, duel.ready_sent, lang);
        if text.0 != word {
            word.clone_into(&mut text.0);
        }
        color.set_if_neq(TextColor(tint));
    }
    for (state, mut text, mut color) in &mut readiness_icons {
        let (icon, _, tint) =
            ready_state(state.own, state.local_ai, &journey, duel.ready_sent, lang);
        let s = icon.to_string();
        if text.0 != s {
            text.0 = s;
        }
        color.set_if_neq(TextColor(tint));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn apply_slot_updates(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    seats: &[Seat],
    lang: Lang,
) {
    for (entity, slot, mut snode, stext, scolor, sborder, sbg, svis, sart) in slot_nodes.iter_mut()
    {
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        update_slot_in_place(
            commands,
            entity,
            slot.field,
            seat,
            lang,
            &mut snode,
            stext,
            scolor,
            sborder,
            sbg,
            svis,
            sart.copied(),
        );
    }
}

#[cfg(target_arch = "wasm32")]
fn apply_slot_updates(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    seats: &[Seat],
    lang: Lang,
) {
    for (entity, slot, mut snode, stext, scolor, sborder, sbg, svis) in slot_nodes.iter_mut() {
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        update_slot_in_place(
            commands, entity, slot.field, seat, lang, &mut snode, stext, scolor, sborder, sbg, svis,
        );
    }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn update_slot_in_place(
    commands: &mut Commands,
    entity: Entity,
    field: SlotField,
    seat: &Seat,
    lang: Lang,
    node: &mut Node,
    mut text: Option<Mut<'_, Text>>,
    mut color: Option<Mut<'_, TextColor>>,
    mut border: Option<Mut<'_, BorderColor>>,
    mut bg: Option<Mut<'_, BackgroundColor>>,
    mut vis: Option<Mut<'_, Visibility>>,
    #[cfg(not(target_arch = "wasm32"))] current_art: Option<RankArt>,
) {
    let accent = seat_accent(seat);
    let rim = seat_rim(seat, accent);
    let set_text = |text: Option<&mut Mut<'_, Text>>, value: &str| {
        if let Some(t) = text
            && t.0 != value
        {
            value.clone_into(&mut t.0);
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let sync_art = |commands: &mut Commands,
                    entity: Entity,
                    wanted: Option<RankArt>,
                    current: Option<RankArt>,
                    vis: Option<&mut Mut<'_, Visibility>>| {
        if let Some(art) = wanted {
            if current != Some(art) {
                commands.entity(entity).try_insert(art);
            }
            if let Some(v) = vis {
                v.set_if_neq(Visibility::Inherited);
            }
        } else if let Some(v) = vis {
            v.set_if_neq(Visibility::Hidden);
        }
    };

    match field {
        SlotField::CardFrame => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(rim));
            }
        }
        SlotField::TopBar => {
            if let Some(b) = bg.as_mut() {
                b.set_if_neq(BackgroundColor(accent.with_alpha(if seat.own {
                    0.88
                } else {
                    0.58
                })));
            }
        }
        SlotField::Name => {
            set_text(text.as_mut(), display_handle(seat));
        }
        SlotField::IdentityPill => {
            let tint = identity_tint(seat);
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(tint.with_alpha(0.45)));
            }
            if let Some(b) = bg.as_mut() {
                b.set_if_neq(BackgroundColor(tint.with_alpha(0.13)));
            }
        }
        SlotField::IdentityIcon => {
            let icon = seat
                .ai
                .map_or(glyph::PERSON, crate::aibadge::glyph)
                .to_string();
            set_text(text.as_mut(), &icon);
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(identity_tint(seat)));
            }
        }
        SlotField::IdentityText => {
            set_text(text.as_mut(), &seat.identity_badge);
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(identity_tint(seat)));
            }
        }
        SlotField::PlayerBadgeHolder => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(accent.with_alpha(0.36)));
            }
        }
        SlotField::PlayerBadgeArt => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_art(
                commands,
                entity,
                seat.player_badge,
                current_art,
                vis.as_mut(),
            );
        }
        SlotField::PlayerBadgeFallback => {
            #[cfg(not(target_arch = "wasm32"))]
            let show = seat.player_badge.is_none();
            #[cfg(target_arch = "wasm32")]
            let show = true;
            if let Some(v) = vis.as_mut() {
                v.set_if_neq(if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
        SlotField::PortraitFrameArt => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_art(
                commands,
                entity,
                seat.player_frame,
                current_art,
                vis.as_mut(),
            );
        }
        SlotField::PlayerRank => {
            let val = if seat.player_rank.is_empty() {
                if seat.format_label.is_empty() {
                    Phrase::ArrivalWaiting.text(lang)
                } else {
                    seat.format_label.as_str()
                }
            } else {
                seat.player_rank.as_str()
            };
            set_text(text.as_mut(), val);
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(accent));
            }
        }
        SlotField::PlayerElo => {
            set_text(text.as_mut(), &seat.player_elo);
            if let Some(v) = vis.as_mut() {
                v.set_if_neq(if seat.player_elo.is_empty() {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                });
            }
        }
        SlotField::SeasonRecord => {
            set_text(text.as_mut(), &seat.season_record);
        }
        SlotField::CareerRecord => {
            set_text(text.as_mut(), &seat.career_record);
        }
        SlotField::AwardsEmpty => {
            let empty = seat.player_awards.is_empty();
            if let Some(v) = vis.as_mut() {
                v.set_if_neq(if empty {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
            node.display = if empty { Display::Flex } else { Display::None };
        }
        SlotField::PlayerAwardChip(idx) => {
            let honour = seat.player_awards.get(usize::from(idx));
            node.display = if honour.is_some() {
                Display::Flex
            } else {
                Display::None
            };
            if let Some(h) = honour {
                if let Some(b) = border.as_mut() {
                    b.set_if_neq(BorderColor::all(if h.gold {
                        GOLD_ACCENT.with_alpha(0.50)
                    } else {
                        Color::srgba(0.55, 0.58, 0.72, 0.36)
                    }));
                }
                if let Some(b) = bg.as_mut() {
                    b.set_if_neq(BackgroundColor(if h.gold { CHIP_GOLD_BG } else { CHIP_BG }));
                }
            }
        }
        SlotField::PlayerAwardBadge(idx) => {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let wanted = seat
                    .player_awards
                    .get(usize::from(idx))
                    .and_then(|h| h.badge);
                node.display = if wanted.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
                sync_art(commands, entity, wanted, current_art, vis.as_mut());
            }
        }
        SlotField::PlayerAwardIcon(idx) => {
            let show = seat.player_awards.get(usize::from(idx)).is_some_and(|h| {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    h.badge.is_none()
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let _ = h;
                    true
                }
            });
            node.display = if show { Display::Flex } else { Display::None };
        }
        SlotField::PlayerAwardText(idx) => {
            if let Some(h) = seat.player_awards.get(usize::from(idx)) {
                set_text(text.as_mut(), &h.label);
            }
        }
        SlotField::DeckBadgeHolder => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(rim.with_alpha(0.45)));
            }
        }
        SlotField::DeckBadgeArt => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_art(commands, entity, seat.deck_badge, current_art, vis.as_mut());
        }
        SlotField::DeckFallbackIcon => {
            #[cfg(not(target_arch = "wasm32"))]
            let show = seat.deck_badge.is_none();
            #[cfg(target_arch = "wasm32")]
            let show = true;
            if let Some(v) = vis.as_mut() {
                v.set_if_neq(if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
            let icon = if seat.deck_private {
                glyph::LOCK
            } else {
                glyph::LIBRARY
            }
            .to_string();
            set_text(text.as_mut(), &icon);
        }
        SlotField::DeckName => {
            set_text(text.as_mut(), &seat.deck_name);
        }
        SlotField::DeckRank => {
            set_text(text.as_mut(), &seat.deck_rank);
        }
        SlotField::DeckRecord => {
            set_text(text.as_mut(), &seat.deck_record);
        }
        SlotField::DeckAwardChip(idx) => {
            let honour = seat.deck_awards.get(usize::from(idx));
            node.display = if honour.is_some() {
                Display::Flex
            } else {
                Display::None
            };
        }
        SlotField::DeckAwardBadge(idx) => {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let wanted = seat.deck_awards.get(usize::from(idx)).and_then(|h| h.badge);
                node.display = if wanted.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
                sync_art(commands, entity, wanted, current_art, vis.as_mut());
            }
        }
        SlotField::DeckAwardText(idx) => {
            if let Some(h) = seat.deck_awards.get(usize::from(idx)) {
                set_text(text.as_mut(), &h.label);
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (commands, entity);
}

fn format_display(raw: &str) -> String {
    let trimmed = raw.trim();
    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::with_capacity(trimmed.len());
    out.extend(first.to_uppercase());
    out.push_str(chars.as_str());
    out
}

#[allow(clippy::too_many_lines)]
fn collect_seats(
    duel: &Duel,
    statics: Option<&baylee_view::GameStatic>,
    handover: Option<&baylee_client_core::lobby::SeatHandover>,
    room: Option<&GameSummary>,
    lobby: Option<&crate::lobby::LobbyState>,
    lang: Lang,
    #[cfg(not(target_arch = "wasm32"))] enrich: &ranked::Details<'_>,
) -> Vec<Seat> {
    let fallback_deck = lobby
        .and_then(|l| l.lobby.played_deck().or_else(|| l.lobby.next_deck()))
        .map(|d| (d.name.as_str(), format_display(&d.format)));

    if let Some(statics) = statics {
        statics
            .seats
            .iter()
            .map(|identity| {
                let id = u32::from(identity.player.get());
                let own =
                    !duel.watching && duel.replay.is_none() && statics.your_seat == identity.player;
                let mut s = seat(
                    &identity.display_name,
                    own,
                    identity.is_ai,
                    identity.team,
                    room.and_then(|room| listed_seat(room, id)),
                    lang,
                );
                if let Some((name, ref fmt)) = fallback_deck {
                    if own
                        && s.deck_name == Phrase::ArrivalDeckUndisclosed.text(lang)
                        && !name.is_empty()
                    {
                        name.clone_into(&mut s.deck_name);
                    }
                    // Carry the table format consistently onto local/house seats so
                    // frame 0 (pre-GameStatic) matches GameStatic character-for-character.
                    if !fmt.is_empty() && (own || (identity.is_ai && room.is_none())) {
                        if s.format_label.is_empty() {
                            fmt.clone_into(&mut s.format_label);
                        }
                        if s.deck_rank.is_empty() {
                            fmt.clone_into(&mut s.deck_rank);
                        }
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                if duel.replay.is_none() {
                    enrich.seat(
                        &mut s,
                        room.and_then(|room| listed_seat(room, id)),
                        duel.ai_badge(identity.player),
                        lang,
                    );
                }
                s
            })
            .collect()
    } else if let Some(room) = room {
        room.seats
            .iter()
            .filter(|chair| chair.taken || chair.kind == SeatKind::Ai)
            .map(|chair| {
                let mut s = seat(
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
                enrich.seat(&mut s, Some(chair), None, lang);
                s
            })
            .collect()
    } else {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let ranked_waiting = enrich.waiting_seats(lang);
            if !ranked_waiting.is_empty() {
                return ranked_waiting;
            }
        }
        // Stage local / PlayHouse seats on frame 0 before `GameStatic` arrives
        // so the loading screen opens complete with zero pop-in!
        if let (Some(hand), Some(lobby)) = (handover, lobby)
            && hand.local
        {
            // Match `lobby::offline::seat_names` character-for-character so
            // frame 0 matches `GameStatic` with zero handle or layout shift!
            let mut own_seat = seat(Phrase::You.text(lang), true, false, None, None, lang);
            if let Some((name, ref fmt)) = fallback_deck {
                if !name.is_empty() {
                    name.clone_into(&mut own_seat.deck_name);
                }
                if !fmt.is_empty() {
                    fmt.clone_into(&mut own_seat.format_label);
                    fmt.clone_into(&mut own_seat.deck_rank);
                }
            }
            let diff_wire = baylee_core::preset::AIProfile::NAMED
                .get(lobby.play.difficulty)
                .map_or("steady", |(wire, _)| *wire);
            let level = baylee_client_core::i18n::ai_name(lang, diff_wire).unwrap_or("AI");
            let house_label = format!("{level} 1");
            let mut house_seat = seat(&house_label, false, true, None, None, lang);
            if let Some((_, ref fmt)) = fallback_deck
                && !fmt.is_empty()
            {
                fmt.clone_into(&mut house_seat.format_label);
                fmt.clone_into(&mut house_seat.deck_rank);
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                enrich.seat(&mut own_seat, None, None, lang);
                enrich.seat(&mut house_seat, None, None, lang);
            }
            return vec![own_seat, house_seat];
        }
        Vec::new()
    }
}

fn listed_seat(room: &GameSummary, id: u32) -> Option<&baylee_client_core::lobby::GameSeat> {
    room.seats.iter().find(|chair| chair.seat == id)
}

pub(super) fn seat(
    handle: &str,
    own: bool,
    ai: bool,
    team: Option<u8>,
    chair: Option<&baylee_client_core::lobby::GameSeat>,
    lang: Lang,
) -> Seat {
    let identity_badge = if own {
        format!(
            "{} · {}",
            Phrase::You.text(lang),
            Phrase::ProfilePlayer.text(lang)
        )
    } else if let Some(team) = team {
        Phrase::ArrivalTeam.fill(lang, &[&(u16::from(team) + 1).to_string()])
    } else if ai {
        Phrase::ArrivalSeatAi.text(lang).into()
    } else {
        Phrase::ProfilePlayer.text(lang).into()
    };
    let format_label = chair
        .filter(|c| !c.format.is_empty())
        .map_or_default(|c| format_display(&c.format));
    Seat {
        handle: if handle.is_empty() {
            Phrase::ArrivalWaiting.text(lang).into()
        } else {
            handle.into()
        },
        own,
        local_ai: ai,
        ai: ai.then_some(baylee_client_core::aiplayers::AiKind::House),
        identity_badge,
        is_ranked: false,
        format_label: format_label.clone(),
        tier_index: None,
        player_rank: String::new(),
        player_elo: String::new(),
        season_record: String::new(),
        career_record: String::new(),
        player_awards: Vec::new(),
        deck_name: chair.filter(|chair| !chair.deck.is_empty()).map_or_else(
            || Phrase::ArrivalDeckUndisclosed.text(lang).into(),
            |chair| chair.deck.clone(),
        ),
        deck_private: false,
        deck_rank: format_label,
        deck_record: String::new(),
        deck_awards: Vec::new(),
        #[cfg(not(target_arch = "wasm32"))]
        player_badge: None,
        #[cfg(not(target_arch = "wasm32"))]
        player_frame: None,
        #[cfg(not(target_arch = "wasm32"))]
        deck_badge: None,
    }
}

fn display_handle(seat: &Seat) -> &str {
    seat.ai.map_or(seat.handle.as_str(), |_| {
        baylee_client_core::aiplayers::display_name(&seat.handle)
    })
}

fn seat_accent(seat: &Seat) -> Color {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(tier) = seat.tier_index {
        return RankArt::tier_metal(tier);
    }
    if seat.own {
        GOLD_ACCENT
    } else {
        Color::srgb(0.68, 0.72, 0.86)
    }
}

fn seat_gem(seat: &Seat) -> Color {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(tier) = seat.tier_index {
        return RankArt::tier_gem(tier);
    }
    GOLD_ACCENT
}

fn seat_rim(seat: &Seat, accent: Color) -> Color {
    if seat.own || seat.is_ranked {
        accent.with_alpha(if seat.own { 0.72 } else { 0.56 })
    } else {
        Color::srgba(0.48, 0.52, 0.68, 0.48)
    }
}

fn identity_tint(seat: &Seat) -> Color {
    if let Some(kind) = seat.ai {
        crate::aibadge::ink(kind)
    } else if seat.own {
        GOLD_ACCENT
    } else {
        Color::srgb(0.72, 0.78, 0.88)
    }
}

fn ready_state(
    own: bool,
    local_ai: bool,
    journey: &Journey,
    local_ready: bool,
    lang: Lang,
) -> (char, &'static str, Color) {
    let all = journey.total > 0 && journey.ready >= journey.total;
    if local_ai || all || (own && local_ready) {
        (glyph::CHECK, Phrase::ArrivalSeatReady.text(lang), EMERALD)
    } else if own {
        (
            glyph::HOURGLASS,
            Phrase::ArrivalPreparing.text(lang),
            GOLD_ACCENT,
        )
    } else {
        (
            glyph::HOURGLASS,
            Phrase::ArrivalWaiting.text(lang),
            palette::MUTED,
        )
    }
}

#[cfg(test)]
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

#[allow(clippy::too_many_arguments)]
fn draw_layout(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    seats: &[Seat],
    m: Metrics,
    lang: Lang,
    journey: &Journey,
    local_ready: bool,
) {
    if m.versus && seats.len() == 2 {
        let stage = commands
            .spawn((
                Node {
                    width: Val::Px(m.stage_w),
                    max_width: Val::Percent(96.0),
                    height: Val::Px(m.card_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(stage);

        let left = spawn_dossier_card(
            commands,
            fonts,
            0,
            &seats[0],
            m.card_w,
            m.card_h,
            false,
            lang,
            journey,
            local_ready,
        );
        let center = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Percent(100.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let right = spawn_dossier_card(
            commands,
            fonts,
            1,
            &seats[1],
            m.card_w,
            m.card_h,
            false,
            lang,
            journey,
            local_ready,
        );
        commands.entity(stage).add_children(&[left, center, right]);
        let crest = spawn_versus_crest(commands, fonts, seats[0].is_ranked, m.vs_top_px);
        commands.entity(root).add_child(crest);
        return;
    }

    // 3..=8 seats or compact viewports: balanced multi-column grid.
    let mut seat_idx = 0usize;
    let col_gap = if m.compact { 8.0 } else { 14.0 };
    for chunk in seats.chunks(m.columns) {
        let line = commands
            .spawn((
                Node {
                    width: Val::Px(m.stage_w),
                    max_width: Val::Percent(96.0),
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(col_gap),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(line);
        for seat in chunk {
            let card = spawn_compact_card(
                commands,
                fonts,
                seat_idx,
                seat,
                m.card_w,
                m.card_h,
                m.compact,
                lang,
                journey,
                local_ready,
            );
            commands.entity(line).add_child(card);
            seat_idx += 1;
        }
    }
}

/// Floating `V S` crest anchored cleanly below `loading.wesl`'s three
/// milestone lights (`0.675 * h + 16px`), guaranteeing zero overlap across
/// 1280×720, 1440×900, and 1920×1080.
fn spawn_versus_crest(
    commands: &mut Commands,
    fonts: &UiFonts,
    ranked: bool,
    vs_top_px: f32,
) -> Entity {
    let accent = if ranked {
        GOLD_ACCENT
    } else {
        Color::srgb(0.76, 0.74, 0.66)
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(vs_top_px),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|mid| {
            mid.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(999.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.04, 0.07, 0.82)),
                BorderColor::all(accent.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                pill.spawn((
                    Text::new("V S"),
                    TextFont {
                        font: fonts.serif.clone().into(),
                        font_size: 14.0.into(),
                        ..default()
                    },
                    TextColor(accent),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
        })
        .id()
}

/// Full desktop 1v1 dossier card with fixed-geometry sections for:
/// 1. Player Portrait + Name + Human/AI Pill + Readiness Pill + League Emblem
/// 2. Ranked Standing + Elo + Season & Career W/L Stats
/// 3. Player Auszeichnungen (up to 3 award chips in a reserved band)
/// 4. Deck Name + Deck Emblem + Deck Rank/Record + Deck Auszeichnungen (up to 2)
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn spawn_dossier_card(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    card_w: f32,
    card_h: f32,
    compact: bool,
    lang: Lang,
    journey: &Journey,
    local_ready: bool,
) -> Entity {
    let accent = seat_accent(seat);
    let rim = seat_rim(seat, accent);
    let tight = card_h < 380.0;
    let pad_x = if tight { 14.0 } else { 18.0 };
    let pad_y = if tight { 11.0 } else { 14.0 };
    let section_gap = if tight { 8.0 } else { 11.0 };

    let card = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::CardFrame,
            },
            Node {
                width: Val::Px(card_w),
                height: Val::Px(card_h),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(if seat.own { SURFACE_OWN } else { SURFACE_OTHER }),
            BorderColor::all(rim),
            crate::hud::soft_shadow(),
            Pickable::IGNORE,
        ))
        .id();

    // Top 3px league-tinted metallic accent bar.
    let top_bar = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::TopBar,
            },
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(3.0),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(accent.with_alpha(if seat.own { 0.88 } else { 0.58 })),
            Pickable::IGNORE,
        ))
        .id();

    let body = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(Val::Px(pad_x), Val::Px(pad_y)),
                row_gap: Val::Px(section_gap),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // 1. Player Header Row (Portrait + Name/Badges + League Emblem)
    let header = spawn_player_header(
        commands,
        fonts,
        seat_idx,
        seat,
        accent,
        if tight { 52.0 } else { 60.0 },
        if tight { 46.0 } else { 54.0 },
        tight,
        lang,
        journey,
        local_ready,
    );

    // 2. Ranked Standing & W/L Statistics Inset Box (fixed reserved height)
    let stats_box = spawn_standing_box(commands, fonts, seat_idx, seat, accent, tight, lang);

    // 3. Player Auszeichnungen Band (fixed reserved height, up to 3 chips)
    let awards_band = spawn_player_awards_band(commands, fonts, seat_idx, seat, tight, lang);

    // 4. Deck & Deck-Auszeichnungen Footer Section
    let deck_panel = spawn_deck_panel(
        commands,
        fonts,
        seat_idx,
        seat,
        accent,
        rim,
        if tight { 34.0 } else { 40.0 },
        tight || compact,
    );

    commands
        .entity(body)
        .add_children(&[header, stats_box, awards_band, deck_panel]);
    commands.entity(card).add_children(&[top_bar, body]);
    card
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn spawn_player_header(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    accent: Color,
    portrait_sz: f32,
    emblem_sz: f32,
    tight: bool,
    lang: Lang,
    journey: &Journey,
    local_ready: bool,
) -> Entity {
    let disc = spawn_portrait(commands, fonts, seat_idx, seat, portrait_sz);
    let emblem = spawn_fixed_medallion(
        commands,
        fonts,
        seat_idx,
        SlotField::PlayerBadgeHolder,
        SlotField::PlayerBadgeArt,
        SlotField::PlayerBadgeFallback,
        #[cfg(not(target_arch = "wasm32"))]
        seat.player_badge,
        glyph::SHIELD,
        accent,
        emblem_sz,
    );
    let id_tint = identity_tint(seat);
    let id_icon = seat
        .ai
        .map_or(glyph::PERSON, crate::aibadge::glyph)
        .to_string();
    let (r_icon, r_word, r_tint) = ready_state(seat.own, seat.local_ai, journey, local_ready, lang);

    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let middle = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(if tight { 4.0 } else { 6.0 }),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|col| {
            col.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::Name,
                },
                Text::new(display_handle(seat)),
                tf_bold(fonts, if tight { 17.5 } else { 20.0 }),
                TextColor(palette::INK),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
            // Identity (Human/AI) pill + Readiness pill side by side
            col.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|pills| {
                pills
                    .spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::IdentityPill,
                        },
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                            column_gap: Val::Px(4.0),
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(999.0)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(id_tint.with_alpha(0.13)),
                        BorderColor::all(id_tint.with_alpha(0.45)),
                        Pickable::IGNORE,
                    ))
                    .with_children(|chip| {
                        chip.spawn((
                            SeatSlot {
                                seat: seat_idx,
                                field: SlotField::IdentityIcon,
                            },
                            Text::new(id_icon),
                            icon_tf(fonts, 10.5),
                            TextColor(id_tint),
                            Pickable::IGNORE,
                        ));
                        chip.spawn((
                            SeatSlot {
                                seat: seat_idx,
                                field: SlotField::IdentityText,
                            },
                            Text::new(seat.identity_badge.clone()),
                            tf_bold(fonts, 11.0),
                            TextColor(id_tint),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ));
                    });

                pills
                    .spawn((
                        Readiness {
                            own: seat.own,
                            local_ai: seat.local_ai,
                        },
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                            column_gap: Val::Px(4.0),
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(999.0)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(r_tint.with_alpha(0.11)),
                        BorderColor::all(r_tint.with_alpha(0.45)),
                        Pickable::IGNORE,
                    ))
                    .with_children(|chip| {
                        chip.spawn((
                            ReadinessIcon {
                                own: seat.own,
                                local_ai: seat.local_ai,
                            },
                            Text::new(r_icon.to_string()),
                            icon_tf(fonts, 10.0),
                            TextColor(r_tint),
                            Pickable::IGNORE,
                        ));
                        chip.spawn((
                            ReadinessText {
                                own: seat.own,
                                local_ai: seat.local_ai,
                            },
                            Text::new(r_word),
                            tf(fonts, 11.0),
                            TextColor(r_tint),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ));
                    });
            });
        })
        .id();

    commands.entity(row).add_children(&[disc, middle, emblem]);
    row
}

fn spawn_standing_box(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    accent: Color,
    tight: bool,
    lang: Lang,
) -> Entity {
    let rank_val = if seat.player_rank.is_empty() {
        if seat.format_label.is_empty() {
            Phrase::ArrivalWaiting.text(lang)
        } else {
            seat.format_label.as_str()
        }
    } else {
        seat.player_rank.as_str()
    };
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(if tight { 64.0 } else { 74.0 }),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(if tight { 3.0 } else { 5.0 }),
                padding: UiRect::axes(Val::Px(11.0), Val::Px(if tight { 7.0 } else { 9.0 })),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(9.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(INSET_BG),
            BorderColor::all(accent.with_alpha(0.24)),
            Pickable::IGNORE,
        ))
        .with_children(|box_node| {
            // Top row: League/Rank left, Elo pill right
            box_node
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(8.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|top| {
                    top.spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::PlayerRank,
                        },
                        Text::new(rank_val),
                        tf_bold(fonts, if tight { 13.5 } else { 15.0 }),
                        TextColor(accent),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ));
                    top.spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::PlayerElo,
                        },
                        Text::new(seat.player_elo.clone()),
                        tf_bold(fonts, if tight { 13.0 } else { 14.5 }),
                        TextColor(seat_gem(seat)),
                        TextLayout::no_wrap(),
                        if seat.player_elo.is_empty() {
                            Visibility::Hidden
                        } else {
                            Visibility::Inherited
                        },
                        Pickable::IGNORE,
                    ));
                });
            // Season W/L & Win Rate line
            box_node.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::SeasonRecord,
                },
                Text::new(seat.season_record.clone()),
                tf(fonts, if tight { 11.5 } else { 12.5 }),
                TextColor(palette::INK.with_alpha(0.86)),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
            // Career W/L & Win Rate line
            box_node.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::CareerRecord,
                },
                Text::new(seat.career_record.clone()),
                tf(fonts, if tight { 10.5 } else { 11.5 }),
                TextColor(palette::MUTED),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
        })
        .id()
}

#[allow(clippy::too_many_lines)]
fn spawn_player_award_chips(
    strip: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    max_chips: u8,
    compact: bool,
    lang: Lang,
) {
    strip.spawn((
        SeatSlot {
            seat: seat_idx,
            field: SlotField::AwardsEmpty,
        },
        Node {
            display: if seat.player_awards.is_empty() {
                Display::Flex
            } else {
                Display::None
            },
            ..default()
        },
        Text::new(Phrase::ProfileNoAwards.text(lang)),
        tf(fonts, if compact { 10.0 } else { 11.0 }),
        TextColor(palette::MUTED.with_alpha(0.72)),
        TextLayout::no_wrap(),
        if seat.player_awards.is_empty() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        Pickable::IGNORE,
    ));

    let badge_px = if compact { 14.0 } else { 17.0 };
    let font_px = if compact { 10.0 } else { 11.0 };
    let pad_x = if compact { 6.0 } else { 7.0 };
    let pad_y = if compact { 2.0 } else { 3.0 };

    for idx in 0u8..max_chips {
        let honour = seat.player_awards.get(usize::from(idx));
        let gold = honour.is_some_and(|h| h.gold);
        #[cfg(not(target_arch = "wasm32"))]
        let art = honour.and_then(|h| h.badge);
        strip
            .spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::PlayerAwardChip(idx),
                },
                Node {
                    display: if honour.is_some() {
                        Display::Flex
                    } else {
                        Display::None
                    },
                    padding: UiRect::axes(Val::Px(pad_x), Val::Px(pad_y)),
                    column_gap: Val::Px(if compact { 4.0 } else { 5.0 }),
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    max_width: Val::Percent(100.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(if gold { CHIP_GOLD_BG } else { CHIP_BG }),
                BorderColor::all(if gold {
                    GOLD_ACCENT.with_alpha(0.50)
                } else {
                    Color::srgba(0.55, 0.58, 0.72, 0.36)
                }),
                Pickable::IGNORE,
            ))
            .with_children(|chip| {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let mut badge_ent = chip.spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::PlayerAwardBadge(idx),
                        },
                        Node {
                            display: if art.is_some() {
                                Display::Flex
                            } else {
                                Display::None
                            },
                            width: Val::Px(badge_px),
                            height: Val::Px(badge_px),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        if art.is_some() {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        },
                        Pickable::IGNORE,
                    ));
                    if let Some(art) = art {
                        badge_ent.insert(art);
                    }
                }
                let show_trophy_icon = {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        art.is_none()
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        true
                    }
                };
                chip.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerAwardIcon(idx),
                    },
                    Node {
                        display: if show_trophy_icon {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new(glyph::TROPHY.to_string()),
                    icon_tf(fonts, if compact { 9.5 } else { 10.5 }),
                    TextColor(GOLD_ACCENT),
                    Pickable::IGNORE,
                ));
                chip.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerAwardText(idx),
                    },
                    Text::new(honour.map_or("", |h| h.label.as_str())),
                    tf(fonts, font_px),
                    TextColor(palette::INK.with_alpha(0.92)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
    }
}

fn spawn_player_awards_band(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    tight: bool,
    lang: Lang,
) -> Entity {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(if tight { 48.0 } else { 56.0 }),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(if tight { 4.0 } else { 6.0 }),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|band| {
            // Section caption
            band.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(5.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|head| {
                head.spawn((
                    Text::new(glyph::TROPHY.to_string()),
                    icon_tf(fonts, 10.5),
                    TextColor(GOLD_ACCENT.with_alpha(0.78)),
                    Pickable::IGNORE,
                ));
                head.spawn((
                    Text::new(Phrase::ProfileRankedAwards.text(lang).to_uppercase()),
                    tf_bold(fonts, 10.0),
                    TextColor(palette::MUTED),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });

            // Horizontal awards strip with 3 pre-spawned fixed slots + empty fallback
            band.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(4.0),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|strip| {
                spawn_player_award_chips(strip, fonts, seat_idx, seat, 3, false, lang);
            });
        })
        .id()
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn spawn_deck_panel(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    accent: Color,
    rim: Color,
    emblem_sz: f32,
    tight: bool,
) -> Entity {
    let deck_emblem = spawn_fixed_medallion(
        commands,
        fonts,
        seat_idx,
        SlotField::DeckBadgeHolder,
        SlotField::DeckBadgeArt,
        SlotField::DeckFallbackIcon,
        #[cfg(not(target_arch = "wasm32"))]
        seat.deck_badge,
        if seat.deck_private {
            glyph::LOCK
        } else {
            glyph::LIBRARY
        },
        rim,
        emblem_sz,
    );

    let panel = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: Val::Px(if tight { 5.0 } else { 7.0 }),
                border: UiRect::top(Val::Px(1.0)),
                padding: UiRect::top(Val::Px(if tight { 8.0 } else { 10.0 })),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(rim.with_alpha(0.32)),
            Pickable::IGNORE,
        ))
        .id();

    let top_row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let text_col = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|col| {
            col.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::DeckName,
                },
                Text::new(seat.deck_name.clone()),
                tf_bold(fonts, if tight { 13.0 } else { 14.5 }),
                TextColor(if seat.deck_private {
                    palette::MUTED
                } else {
                    palette::INK
                }),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
            col.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::DeckRank,
                },
                Text::new(seat.deck_rank.clone()),
                tf_bold(fonts, if tight { 11.5 } else { 12.5 }),
                TextColor(accent),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
            col.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::DeckRecord,
                },
                Text::new(seat.deck_record.clone()),
                tf(fonts, if tight { 10.5 } else { 11.5 }),
                TextColor(palette::MUTED),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
        })
        .id();

    commands
        .entity(top_row)
        .add_children(&[deck_emblem, text_col]);

    // Deck-Auszeichnungen strip (up to 2 fixed slots)
    let deck_awards = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(22.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|strip| {
            for idx in 0u8..2 {
                let honour = seat.deck_awards.get(usize::from(idx));
                #[cfg(not(target_arch = "wasm32"))]
                let art = honour.and_then(|h| h.badge);
                strip
                    .spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::DeckAwardChip(idx),
                        },
                        Node {
                            display: if honour.is_some() {
                                Display::Flex
                            } else {
                                Display::None
                            },
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                            column_gap: Val::Px(4.0),
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(CHIP_BG),
                        BorderColor::all(accent.with_alpha(0.38)),
                        Pickable::IGNORE,
                    ))
                    .with_children(|chip| {
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            let mut badge_ent = chip.spawn((
                                SeatSlot {
                                    seat: seat_idx,
                                    field: SlotField::DeckAwardBadge(idx),
                                },
                                Node {
                                    display: if art.is_some() {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    },
                                    width: Val::Px(15.0),
                                    height: Val::Px(15.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                if art.is_some() {
                                    Visibility::Inherited
                                } else {
                                    Visibility::Hidden
                                },
                                Pickable::IGNORE,
                            ));
                            if let Some(art) = art {
                                badge_ent.insert(art);
                            }
                        }
                        chip.spawn((
                            SeatSlot {
                                seat: seat_idx,
                                field: SlotField::DeckAwardText(idx),
                            },
                            Text::new(honour.map_or("", |h| h.label.as_str())),
                            tf(fonts, 10.5),
                            TextColor(palette::INK.with_alpha(0.88)),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ));
                    });
            }
        })
        .id();

    commands.entity(panel).add_children(&[top_row, deck_awards]);
    panel
}

/// Compact structured dossier card for 3..=8 player tables & narrow viewports.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn spawn_compact_card(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    card_w: f32,
    card_h: f32,
    compact: bool,
    lang: Lang,
    journey: &Journey,
    local_ready: bool,
) -> Entity {
    let accent = seat_accent(seat);
    let rim = seat_rim(seat, accent);
    let portrait_sz = if compact || card_h < 160.0 {
        38.0
    } else {
        46.0
    };
    let emblem_sz = if compact || card_h < 160.0 {
        30.0
    } else {
        36.0
    };
    let disc = spawn_portrait(commands, fonts, seat_idx, seat, portrait_sz);
    let emblem = spawn_fixed_medallion(
        commands,
        fonts,
        seat_idx,
        SlotField::PlayerBadgeHolder,
        SlotField::PlayerBadgeArt,
        SlotField::PlayerBadgeFallback,
        #[cfg(not(target_arch = "wasm32"))]
        seat.player_badge,
        glyph::SHIELD,
        accent,
        emblem_sz,
    );
    let id_tint = identity_tint(seat);
    let id_icon = seat
        .ai
        .map_or(glyph::PERSON, crate::aibadge::glyph)
        .to_string();
    let (r_icon, r_word, r_tint) = ready_state(seat.own, seat.local_ai, journey, local_ready, lang);

    let card = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::CardFrame,
            },
            Node {
                width: Val::Px(card_w),
                height: Val::Px(card_h),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.2)),
                border_radius: BorderRadius::all(Val::Px(11.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(if seat.own { SURFACE_OWN } else { SURFACE_OTHER }),
            BorderColor::all(rim),
            crate::hud::soft_shadow(),
            Pickable::IGNORE,
        ))
        .id();

    let header = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(9.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let info = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|col| {
            col.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::Name,
                },
                Text::new(display_handle(seat)),
                tf_bold(fonts, if compact { 13.5 } else { 15.5 }),
                TextColor(palette::INK),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
            col.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|sub| {
                sub.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                        column_gap: Val::Px(4.0),
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(id_tint.with_alpha(0.11)),
                    BorderColor::all(id_tint.with_alpha(0.38)),
                    Pickable::IGNORE,
                ))
                .with_children(|pill| {
                    pill.spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::IdentityIcon,
                        },
                        Text::new(id_icon),
                        icon_tf(fonts, 9.5),
                        TextColor(id_tint),
                        Pickable::IGNORE,
                    ));
                    pill.spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::IdentityText,
                        },
                        Text::new(seat.identity_badge.clone()),
                        tf(fonts, 10.5),
                        TextColor(id_tint),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ));
                });
                sub.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerRank,
                    },
                    Text::new(seat.player_rank.clone()),
                    tf_bold(fonts, 11.0),
                    TextColor(accent),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                sub.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerElo,
                    },
                    Text::new(seat.player_elo.clone()),
                    tf(fonts, 11.0),
                    TextColor(GOLD_ACCENT),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
            col.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::SeasonRecord,
                },
                Text::new(seat.season_record.clone()),
                tf(fonts, 10.5),
                TextColor(palette::MUTED),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
        })
        .id();
    commands.entity(header).add_children(&[disc, info, emblem]);

    let footer = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(8.0),
                border: UiRect::top(Val::Px(1.0)),
                padding: UiRect::top(Val::Px(6.0)),
                ..default()
            },
            BorderColor::all(rim.with_alpha(0.28)),
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    flex_grow: 1.0,
                    min_width: Val::Px(0.0),
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|dk| {
                dk.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckName,
                    },
                    Text::new(seat.deck_name.clone()),
                    tf_bold(fonts, 12.0),
                    TextColor(palette::INK),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                dk.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckRank,
                    },
                    Text::new(seat.deck_rank.clone()),
                    tf(fonts, 10.5),
                    TextColor(accent),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
            bar.spawn((
                Readiness {
                    own: seat.own,
                    local_ai: seat.local_ai,
                },
                Node {
                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                    column_gap: Val::Px(4.0),
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(999.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(r_tint.with_alpha(0.11)),
                BorderColor::all(r_tint.with_alpha(0.42)),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                pill.spawn((
                    ReadinessIcon {
                        own: seat.own,
                        local_ai: seat.local_ai,
                    },
                    Text::new(r_icon.to_string()),
                    icon_tf(fonts, 9.5),
                    TextColor(r_tint),
                    Pickable::IGNORE,
                ));
                pill.spawn((
                    ReadinessText {
                        own: seat.own,
                        local_ai: seat.local_ai,
                    },
                    Text::new(r_word),
                    tf(fonts, 10.5),
                    TextColor(r_tint),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
        })
        .id();

    // Compact middle awards strip (up to 2 chips) so 3..=8P cards also show
    // player Auszeichnungen with balanced vertical rhythm and zero empty void.
    let awards_row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::NoWrap,
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|strip| {
            spawn_player_award_chips(strip, fonts, seat_idx, seat, 2, true, lang);
        })
        .id();

    commands
        .entity(card)
        .add_children(&[header, awards_row, footer]);
    card
}

/// Fixed-geometry medallion slot that reserves exact pixel bounds whether its
/// `RankArt` texture is already resident, still decoding, or absent.
#[allow(clippy::too_many_arguments)]
fn spawn_fixed_medallion(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    holder_field: SlotField,
    art_field: SlotField,
    fallback_field: SlotField,
    #[cfg(not(target_arch = "wasm32"))] art: Option<RankArt>,
    fallback_glyph: char,
    accent: Color,
    size: f32,
) -> Entity {
    #[cfg(not(target_arch = "wasm32"))]
    let has_art = art.is_some();
    #[cfg(target_arch = "wasm32")]
    let has_art = false;

    let holder = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: holder_field,
            },
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(size * 0.5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.030, 0.052, 0.85)),
            BorderColor::all(accent.with_alpha(0.36)),
            Pickable::IGNORE,
        ))
        .id();

    let fallback = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: fallback_field,
            },
            Text::new(fallback_glyph.to_string()),
            icon_tf(fonts, size * 0.36),
            TextColor(accent.with_alpha(0.55)),
            if has_art {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            Pickable::IGNORE,
        ))
        .id();

    let mut art_node = commands.spawn((
        SeatSlot {
            seat: seat_idx,
            field: art_field,
        },
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(size - 4.0),
            height: Val::Px(size - 4.0),
            ..default()
        },
        if has_art {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        ZIndex(1),
        Pickable::IGNORE,
    ));
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(art) = art {
        art_node.insert(art);
    }
    let art_entity = art_node.id();

    commands
        .entity(holder)
        .add_children(&[fallback, art_entity]);
    holder
}

fn spawn_portrait(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    size: f32,
) -> Entity {
    let disc = if let Some(kind) = seat.ai {
        let tint = crate::aibadge::ink(kind);
        commands
            .spawn((
                Node {
                    width: Val::Px(size),
                    height: Val::Px(size),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(size * 0.5)),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.14)),
                BorderColor::all(tint.with_alpha(0.65)),
                Pickable::IGNORE,
            ))
            .with_children(|disc| {
                disc.spawn((
                    Text::new(crate::aibadge::glyph(kind).to_string()),
                    icon_tf(fonts, size * 0.40),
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
    {
        let mut frame_node = commands.spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::PortraitFrameArt,
            },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            if seat.player_frame.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            ZIndex(1),
            Pickable::IGNORE,
        ));
        if let Some(frame) = seat.player_frame {
            frame_node.insert(frame);
        }
        let frame_entity = frame_node.id();
        commands.entity(disc).add_child(frame_entity);
        if let Some(frame) = seat.player_frame {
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
    }
    #[cfg(target_arch = "wasm32")]
    let _ = seat_idx;
    disc
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn versus_layout_clears_astrolabe_header_and_footer_across_desktop_resolutions() {
        for (w, h) in [(1280.0_f32, 720.0_f32), (1440.0, 900.0), (1920.0, 1080.0)] {
            let m = compute_metrics(Vec2::new(w, h), 2);
            assert!(m.versus, "{w}x{h} should use flanking 1v1 versus layout");
            let center_gap = m.stage_w - m.card_w * 2.0;
            let astrolabe_diameter = h * 0.428;
            assert!(
                center_gap > astrolabe_diameter,
                "{w}x{h}: center gap {center_gap} must clear astrolabe {astrolabe_diameter}"
            );
            assert!(
                m.top_px + m.card_h + m.bottom_px <= h,
                "{w}x{h}: vertical band overflows ({} + {} + {} > {h})",
                m.top_px,
                m.card_h,
                m.bottom_px
            );
            assert!(
                m.card_w >= 370.0 && m.card_h >= 330.0,
                "{w}x{h}: cramped card"
            );
            let milestone_dots_y = h * 0.675;
            let vs_top_screen = m.top_px + m.vs_top_px;
            let vs_bottom_screen = vs_top_screen + 28.0;
            assert!(
                vs_top_screen >= milestone_dots_y + 14.0,
                "{w}x{h}: VS pill top ({vs_top_screen}) collides with loading.wesl dots ({milestone_dots_y})"
            );
            assert!(
                vs_bottom_screen <= h - m.bottom_px + 4.0,
                "{w}x{h}: VS pill bottom ({vs_bottom_screen}) encroaches footer band ({})",
                h - m.bottom_px
            );
        }
    }

    #[test]
    fn multiplayer_grid_fits_four_and_eight_players_cleanly_at_720p_and_1080p() {
        for seats in [4usize, 8usize] {
            for (w, h) in [(1280.0_f32, 720.0_f32), (1440.0, 900.0), (1920.0, 1080.0)] {
                let m = compute_metrics(Vec2::new(w, h), seats);
                assert!(!m.versus);
                let rows_needed = seats.div_ceil(m.columns);
                let total_h = m.card_h * rows_needed as f32 + 12.0 * (rows_needed - 1) as f32;
                assert!(
                    m.top_px + total_h + m.bottom_px <= h + 1.0,
                    "{seats}P @ {w}x{h}: grid overflows vertically ({} + {total_h} + {} > {h})",
                    m.top_px,
                    m.bottom_px
                );
            }
        }
    }

    #[test]
    fn enriching_seat_stats_and_awards_updates_in_place_without_rebuilding_cards() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(UiFonts::default())
            .insert_resource(Journey {
                destination: Destination::Table,
                ..default()
            });
        let fonts = app.world().resource::<UiFonts>().clone();
        let journey = Journey {
            destination: Destination::Table,
            ..default()
        };
        let root = app.world_mut().spawn((Lineup, Node::default())).id();
        let mut initial = vec![
            seat("Viktor#4201", true, false, None, None, Lang::De),
            seat("Klara#8819", false, false, None, None, Lang::De),
        ];
        let m = compute_metrics(Vec2::new(1440.0, 900.0), 2);
        let mut commands = app.world_mut().commands();
        draw_layout(
            &mut commands,
            root,
            &fonts,
            &initial,
            m,
            Lang::De,
            &journey,
            false,
        );
        app.world_mut().flush();

        let original_cards: Vec<Entity> = app
            .world_mut()
            .query::<(Entity, &SeatSlot)>()
            .iter(app.world())
            .filter(|(_, s)| s.field == SlotField::CardFrame)
            .map(|(e, _)| e)
            .collect();
        assert_eq!(original_cards.len(), 2);

        // Now simulate async stats, Elo, awards, and deck arrival updating in place:
        initial[0].player_rank = "Diamant II".into();
        initial[0].player_elo = "1942 Elo".into();
        initial[0].season_record = "Saison · 31 S · 16 N · 66%".into();
        initial[0].deck_name = "Azorius Tempo".into();
        initial[0].player_awards.push(Honour {
            label: "Meister · Saisonabschluss".into(),
            #[cfg(not(target_arch = "wasm32"))]
            badge: None,
            gold: true,
        });

        let mut system_state = bevy::ecs::system::SystemState::<(
            Commands,
            Query<SlotRow<'_>, SlotFilter>,
        )>::new(app.world_mut());
        {
            let (mut cmds, mut q) = system_state.get_mut(app.world_mut()).expect("slot query");
            apply_slot_updates(&mut cmds, &mut q, &initial, Lang::De);
        }
        system_state.apply(app.world_mut());

        let after_cards: Vec<Entity> = app
            .world_mut()
            .query::<(Entity, &SeatSlot)>()
            .iter(app.world())
            .filter(|(_, s)| s.field == SlotField::CardFrame)
            .map(|(e, _)| e)
            .collect();
        assert_eq!(
            original_cards, after_cards,
            "data enrichment must never rebuild card entities"
        );
        let elo_text: String = app
            .world_mut()
            .query::<(&SeatSlot, &Text)>()
            .iter(app.world())
            .find(|(s, _)| s.seat == 0 && s.field == SlotField::PlayerElo)
            .map(|(_, t)| t.0.clone())
            .unwrap();
        assert_eq!(elo_text, "1942 Elo");
    }
}
