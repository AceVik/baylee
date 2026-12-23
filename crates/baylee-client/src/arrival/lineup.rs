//! The people and decks the viewer is already entitled to see at this table.
//!
//! Built once per structural [`LayoutKey`] (seat count, layout mode, viewport
//! dimensions, language, teams) and updated strictly **in place** when async
//! data (handles, profiles, deck ratings, artwork) arrives — never calling
//! `despawn_children()` on data enrichment — with exact 3-row height alignment
//! across left Avatar, center text stack, and right borderless Shadow-Glow Rank
//! Emblem, plus a suspended ornate Hanging Deck Sub-Plate underneath.

use std::collections::HashMap;

use super::{Destination, Journey, OUTER_FRAME_INSET_RATIO, cover_padding};
#[cfg(not(target_arch = "wasm32"))]
use crate::rank_art::{GLOW_PAD_RATIO, RankArt, RankGlow};
use crate::{
    Duel,
    hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold},
    shellkit::avatar,
};
use baylee_client_core::{
    i18n::{Lang, Phrase},
    lobby::{GameSummary, SeatKind},
};
use baylee_client_kit::elide::ElideText;
use bevy::{prelude::*, ui::UiTransform, window::PrimaryWindow};

#[cfg(not(target_arch = "wasm32"))]
mod ranked;

const GOLD_ACCENT: Color = Color::srgb(0.90, 0.74, 0.45);
const SURFACE_OWN: Color = Color::srgba(0.088, 0.080, 0.132, 0.93);
const SURFACE_OTHER: Color = Color::srgba(0.052, 0.058, 0.098, 0.91);
const DECK_SURFACE_OWN: Color = Color::srgba(0.054, 0.050, 0.092, 0.94);
const DECK_SURFACE_OTHER: Color = Color::srgba(0.034, 0.039, 0.070, 0.92);
const CARD_BACK_BG: Color = Color::srgba(0.048, 0.060, 0.112, 0.98);
const WIN_INK: Color = Color::srgb(0.49, 0.85, 0.65);
const LOSS_INK: Color = Color::srgb(0.88, 0.49, 0.52);
const DRAW_INK: Color = Color::srgb(0.76, 0.78, 0.88);
const RATE_INK: Color = Color::srgb(0.93, 0.78, 0.46);

#[derive(Component)]
pub(super) struct Lineup;

/// This disc wears the frame of the format being played.
#[derive(Component)]
#[cfg_attr(test, derive(Default))]
pub(crate) struct Portrait {
    seat: usize,
    size: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(super) struct SeasonStats {
    pub(super) games: u32,
    pub(super) wins: u32,
    pub(super) losses: u32,
    pub(super) draws: u32,
}

impl SeasonStats {
    pub(super) fn win_rate_pct(self) -> u64 {
        if self.games == 0 {
            return 0;
        }
        (100 * u64::from(self.wins) + u64::from(self.games) / 2) / u64::from(self.games)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotField {
    CardFrame,
    TopBar,
    IdentityIcon,
    Name,
    PlayerRank,
    PlayerEloSep,
    PlayerElo,
    SeasonStatsRow,
    SeasonWins,
    SeasonLosses,
    SeasonDraws,
    SeasonRate,
    SeasonEmpty,
    PlayerBadgeGlow,
    PlayerBadgeArt,
    PlayerBadgeFallback,
    #[cfg(not(target_arch = "wasm32"))]
    PortraitFrameArt,
    SeparatorRule,
    SeparatorGem,
    DeckSubPlate,
    DeckArtFrame,
    DeckArtImage,
    DeckName,
    DeckFormat,
    DeckRank,
    DeckEloSep,
    DeckElo,
    DeckStatsRow,
    DeckWins,
    DeckLosses,
    DeckDraws,
    DeckRate,
    DeckSubtitle,
    DeckBadgeGlow,
    DeckBadgeArt,
    DeckBadgeFallback,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct SeatSlot {
    seat: usize,
    field: SlotField,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Seat {
    pub(super) handle: String,
    pub(super) own: bool,
    pub(super) ai: Option<baylee_client_core::aiplayers::AiKind>,
    pub(super) team: Option<u8>,
    team_name: Option<String>,
    pub(super) is_ranked: bool,
    pub(super) format_label: String,
    pub(super) player_rank: String,
    pub(super) player_elo: String,
    pub(super) season_stats: Option<SeasonStats>,
    pub(super) deck_name: String,
    pub(super) deck_art_path: Option<String>,
    pub(super) deck_rank: String,
    pub(super) deck_elo: String,
    pub(super) deck_stats: Option<SeasonStats>,
    pub(super) deck_subtitle: String,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) player_badge: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) player_frame: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) deck_badge: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) deck_frame: Option<RankArt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LayoutMode {
    Versus,
    TwoTeams,
    OrbitalFfa,
    MixedTeams,
}

/// Structural layout signature: only when this changes do card skeletons get
/// rebuilt. All async seat/rank/stats/deck/artwork enrichment updates slots
/// strictly in place.
#[derive(Clone, PartialEq, Eq)]
struct LayoutKey {
    count: usize,
    lang: Lang,
    canvas_w: u16,
    canvas_h: u16,
    inset: u16,
    teams: Vec<(Option<u8>, Option<String>)>,
    viewer: Option<usize>,
}

#[derive(Default)]
pub(super) struct Painted {
    local_room: Option<GameSummary>,
    layout: Option<LayoutKey>,
    seats: Vec<Seat>,
    deck_art: HashMap<String, Handle<Image>>,
    rank_art: Vec<Handle<Image>>,
    staging: Staging,
}

/// Build and lay out the provisional lobby roster out of sight. Allow bounded
/// time for optional enrichments only after the actual seats are known.
#[derive(Default)]
struct Staging {
    authoritative: Option<f64>,
    settled: bool,
}

impl Staging {
    fn ready(&mut self, now: f64, known: bool, changed: bool, pending: bool) -> bool {
        if !known {
            *self = Self::default();
            return false;
        }
        let start = *self.authoritative.get_or_insert(now);
        // A missing public profile or unavailable thumbnail cannot block play.
        if now - start >= 1.0 {
            return true;
        }
        let stable = !changed && !pending;
        let previous = std::mem::replace(&mut self.settled, stable);
        previous && stable
    }
}

pub(super) fn mount(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Lineup,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

fn lineup_fonts_ready(fonts: &UiFonts, assets: &AssetServer) -> bool {
    assets.is_loaded_with_dependencies(fonts.text.id())
        && assets.is_loaded_with_dependencies(fonts.bold.id())
        && assets.is_loaded_with_dependencies(fonts.italic.id())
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
    Option<&'w RankGlow>,
    Option<&'w mut ImageNode>,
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
    Option<&'w mut ImageNode>,
);

pub(super) type SlotFilter = Without<Lineup>;

#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)]
pub(super) fn sync(
    mut commands: Commands,
    mut journey: ResMut<Journey>,
    duel: Res<Duel>,
    time: Res<Time<Real>>,
    (lobby, settings, fonts, assets, images, scale, edges): (
        Option<Res<crate::lobby::LobbyState>>,
        Option<Res<crate::settings::ClientSettings>>,
        Option<Res<UiFonts>>,
        Option<Res<AssetServer>>,
        Option<Res<Assets<Image>>>,
        Option<Res<UiScale>>,
        Option<Res<crate::hud::scale::SafeEdges>>,
    ),
    windows: Query<&Window, With<PrimaryWindow>>,
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))] dev_preview: Option<
        Res<super::DevPreview>,
    >,
    mut roots: Query<(Entity, &mut Visibility), With<Lineup>>,
    mut slot_nodes: Query<SlotRow<'_>, SlotFilter>,
    portraits: Query<(Entity, &Portrait, &ChildOf, Option<&avatar::Avatar>)>,
    mut painted: Local<Painted>,
    teams: Option<Res<crate::hud::hint::seat::TableTeams>>,
    #[cfg(not(target_arch = "wasm32"))]
    (socket, book, mut deck, rating, room_decks): ranked::Sources,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    pictures: Option<Res<crate::portraits::PictureWork>>,
) {
    let Ok((root, mut visible)) = roots.single_mut() else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let progress = journey.progress(now);
    if journey.destination != Destination::Table || progress >= motion::EXIT {
        visible.set_if_neq(Visibility::Hidden);
        if journey.destination != Destination::Table
            && (painted.layout.is_some() || painted.local_room.is_some())
        {
            commands.entity(root).despawn_children();
            *painted = Painted::default();
        }
        return;
    }
    if progress > 0. && painted.layout.is_some() {
        return;
    }
    if journey.since.is_none() {
        journey.since = Some(now);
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
    let inset = windows
        .single()
        .ok()
        .zip(edges.as_deref())
        .map_or(0., |(w, e)| {
            e.margin(w, scale.as_deref().map_or(1., |s| s.0)).x
        });

    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    let preview_seats = dev_preview.as_deref().and_then(|p| {
        let mut seats = ranked::dev_preview_seats(p.mode?, lang);
        for (index, seat) in seats.iter_mut().enumerate() {
            if let Some(name) = p.names.get(index) {
                seat.handle.clone_from(name);
                seat.ai = None;
            }
            if let Some(team) = seat.team {
                seat.team_name = p
                    .teams
                    .get(usize::from(team.saturating_sub(1)))
                    .filter(|name| !name.is_empty())
                    .cloned();
            }
        }
        Some(seats)
    });

    #[cfg(not(all(feature = "dev-control", not(target_arch = "wasm32"))))]
    let preview_seats: Option<Vec<Seat>> = None;

    let previewing = preview_seats.is_some();
    let mut known = previewing || duel.statics.is_some();
    #[cfg(not(target_arch = "wasm32"))]
    let mut details_pending = false;
    #[cfg(target_arch = "wasm32")]
    let details_pending = false;
    let mut seats = if let Some(preview) = preview_seats {
        preview
    } else {
        let statics = duel.display_statics();
        let handover = lobby.as_ref().and_then(|lobby| lobby.lobby.table());
        if handover.is_some_and(|hand| hand.local)
            && painted.local_room.is_none()
            && let Some(offline) = lobby.as_ref().and_then(|state| state.offline.as_ref())
        {
            painted.local_room = offline.playing_summary(lang);
        }
        let local = painted
            .local_room
            .as_ref()
            .filter(|room| handover.is_some_and(|hand| hand.local && hand.game_id == room.id));
        known |= local.is_some();
        let room = local.or_else(|| {
            lobby.as_ref().and_then(|lobby| {
                let id = handover
                    .map(|hand| hand.game_id.as_str())
                    .or_else(|| statics.map(|statics| statics.game_id.as_str()))?;
                lobby.lobby.games().iter().find(|room| room.id == id)
            })
        });

        #[cfg(not(target_arch = "wasm32"))]
        let enrich = {
            let socket = socket.as_deref().filter(|socket| {
                statics
                    .map(|game| &game.game_id)
                    .or_else(|| handover.map(|hand| &hand.game_id))
                    .is_none_or(|id| {
                        uuid::Uuid::parse_str(id).is_ok_and(|id| id.into_bytes() == socket.game_id)
                    })
            });
            deck.poll(socket, lobby.as_deref(), time.elapsed_secs_f64());
            ranked::Details {
                socket,
                book: book.as_deref(),
                deck: deck.value(),
                deck_pending: deck.pending(),
                room_rating: rating.as_deref().zip(room.map(|game| game.id.as_str())),
                lobby: lobby.as_deref(),
            }
        };

        let mut seats = collect_seats(
            &duel,
            statics,
            handover,
            room,
            lobby.as_deref(),
            lang,
            #[cfg(not(target_arch = "wasm32"))]
            &enrich,
        );
        #[cfg(not(target_arch = "wasm32"))]
        if duel.replay.is_none() {
            // Ranked is a fixed pair. Both identities must come from this
            // match before the placeholder pass below can fill empty names.
            known |= room.is_none() && statics.is_none() && ranked::confirmed_pair(&seats);
            details_pending = enrich.pending(&seats);
        }
        if let Some(game) = room {
            let game_id = projected_game_id(game, handover);
            #[cfg(not(target_arch = "wasm32"))]
            if duel.replay.is_none()
                && enrich.socket.is_none()
                && room_decks
                    .as_deref()
                    .is_none_or(|decks| !decks.matches(game_id, game))
            {
                commands.insert_resource(crate::lobby::ranked_profile::RoomDecks::from_room(
                    game_id, game,
                ));
            }
            if duel.replay.is_none()
                && teams.as_deref().is_none_or(|current| {
                    current.game_id != game_id || current.names.as_ref() != game.team_name_book()
                })
            {
                commands.insert_resource(crate::hud::hint::seat::TableTeams {
                    game_id: game_id.to_owned(),
                    names: game.team_name_book().cloned(),
                    colours: [1, 2, 3, 4, 5, 6, 7, 8].map(crate::lobby::team_tint),
                });
            }
            for seat in &mut seats {
                seat.team_name = seat
                    .team
                    .and_then(|id| game.team_name(id))
                    .map(str::to_owned);
            }
        }
        seats
    };
    for (index, seat) in seats.iter_mut().take(8).enumerate() {
        if matches!(display_handle(seat).trim(), "" | "…") {
            seat.handle = if seat.own {
                Phrase::You.text(lang).into()
            } else {
                format!("P{}", index + 1)
            };
        }
    }
    seats.sort_by_key(|seat| !seat.own);
    seats.truncate(8);

    if seats.is_empty() {
        visible.set_if_neq(Visibility::Hidden);
        // A valid game always supplies a roster. Still allow a spectator
        // projection with no public seats to show the instrument alone.
        if known {
            journey.lineup_since.get_or_insert(now);
        }
        return;
    }

    let changed = painted.seats != seats;
    if changed && let Some(assets) = assets.as_deref() {
        #[cfg(not(target_arch = "wasm32"))]
        {
            painted.rank_art = ranked::warm_seat_art(&seats, assets);
        }
        painted
            .deck_art
            .retain(|path, _| seats.iter().any(|s| s.deck_art_path.as_ref() == Some(path)));
        for seat in &seats {
            if let Some(path) = seat.deck_art_path.as_deref()
                && !painted.deck_art.contains_key(path)
            {
                painted
                    .deck_art
                    .insert(path.to_owned(), assets.load(path.to_owned()));
            }
        }
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let key = LayoutKey {
        count: seats.len(),
        lang,
        canvas_w: canvas.x.round() as u16,
        canvas_h: canvas.y.round() as u16,
        inset: inset.round() as u16,
        teams: seats
            .iter()
            .map(|s| (s.team, s.team_name.clone()))
            .collect(),
        viewer: seats.iter().position(|s| s.own),
    };

    let relayout = painted.layout.as_ref() != Some(&key);
    if relayout {
        commands.entity(root).despawn_children();
        let plan = compute_layout(canvas, &seats, inset);
        draw_layout(
            &mut commands,
            root,
            &fonts,
            &seats,
            &plan,
            &painted.deck_art,
            images.as_deref(),
            lang,
        );
        painted.layout = Some(key);
        painted.seats = seats;
    } else if changed {
        apply_slot_updates(
            &mut commands,
            &mut slot_nodes,
            &painted.seats,
            &seats,
            &painted.deck_art,
            images.as_deref(),
            lang,
        );
        portrait::refresh(&mut commands, &fonts, &portraits, &painted.seats, &seats);
        painted.seats = seats;
    } else if images.is_some() && !painted.deck_art.is_empty() {
        // Lightweight deck artwork readiness check: reveals decoded artwork in
        // place without rebuilding any nodes or mutating resting components.
        sync_ready_deck_art(
            &mut commands,
            &mut slot_nodes,
            &painted.seats,
            &painted.deck_art,
            images.as_deref(),
        );
    }

    if journey.lineup_since.is_none() {
        let pending = details_pending
            || assets.as_deref().is_some_and(|server| {
                painted
                    .rank_art
                    .iter()
                    .chain(painted.deck_art.values())
                    .any(|art| {
                        matches!(server.load_state(art.id()), bevy::asset::LoadState::Loading)
                    })
            });
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        let pending = pending
            || (duel.replay.is_none()
                && pictures.is_some_and(|pictures| {
                    painted
                        .seats
                        .iter()
                        .any(|s| s.ai.is_none() && pictures.lineup_pending(&s.handle))
                }));
        if !painted
            .staging
            .ready(now, known, changed || relayout, pending)
        {
            visible.set_if_neq(Visibility::Hidden);
            return;
        }
        journey.lineup_since = Some(now + motion::INTRO);
    }
    visible.set_if_neq(Visibility::Inherited);
}

// Both embedded and worker hosts call LocalGame::with_detection, which
// describes GameStatic as "local". Its lobby handover uses "offline".
// The cover can paint before statics arrive, so bind the hover resource
// to the actual projection at handover time. Never alias a network room.
fn projected_game_id<'a>(
    room: &'a GameSummary,
    handover: Option<&baylee_client_core::lobby::SeatHandover>,
) -> &'a str {
    if handover.is_some_and(|hand| hand.local && hand.game_id == room.id) {
        "local"
    } else {
        &room.id
    }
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
    let fallback_deck = lobby.and_then(|l| l.lobby.played_deck()).map(|d| {
        (
            d.name.as_str(),
            d.format.as_str(),
            format_display(&d.format),
            d.art().map(|a| a.url),
        )
    });

    if let Some(statics) = statics {
        statics
            .seats
            .iter()
            .map(|identity| {
                let id = u32::from(identity.player.get());
                let own =
                    !duel.watching && duel.replay.is_none() && statics.your_seat == identity.player;
                let listed = room.and_then(|room| listed_seat(room, id));
                let mut s = seat(
                    &identity.display_name,
                    own,
                    identity.is_ai,
                    identity.team,
                    listed,
                    lang,
                );
                if let Some((name, format, ref fmt, ref art_url)) = fallback_deck {
                    if own
                        && listed.is_none_or(|chair| {
                            chair.deck == name
                                && (chair.format.is_empty() || chair.format == format)
                        })
                    {
                        if s.deck_name == Phrase::ArrivalDeckUndisclosed.text(lang)
                            && !name.is_empty()
                        {
                            name.clone_into(&mut s.deck_name);
                        }
                        if s.deck_art_path.is_none() {
                            s.deck_art_path.clone_from(art_url);
                        }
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
                if duel.replay.is_none() && !identity.guest {
                    enrich.seat(
                        identity.player.get(),
                        &mut s,
                        listed,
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
                let s = seat(
                    chair
                        .player
                        .as_deref()
                        .or(chair.ai.as_deref())
                        .unwrap_or(""),
                    !duel.watching
                        && duel.replay.is_none()
                        && handover.is_some_and(|hand| hand.seat == chair.seat),
                    chair.kind == SeatKind::Ai,
                    chair.team,
                    Some(chair),
                    lang,
                );
                #[cfg(not(target_arch = "wasm32"))]
                let s = {
                    let mut s = s;
                    if duel.replay.is_none()
                        && !chair.guest
                        && let Ok(index) = u8::try_from(chair.seat)
                    {
                        enrich.seat(index, &mut s, Some(chair), None, lang);
                    }
                    s
                };
                s
            })
            .collect()
    } else {
        #[cfg(not(target_arch = "wasm32"))]
        return enrich.waiting_seats(lang);
        #[cfg(target_arch = "wasm32")]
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
    let format_label = chair
        .filter(|c| !c.format.is_empty())
        .map_or_default(|c| format_display(&c.format));
    Seat {
        handle: if handle.is_empty() {
            "…".into()
        } else {
            handle.into()
        },
        own,
        ai: if ai {
            Some(baylee_client_core::aiplayers::AiKind::House)
        } else if chair.is_some_and(|s| {
            s.delegated_by.is_some()
                || s.hosted
                    .as_ref()
                    .is_some_and(baylee_client_core::lobby::hosted::HostedChair::standing)
        }) || glyph::model_seat(handle)
        {
            Some(baylee_client_core::aiplayers::AiKind::Model)
        } else {
            None
        },
        team,
        team_name: None,
        is_ranked: false,
        format_label: format_label.clone(),
        player_rank: String::new(),
        player_elo: String::new(),
        season_stats: None,
        deck_name: chair.filter(|chair| !chair.deck.is_empty()).map_or_else(
            || Phrase::ArrivalDeckUndisclosed.text(lang).into(),
            |chair| chair.deck.clone(),
        ),
        deck_art_path: None,
        deck_rank: format_label,
        deck_elo: String::new(),
        deck_stats: None,
        deck_subtitle: String::new(),
        #[cfg(not(target_arch = "wasm32"))]
        player_badge: None,
        #[cfg(not(target_arch = "wasm32"))]
        player_frame: None,
        #[cfg(not(target_arch = "wasm32"))]
        deck_badge: None,
        #[cfg(not(target_arch = "wasm32"))]
        deck_frame: None,
    }
}

fn display_handle(seat: &Seat) -> &str {
    if seat.ai.is_some() {
        return baylee_client_core::aiplayers::display_name(&seat.handle);
    }
    let handle = seat.handle.trim();
    handle
        .rsplit_once('#')
        .filter(|(_, suffix)| baylee_protocol::social::valid_tag(suffix))
        .map_or(handle, |(name, _)| name)
}

fn player_rank_display(seat: &Seat, lang: Lang) -> &str {
    if seat.player_rank.is_empty() {
        slots::role(seat, lang).unwrap_or(&seat.format_label)
    } else {
        seat.player_rank.as_str()
    }
}

fn deck_rank_display(seat: &Seat) -> &str {
    if !seat.deck_rank.is_empty() {
        seat.deck_rank.as_str()
    } else if !seat.format_label.is_empty() {
        seat.format_label.as_str()
    } else {
        "—"
    }
}

impl Seat {
    #[cfg(not(target_arch = "wasm32"))]
    fn accent_frame(&self) -> Option<RankArt> {
        self.player_frame
            .filter(|art| self.is_ranked || art.is_placed())
    }

    #[allow(clippy::unused_self)] // a page asks nothing of it
    fn engraved(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.player_frame.is_some_and(RankArt::is_placed)
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }
}

fn seat_accent(seat: &Seat) -> Color {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(frame) = seat.accent_frame() {
        return frame.label_ink();
    }
    if seat.own {
        GOLD_ACCENT
    } else {
        Color::srgb(0.70, 0.75, 0.88)
    }
}

fn deck_accent(seat: &Seat) -> Color {
    #[cfg(target_arch = "wasm32")]
    let _ = seat;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(frame) = seat.deck_frame {
        return frame.label_ink();
    }
    // Unknown and estimated decks never inherit the player's metal.
    Color::srgb(0.70, 0.75, 0.88)
}

fn seat_gem(seat: &Seat) -> Color {
    #[cfg(target_arch = "wasm32")]
    let _ = seat;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(frame) = seat.accent_frame() {
        return frame.gem();
    }
    GOLD_ACCENT
}

fn seat_rim(seat: &Seat, accent: Color) -> Color {
    if seat.own || seat.is_ranked || seat.engraved() {
        accent.with_alpha(if seat.own { 0.72 } else { 0.54 })
    } else {
        Color::srgba(0.50, 0.56, 0.72, 0.48)
    }
}

fn top_bar_colour(seat: &Seat, accent: Color) -> Color {
    // The ranked material draws a cut jewel in this space. Leave only
    // a faint tint over it while keeping the same reserved layout height.
    if seat.engraved() {
        return accent.with_alpha(0.10);
    }
    accent.with_alpha(if seat.own { 0.90 } else { 0.62 })
}

fn deck_subplate_rim(seat: &Seat, deck_acc: Color) -> Color {
    if seat.own || seat.is_ranked {
        deck_acc.with_alpha(if seat.own { 0.56 } else { 0.44 })
    } else {
        Color::srgba(0.46, 0.52, 0.68, 0.40)
    }
}

fn identity_tint(seat: &Seat) -> Color {
    if let Some(kind) = seat.ai {
        crate::aibadge::ink(kind)
    } else if seat.own {
        GOLD_ACCENT
    } else {
        Color::srgb(0.78, 0.82, 0.92)
    }
}

mod layout;
pub(super) mod motion;
mod seating;
use layout::{LayoutPlan, PlateScale, SeatPlacement, TeamWingHeader, compute_layout};

mod slots;
use slots::{apply_slot_updates, format_stat_values, resolved_deck_art, sync_ready_deck_art};

mod wings;
use wings::draw_layout;

mod player;
use player::{spawn_icon_record_row, spawn_seat_assembly};

mod ornament;
use ornament::spawn_ornate_separator;

mod deck;
use deck::spawn_deck_content_row;

mod portrait;
use portrait::{spawn_borderless_glow_emblem, spawn_portrait};

#[cfg(test)]
mod tests;
