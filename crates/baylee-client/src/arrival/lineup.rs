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
    hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold, tf_italic},
    shellkit::avatar,
};
use baylee_client_core::{
    i18n::{Lang, Phrase},
    lobby::{GameSummary, SeatKind},
};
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
const TEAM_ALLY: Color = Color::srgb(0.54, 0.78, 0.96);
const TEAM_FOE: Color = Color::srgb(0.90, 0.56, 0.52);

#[derive(Component)]
pub(super) struct Lineup;

/// This disc wears the frame of the format being played.
#[derive(Component)]
pub(crate) struct Portrait;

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
    PortraitFrameArt,
    SeparatorRule,
    SeparatorGem,
    DeckSubPlate,
    DeckArtFrame,
    DeckArtImage,
    DeckCrestIcon,
    DeckName,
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
    pub(super) is_ranked: bool,
    pub(super) format_label: String,
    pub(super) tier_index: Option<u8>,
    pub(super) player_rank: String,
    pub(super) player_elo: String,
    pub(super) season_stats: Option<SeasonStats>,
    pub(super) deck_name: String,
    pub(super) deck_private: bool,
    pub(super) deck_art_path: Option<String>,
    pub(super) deck_tier_index: Option<u8>,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LayoutMode {
    Versus,
    TwoTeams,
    OrbitalFfa,
    CompactStack,
}

/// Structural layout signature: only when this changes do card skeletons get
/// rebuilt. All async seat/rank/stats/deck/artwork enrichment updates slots
/// strictly in place.
#[derive(Clone, PartialEq, Eq)]
struct LayoutKey {
    count: usize,
    mode: LayoutMode,
    lang: Lang,
    canvas_w: u16,
    canvas_h: u16,
    teams: Vec<Option<u8>>,
    ai_kinds: Vec<Option<baylee_client_core::aiplayers::AiKind>>,
    portrait_handles: Vec<String>,
}

#[derive(Default)]
pub(super) struct Painted {
    layout: Option<LayoutKey>,
    seats: Vec<Seat>,
    deck_art: HashMap<String, Handle<Image>>,
}

/// Exact deterministic heights & typography for a Player Plate + Ornate
/// Separator + Hanging Deck Sub-Plate assembly.
///
/// Invariants:
/// - `row1_h + row2_h + row3_h + 2.0 * row_gap == header_h`, so the left Avatar
///   (`header_h`), center 3-row text stack (`header_h`), and right borderless
///   Rank Emblem (`header_h`) share exact top & bottom horizontal edges.
/// - `deck_rows_height() == deck_h`, so the left Deck Artwork, center deck text
///   stack, and right borderless Deck Rank Emblem share exact top & bottom edges
///   with zero vertical clipping across every scale.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PlateScale {
    pad_x: f32,
    pad_y: f32,
    col_gap: f32,
    top_bar_h: f32,
    border_w: f32,
    row1_h: f32,
    row2_h: f32,
    row3_h: f32,
    row_gap: f32,
    header_h: f32,
    sep_h: f32,
    gem_sz: f32,
    deck_inset: f32,
    deck_pad_x: f32,
    deck_pad_top: f32,
    deck_pad_bot: f32,
    deck_col_gap: f32,
    deck_row1_h: f32,
    deck_row2_h: f32,
    deck_row3_h: f32,
    deck_row_gap: f32,
    deck_h: f32,
    deck_art_w: f32,
    show_deck_row3: bool,
    name_sz: f32,
    name_icon_sz: f32,
    rank_sz: f32,
    elo_sz: f32,
    stat_sz: f32,
    stat_icon_sz: f32,
    stat_gap: f32,
    deck_name_sz: f32,
    deck_rank_sz: f32,
    deck_elo_sz: f32,
    deck_stat_sz: f32,
    deck_stat_icon_sz: f32,
}

impl PlateScale {
    fn wide_full() -> Self {
        let (row1_h, row2_h, row3_h, row_gap) = (27.0, 21.0, 18.0, 3.0);
        let header_h = row1_h + row2_h + row3_h + 2.0 * row_gap; // 72.0
        let (deck_row1_h, deck_row2_h, deck_row3_h, deck_row_gap) = (22.0, 19.0, 17.0, 3.0);
        let deck_h = deck_row1_h + deck_row2_h + deck_row3_h + 2.0 * deck_row_gap; // 64.0
        Self {
            pad_x: 18.0,
            pad_y: 13.0,
            col_gap: 15.0,
            top_bar_h: 2.5,
            border_w: 1.5,
            row1_h,
            row2_h,
            row3_h,
            row_gap,
            header_h,
            sep_h: 14.0,
            gem_sz: 9.0,
            deck_inset: 12.0,
            deck_pad_x: 16.0,
            deck_pad_top: 4.5,
            deck_pad_bot: 10.5,
            deck_col_gap: 13.0,
            deck_row1_h,
            deck_row2_h,
            deck_row3_h,
            deck_row_gap,
            deck_h,
            deck_art_w: (deck_h * 1.38).round(), // 88.0
            show_deck_row3: true,
            name_sz: 20.0,
            name_icon_sz: 15.0,
            rank_sz: 15.5,
            elo_sz: 13.0,
            stat_sz: 12.5,
            stat_icon_sz: 11.5,
            stat_gap: 12.0,
            deck_name_sz: 15.0,
            deck_rank_sz: 13.0,
            deck_elo_sz: 11.5,
            deck_stat_sz: 11.5,
            deck_stat_icon_sz: 10.5,
        }
    }

    fn full() -> Self {
        let (row1_h, row2_h, row3_h, row_gap) = (25.0, 20.0, 17.0, 3.0);
        let header_h = row1_h + row2_h + row3_h + 2.0 * row_gap; // 68.0
        let (deck_row1_h, deck_row2_h, deck_row3_h, deck_row_gap) = (20.0, 18.0, 16.0, 3.0);
        let deck_h = deck_row1_h + deck_row2_h + deck_row3_h + 2.0 * deck_row_gap; // 60.0
        Self {
            pad_x: 16.0,
            pad_y: 11.0,
            col_gap: 13.0,
            top_bar_h: 2.5,
            border_w: 1.5,
            row1_h,
            row2_h,
            row3_h,
            row_gap,
            header_h,
            sep_h: 13.0,
            gem_sz: 8.5,
            deck_inset: 11.0,
            deck_pad_x: 14.0,
            deck_pad_top: 4.5,
            deck_pad_bot: 9.5,
            deck_col_gap: 11.0,
            deck_row1_h,
            deck_row2_h,
            deck_row3_h,
            deck_row_gap,
            deck_h,
            deck_art_w: (deck_h * 1.38).round(), // 83.0
            show_deck_row3: true,
            name_sz: 18.5,
            name_icon_sz: 14.0,
            rank_sz: 14.5,
            elo_sz: 12.5,
            stat_sz: 12.0,
            stat_icon_sz: 11.0,
            stat_gap: 11.5,
            deck_name_sz: 14.0,
            deck_rank_sz: 12.5,
            deck_elo_sz: 11.0,
            deck_stat_sz: 11.0,
            deck_stat_icon_sz: 10.0,
        }
    }

    fn medium() -> Self {
        let (row1_h, row2_h, row3_h, row_gap) = (20.0, 17.0, 14.0, 2.0);
        let header_h = row1_h + row2_h + row3_h + 2.0 * row_gap; // 55.0
        let (deck_row1_h, deck_row2_h, deck_row3_h, deck_row_gap) = (16.0, 15.0, 14.0, 2.0);
        let deck_h = deck_row1_h + deck_row2_h + deck_row3_h + 2.0 * deck_row_gap; // 49.0
        Self {
            pad_x: 13.0,
            pad_y: 6.0,
            col_gap: 10.0,
            top_bar_h: 2.0,
            border_w: 1.4,
            row1_h,
            row2_h,
            row3_h,
            row_gap,
            header_h,
            sep_h: 9.0,
            gem_sz: 7.0,
            deck_inset: 9.0,
            deck_pad_x: 11.0,
            deck_pad_top: 3.0,
            deck_pad_bot: 5.5,
            deck_col_gap: 9.0,
            deck_row1_h,
            deck_row2_h,
            deck_row3_h,
            deck_row_gap,
            deck_h,
            deck_art_w: (deck_h * 1.38).round(), // 68.0
            show_deck_row3: true,
            name_sz: 14.5,
            name_icon_sz: 11.5,
            rank_sz: 12.0,
            elo_sz: 10.5,
            stat_sz: 10.0,
            stat_icon_sz: 9.0,
            stat_gap: 8.5,
            deck_name_sz: 11.5,
            deck_rank_sz: 10.5,
            deck_elo_sz: 9.5,
            deck_stat_sz: 9.5,
            deck_stat_icon_sz: 8.5,
        }
    }

    fn compact() -> Self {
        let (row1_h, row2_h, row3_h, row_gap) = (18.0, 15.0, 13.0, 1.5);
        let header_h = row1_h + row2_h + row3_h + 2.0 * row_gap; // 49.0
        let (deck_row1_h, deck_row2_h, deck_row3_h, deck_row_gap) = (17.0, 14.0, 0.0, 1.0);
        let deck_h = deck_row1_h + deck_row2_h + deck_row_gap; // 32.0
        Self {
            pad_x: 10.0,
            pad_y: 4.0,
            col_gap: 8.0,
            top_bar_h: 2.0,
            border_w: 1.2,
            row1_h,
            row2_h,
            row3_h,
            row_gap,
            header_h,
            sep_h: 7.0,
            gem_sz: 6.0,
            deck_inset: 7.0,
            deck_pad_x: 9.0,
            deck_pad_top: 2.0,
            deck_pad_bot: 4.0,
            deck_col_gap: 8.0,
            deck_row1_h,
            deck_row2_h,
            deck_row3_h,
            deck_row_gap,
            deck_h,
            deck_art_w: (deck_h * 1.38).round(), // 44.0
            show_deck_row3: false,
            name_sz: 13.0,
            name_icon_sz: 10.5,
            rank_sz: 11.0,
            elo_sz: 9.8,
            stat_sz: 9.5,
            stat_icon_sz: 8.5,
            stat_gap: 7.0,
            deck_name_sz: 11.2,
            deck_rank_sz: 10.0,
            deck_elo_sz: 9.2,
            deck_stat_sz: 9.0,
            deck_stat_icon_sz: 8.5,
        }
    }

    #[cfg(test)]
    fn deck_rows_height(self) -> f32 {
        if self.show_deck_row3 {
            self.deck_row1_h + self.deck_row2_h + self.deck_row3_h + 2.0 * self.deck_row_gap
        } else {
            self.deck_row1_h + self.deck_row2_h + self.deck_row_gap
        }
    }

    fn for_slot(slot_h: f32, canvas_w: f32) -> Self {
        if canvas_w >= 1700.0 {
            let wide = Self::wide_full();
            if slot_h >= wide.total_height() {
                return wide;
            }
        }
        let full = Self::full();
        if slot_h >= full.total_height() {
            return full;
        }
        let med = Self::medium();
        if slot_h >= med.total_height() {
            return med;
        }
        Self::compact()
    }

    fn player_plate_height(self) -> f32 {
        (self.top_bar_h + self.pad_y * 2.0 + self.header_h + self.border_w * 2.0).ceil()
    }

    fn deck_plate_height(self) -> f32 {
        (self.sep_h + self.deck_pad_top + self.deck_h + self.deck_pad_bot + self.border_w).ceil()
    }

    fn total_height(self) -> f32 {
        self.player_plate_height() + self.deck_plate_height()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SeatPlacement {
    seat_idx: usize,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TeamWingHeader {
    team_number: u8,
    ally: bool,
    left: f32,
    top: f32,
    width: f32,
    rail_left: f32,
    rail_top: f32,
    rail_height: f32,
}

#[derive(Clone, Debug, PartialEq)]
struct LayoutPlan {
    mode: LayoutMode,
    scale: PlateScale,
    placements: Vec<SeatPlacement>,
    team_headers: Vec<TeamWingHeader>,
    vs_top_px: Option<f32>,
    safe_top: f32,
    safe_bottom: f32,
    gold_inner_x: f32,
}

/// Detects a clean 2-team matchup (`team_a`, `team_b`) when every seat carries
/// a team and there are exactly two distinct teams. Viewer's team comes first.
fn detect_two_teams(seats: &[Seat]) -> Option<(u8, u8)> {
    if seats.len() < 3 {
        return None;
    }
    let mut teams: Vec<u8> = Vec::new();
    for seat in seats {
        let team = seat.team?;
        if !teams.contains(&team) {
            teams.push(team);
        }
    }
    if teams.len() != 2 {
        return None;
    }
    let own_team = seats.iter().find(|s| s.own).and_then(|s| s.team);
    let left_team = own_team.unwrap_or(teams[0]);
    let right_team = teams
        .into_iter()
        .find(|&t| t != left_team)
        .unwrap_or(left_team);
    Some((left_team, right_team))
}

#[allow(clippy::too_many_lines)]
fn compute_layout(canvas: Vec2, seats: &[Seat]) -> LayoutPlan {
    let w = canvas.x.max(320.0);
    let h = canvas.y.max(320.0);
    let count = seats.len();

    let frame_px = h * OUTER_FRAME_INSET_RATIO;
    let gold_inner_x = frame_px + h * 0.0055;
    let (_, pad_y) = cover_padding(canvas);

    // Safe vertical band strictly between top brand/mode pill and bottom footer.
    let header_h_est = (h * 0.080).clamp(54.0, 72.0);
    let footer_h_est = (h * 0.164).clamp(116.0, 146.0);
    let safe_top = (pad_y + header_h_est).round();
    let safe_bottom = (h - pad_y - footer_h_est).round();
    let band_h = (safe_bottom - safe_top).max(120.0);

    // Astrolabe keep-out geometry matching `shaders/loading.wesl` exactly.
    let cx = w * 0.5;
    let cy = h * 0.44;
    let astro_r = h * 0.222 + 12.0;
    let milestone_y = h * 0.675;
    let milestone_half_w = (h * 0.055).max(34.0);
    let vs_y = (milestone_y + 14.0).min(safe_bottom - 26.0);

    let wing_zone_w = (cx - astro_r - gold_inner_x).max(0.0);
    let desktop_wings = count >= 2 && w >= 920.0 && h >= 580.0 && wing_zone_w >= 260.0;

    if !desktop_wings {
        let card_w = (w - 2.0 * (gold_inner_x + 12.0)).clamp(240.0, 440.0);
        let gap = 8.0;
        let rows = count.max(1);
        #[expect(clippy::cast_precision_loss, reason = "rows is 1..=8")]
        let slot_h = (band_h - gap * (rows - 1) as f32) / rows as f32;
        let scale = PlateScale::for_slot(slot_h, w);
        let card_h = scale.total_height().min(slot_h.max(90.0));
        #[expect(clippy::cast_precision_loss, reason = "rows is 1..=8")]
        let total_h = card_h * rows as f32 + gap * (rows - 1) as f32;
        let start_y = (safe_top + (band_h - total_h) * 0.5).max(safe_top);
        let left = ((w - card_w) * 0.5).round();
        let placements = (0..count)
            .map(|i| {
                #[expect(clippy::cast_precision_loss, reason = "i is 0..8")]
                let top = (start_y + i as f32 * (card_h + gap)).round();
                SeatPlacement {
                    seat_idx: i,
                    left,
                    top,
                    width: card_w,
                    height: card_h,
                }
            })
            .collect();
        return LayoutPlan {
            mode: LayoutMode::CompactStack,
            scale,
            placements,
            team_headers: Vec::new(),
            vs_top_px: None,
            safe_top,
            safe_bottom,
            gold_inner_x,
        };
    }

    // Balanced symmetrical wing sizing: equal breathing room between the outer
    // gold border hairline and the central astrolabe keep-out circle!
    let min_wing_pad = (w * 0.018).clamp(20.0, 42.0);
    let max_card_w = if count == 2 { 536.0 } else { 484.0 };
    let card_w = (wing_zone_w - 2.0 * min_wing_pad)
        .floor()
        .clamp(280.0, max_card_w);
    let wing_left_x = (gold_inner_x + (wing_zone_w - card_w) * 0.5).round();
    let wing_right_x = (w - wing_left_x - card_w).round();

    // 1. 1v1 Versus: symmetric left/right flanking centered on the astrolabe's horizontal axis.
    if count == 2 {
        let scale = PlateScale::for_slot(band_h, w);
        let card_h = scale.total_height();
        let top = (cy - card_h * 0.5)
            .clamp(safe_top, (safe_bottom - card_h).max(safe_top))
            .round();
        return LayoutPlan {
            mode: LayoutMode::Versus,
            scale,
            placements: vec![
                SeatPlacement {
                    seat_idx: 0,
                    left: wing_left_x,
                    top,
                    width: card_w,
                    height: card_h,
                },
                SeatPlacement {
                    seat_idx: 1,
                    left: wing_right_x,
                    top,
                    width: card_w,
                    height: card_h,
                },
            ],
            team_headers: Vec::new(),
            vs_top_px: Some(vs_y.round()),
            safe_top,
            safe_bottom,
            gold_inner_x,
        };
    }

    // 2. Two-Team Mode (2v2, 3v3, 4v4, etc.): opposing Left Team Wing vs Right Team Wing.
    if let Some((left_team, right_team)) = detect_two_teams(seats) {
        let left_indices: Vec<usize> = seats
            .iter()
            .enumerate()
            .filter(|(_, s)| s.team == Some(left_team))
            .map(|(i, _)| i)
            .collect();
        let right_indices: Vec<usize> = seats
            .iter()
            .enumerate()
            .filter(|(_, s)| s.team == Some(right_team))
            .map(|(i, _)| i)
            .collect();
        let max_side = left_indices.len().max(right_indices.len()).max(1);
        let team_hdr_h = if max_side >= 4 { 20.0 } else { 26.0 };
        let row_gap = match max_side {
            0..=2 => 18.0,
            3 => 10.0,
            _ if band_h >= 580.0 => 6.0,
            _ => 4.0,
        };
        let wing_avail_h = (band_h - team_hdr_h - 4.0).max(100.0);
        #[expect(clippy::cast_precision_loss, reason = "max_side is 1..=7")]
        let slot_h = (wing_avail_h - row_gap * (max_side - 1) as f32) / max_side as f32;
        let scale = PlateScale::for_slot(slot_h, w);
        let card_h = scale.total_height();

        let place_wing = |indices: &[usize], x: f32| -> (Vec<SeatPlacement>, f32, f32) {
            #[expect(clippy::cast_precision_loss, reason = "indices.len() is 1..=7")]
            let stack_h =
                card_h * indices.len() as f32 + row_gap * (indices.len().saturating_sub(1)) as f32;
            let ideal_start = cy - stack_h * 0.5;
            let min_start = safe_top + team_hdr_h + 4.0;
            let max_start = (safe_bottom - stack_h).max(min_start);
            let start_y = ideal_start.clamp(min_start, max_start).round();
            let list = indices
                .iter()
                .enumerate()
                .map(|(row, &seat_idx)| {
                    #[expect(clippy::cast_precision_loss, reason = "row is 0..7")]
                    let top = (start_y + row as f32 * (card_h + row_gap)).round();
                    SeatPlacement {
                        seat_idx,
                        left: x,
                        top,
                        width: card_w,
                        height: card_h,
                    }
                })
                .collect();
            (list, start_y, stack_h)
        };

        let (mut placements, left_y, left_h) = place_wing(&left_indices, wing_left_x);
        let (right_placements, right_y, right_h) = place_wing(&right_indices, wing_right_x);
        placements.extend(right_placements);

        let team_headers = vec![
            TeamWingHeader {
                team_number: left_team.saturating_add(1),
                ally: true,
                left: wing_left_x,
                top: (left_y - team_hdr_h - 2.0).max(safe_top).round(),
                width: card_w,
                rail_left: (wing_left_x - 8.0).max(gold_inner_x + 4.0).round(),
                rail_top: left_y,
                rail_height: left_h,
            },
            TeamWingHeader {
                team_number: right_team.saturating_add(1),
                ally: false,
                left: wing_right_x,
                top: (right_y - team_hdr_h - 2.0).max(safe_top).round(),
                width: card_w,
                rail_left: (wing_right_x + card_w + 5.0)
                    .min(w - gold_inner_x - 6.0)
                    .round(),
                rail_top: right_y,
                rail_height: right_h,
            },
        ];

        return LayoutPlan {
            mode: LayoutMode::TwoTeams,
            scale,
            placements,
            team_headers,
            vs_top_px: Some(vs_y.round()),
            safe_top,
            safe_bottom,
            gold_inner_x,
        };
    }

    // 3. Free-For-All Orbital Layout (3..=8 seats) curving smoothly around the clear center astrolabe!
    let left_n = count / 2;
    let right_n = count - left_n;
    let max_arc = left_n.max(right_n).max(1);
    let row_gap = match max_arc {
        0..=2 => 26.0,
        3 => 12.0,
        _ if band_h >= 580.0 => 10.0,
        _ => 7.0,
    };
    #[expect(clippy::cast_precision_loss, reason = "max_arc is 1..=4")]
    let slot_h = (band_h - row_gap * (max_arc - 1) as f32) / max_arc as f32;
    let scale = PlateScale::for_slot(slot_h, w);
    let card_h = scale.total_height();

    // Compute orbital inward curve that hugs the circular astrolabe contour while
    // guaranteeing exact circle-AABB clearance from both astrolabe & milestone lights.
    let orbital_inward = |top: f32| -> f32 {
        let bottom = top + card_h;
        let closest_y = cy.clamp(top, bottom);
        let dy = (closest_y - cy).abs();
        let circle_dx = (astro_r * astro_r - dy * dy).max(0.0).sqrt();
        // Keep away from the 3 milestone lights below the astrolabe as well.
        let milestone_dx = if bottom >= milestone_y - 16.0 && top <= milestone_y + 20.0 {
            milestone_half_w + 16.0
        } else {
            0.0
        };
        let min_inner_dx = circle_dx.max(milestone_dx);
        let max_curve = (cx - min_inner_dx - (wing_left_x + card_w)).max(0.0);
        // Curve gently inward on off-equator rows so 4P forms a 4-corner orbit,
        // 6P traces a hexagon, and 8P traces an octagon around the astrolabe!
        let y_mid = top + card_h * 0.5;
        let vertical_frac = ((y_mid - cy).abs() / (band_h * 0.45)).clamp(0.0, 1.0);
        (vertical_frac * vertical_frac * 34.0)
            .min(max_curve)
            .round()
    };

    let mut placements = Vec::with_capacity(count);
    let mut place_arc = |indices: std::ops::Range<usize>, is_left: bool| {
        let n = indices.len();
        #[expect(clippy::cast_precision_loss, reason = "n is 1..=4")]
        let stack_h = card_h * n as f32 + row_gap * (n.saturating_sub(1)) as f32;
        let start_y = (cy - stack_h * 0.5)
            .clamp(safe_top, (safe_bottom - stack_h).max(safe_top))
            .round();
        for (row, seat_idx) in indices.enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "row is 0..4")]
            let top = (start_y + row as f32 * (card_h + row_gap)).round();
            let curve = orbital_inward(top);
            let left = if is_left {
                wing_left_x + curve
            } else {
                wing_right_x - curve
            };
            placements.push(SeatPlacement {
                seat_idx,
                left,
                top,
                width: card_w,
                height: card_h,
            });
        }
    };

    place_arc(0..left_n, true);
    place_arc(left_n..count, false);

    LayoutPlan {
        mode: LayoutMode::OrbitalFfa,
        scale,
        placements,
        team_headers: Vec::new(),
        vs_top_px: Some(vs_y.round()),
        safe_top,
        safe_bottom,
        gold_inner_x,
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
    journey: Res<Journey>,
    duel: Res<Duel>,
    time: Res<Time<Real>>,
    (lobby, settings, fonts, assets, images, scale): (
        Option<Res<crate::lobby::LobbyState>>,
        Option<Res<crate::settings::ClientSettings>>,
        Option<Res<UiFonts>>,
        Option<Res<AssetServer>>,
        Option<Res<Assets<Image>>>,
        Option<Res<UiScale>>,
    ),
    windows: Query<&Window, With<PrimaryWindow>>,
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))] dev_preview: Option<
        Res<super::DevPreview>,
    >,
    mut roots: Query<(Entity, &mut Visibility), With<Lineup>>,
    mut slot_nodes: Query<SlotRow<'_>, SlotFilter>,
    mut painted: Local<Painted>,
    #[cfg(not(target_arch = "wasm32"))] (socket, book, mut deck): ranked::Sources,
) {
    let Ok((root, mut visible)) = roots.single_mut() else {
        return;
    };
    if journey.destination != Destination::Table || journey.progress(time.elapsed_secs_f64()) > 0.0
    {
        visible.set_if_neq(Visibility::Hidden);
        if journey.destination != Destination::Table && painted.layout.is_some() {
            commands.entity(root).despawn_children();
            painted.layout = None;
            painted.seats.clear();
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

    // Preload and resolve local/bundled deck artwork handles ahead of layout so
    // images render cleanly in place with zero blank flash.
    if let Some(assets) = assets.as_deref() {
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

    if seats.is_empty() {
        visible.set_if_neq(Visibility::Hidden);
        return;
    }

    let plan = compute_layout(canvas, &seats);
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let key = LayoutKey {
        count: seats.len(),
        mode: plan.mode,
        lang,
        canvas_w: canvas.x.round() as u16,
        canvas_h: canvas.y.round() as u16,
        teams: seats.iter().map(|s| s.team).collect(),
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
        commands.entity(root).despawn_children();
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
    } else if painted.seats != seats {
        // In-place update: ZERO despawns, ZERO layout rebuilds, ZERO flicker!
        apply_slot_updates(
            &mut commands,
            &mut slot_nodes,
            &seats,
            &painted.deck_art,
            images.as_deref(),
            lang,
        );
        painted.seats = seats;
    } else if images.is_some() {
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

    visible.set_if_neq(Visibility::Inherited);
}

fn resolved_deck_art(
    seat: &Seat,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
) -> Option<Handle<Image>> {
    if seat.deck_private {
        return None;
    }
    let path = seat.deck_art_path.as_deref()?;
    let handle = deck_art.get(path)?;
    images
        .is_some_and(|store| store.contains(handle))
        .then(|| handle.clone())
}

fn sync_ready_deck_art(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    seats: &[Seat],
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    for (entity, slot, _, _, _, _, _, mut svis, _, _, simg) in slot_nodes.iter_mut() {
        if slot.field != SlotField::DeckArtImage {
            continue;
        }
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        if let Some(handle) = resolved_deck_art(seat, deck_art, images) {
            if let Some(mut img) = simg {
                if img.image != handle {
                    img.image = handle;
                }
            } else {
                commands.entity(entity).try_insert(ImageNode::new(handle));
            }
            if let Some(v) = svis.as_mut() {
                v.set_if_neq(Visibility::Inherited);
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    for (entity, slot, _, _, _, _, _, mut svis, simg) in slot_nodes.iter_mut() {
        if slot.field != SlotField::DeckArtImage {
            continue;
        }
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        if let Some(handle) = resolved_deck_art(seat, deck_art, images) {
            if let Some(mut img) = simg {
                if img.image != handle {
                    img.image = handle;
                }
            } else {
                commands.entity(entity).try_insert(ImageNode::new(handle));
            }
            if let Some(v) = svis.as_mut() {
                v.set_if_neq(Visibility::Inherited);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn apply_slot_updates(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    seats: &[Seat],
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) {
    for (entity, slot, mut snode, stext, scolor, sborder, sbg, svis, sart, sglow, simg) in
        slot_nodes.iter_mut()
    {
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        update_slot_in_place(
            commands,
            entity,
            slot.field,
            seat,
            deck_art,
            images,
            lang,
            &mut snode,
            stext,
            scolor,
            sborder,
            sbg,
            svis,
            simg,
            sart.copied(),
            sglow.copied(),
        );
    }
}

#[cfg(target_arch = "wasm32")]
fn apply_slot_updates(
    commands: &mut Commands,
    slot_nodes: &mut Query<SlotRow<'_>, SlotFilter>,
    seats: &[Seat],
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) {
    for (entity, slot, mut snode, stext, scolor, sborder, sbg, svis, simg) in slot_nodes.iter_mut()
    {
        let Some(seat) = seats.get(slot.seat) else {
            continue;
        };
        update_slot_in_place(
            commands, entity, slot.field, seat, deck_art, images, lang, &mut snode, stext, scolor,
            sborder, sbg, svis, simg,
        );
    }
}

fn format_stat_values(stats: SeasonStats, lang: Lang) -> (String, String, String, String) {
    let [w, l, d] = [
        Phrase::ArrivalWinsShort,
        Phrase::ArrivalLossesShort,
        Phrase::ArrivalDrawsShort,
    ]
    .map(|p| p.text(lang));
    (
        format!("{} {w}", stats.wins),
        format!("{} {l}", stats.losses),
        format!("{} {d}", stats.draws),
        format!("{}%", stats.win_rate_pct()),
    )
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn update_slot_in_place(
    commands: &mut Commands,
    entity: Entity,
    field: SlotField,
    seat: &Seat,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
    node: &mut Node,
    mut text: Option<Mut<'_, Text>>,
    mut color: Option<Mut<'_, TextColor>>,
    mut border: Option<Mut<'_, BorderColor>>,
    mut bg: Option<Mut<'_, BackgroundColor>>,
    mut vis: Option<Mut<'_, Visibility>>,
    mut img: Option<Mut<'_, ImageNode>>,
    #[cfg(not(target_arch = "wasm32"))] current_art: Option<RankArt>,
    #[cfg(not(target_arch = "wasm32"))] current_glow: Option<RankGlow>,
) {
    let accent = seat_accent(seat);
    let rim = seat_rim(seat, accent);
    let deck_acc = deck_accent(seat);
    let deck_rim = deck_subplate_rim(seat, deck_acc);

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
    #[cfg(not(target_arch = "wasm32"))]
    let sync_glow = |commands: &mut Commands,
                     entity: Entity,
                     wanted: Option<RankArt>,
                     current: Option<RankGlow>,
                     vis: Option<&mut Mut<'_, Visibility>>| {
        let target = wanted.or_else(|| RankArt::badge("unranked", None, false, None));
        if let Some(art) = target {
            let next = RankGlow(art);
            if current != Some(next) {
                commands.entity(entity).try_insert(next);
            }
            if let Some(v) = vis {
                v.set_if_neq(Visibility::Inherited);
            }
        } else if let Some(v) = vis {
            v.set_if_neq(Visibility::Hidden);
        }
    };

    let has_season = seat.season_stats.is_some_and(|s| s.games > 0);
    let p_stats = seat.season_stats.unwrap_or_default();
    let (pw, pl, pd, pr) = format_stat_values(p_stats, lang);
    let has_deck_stats = seat.deck_stats.is_some_and(|s| s.games > 0);
    let d_stats = seat.deck_stats.unwrap_or_default();
    let (dw, dl, dd, dr) = format_stat_values(d_stats, lang);

    match field {
        SlotField::CardFrame => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(rim));
            }
        }
        SlotField::TopBar => {
            if let Some(b) = bg.as_mut() {
                b.set_if_neq(BackgroundColor(accent.with_alpha(if seat.own {
                    0.90
                } else {
                    0.62
                })));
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
        SlotField::Name => {
            set_text(text.as_mut(), display_handle(seat));
        }
        SlotField::PlayerRank => {
            set_text(text.as_mut(), player_rank_display(seat, lang));
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(accent));
            }
        }
        SlotField::PlayerEloSep => {
            let show = !seat.player_elo.is_empty();
            node.display = if show { Display::Flex } else { Display::None };
        }
        SlotField::PlayerElo => {
            let show = !seat.player_elo.is_empty();
            node.display = if show { Display::Flex } else { Display::None };
            set_text(text.as_mut(), &seat.player_elo);
        }
        SlotField::SeasonStatsRow => {
            node.display = if has_season {
                Display::Flex
            } else {
                Display::None
            };
        }
        SlotField::SeasonWins => set_text(text.as_mut(), &pw),
        SlotField::SeasonLosses => set_text(text.as_mut(), &pl),
        SlotField::SeasonDraws => set_text(text.as_mut(), &pd),
        SlotField::SeasonRate => set_text(text.as_mut(), &pr),
        SlotField::SeasonEmpty => {
            node.display = if has_season {
                Display::None
            } else {
                Display::Flex
            };
            let fallback = if seat.format_label.is_empty() {
                "—"
            } else {
                seat.format_label.as_str()
            };
            set_text(text.as_mut(), fallback);
        }
        SlotField::PlayerBadgeGlow => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_glow(
                commands,
                entity,
                seat.player_badge,
                current_glow,
                vis.as_mut(),
            );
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
        SlotField::SeparatorRule => {
            if let Some(b) = bg.as_mut() {
                b.set_if_neq(BackgroundColor(accent.with_alpha(0.52)));
            }
        }
        SlotField::SeparatorGem => {
            if let Some(b) = bg.as_mut() {
                b.set_if_neq(BackgroundColor(seat_gem(seat)));
            }
        }
        SlotField::DeckSubPlate => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(deck_rim));
            }
        }
        SlotField::DeckArtFrame => {
            if let Some(b) = border.as_mut() {
                b.set_if_neq(BorderColor::all(deck_acc.with_alpha(0.55)));
            }
        }
        SlotField::DeckArtImage => {
            if let Some(handle) = resolved_deck_art(seat, deck_art, images) {
                if let Some(image_node) = img.as_mut() {
                    if image_node.image != handle {
                        image_node.image = handle;
                    }
                } else {
                    commands.entity(entity).try_insert(ImageNode::new(handle));
                }
                if let Some(v) = vis.as_mut() {
                    v.set_if_neq(Visibility::Inherited);
                }
            } else if let Some(v) = vis.as_mut() {
                v.set_if_neq(Visibility::Hidden);
            }
        }
        SlotField::DeckCrestIcon => {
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
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(if seat.deck_private {
                    palette::INK.with_alpha(0.72)
                } else {
                    palette::INK
                }));
            }
        }
        SlotField::DeckRank => {
            set_text(text.as_mut(), deck_rank_display(seat));
            if let Some(c) = color.as_mut() {
                c.set_if_neq(TextColor(deck_acc));
            }
        }
        SlotField::DeckEloSep => {
            let show = !seat.deck_elo.is_empty();
            node.display = if show { Display::Flex } else { Display::None };
        }
        SlotField::DeckElo => {
            let show = !seat.deck_elo.is_empty();
            node.display = if show { Display::Flex } else { Display::None };
            set_text(text.as_mut(), &seat.deck_elo);
        }
        SlotField::DeckStatsRow => {
            node.display = if has_deck_stats {
                Display::Flex
            } else {
                Display::None
            };
        }
        SlotField::DeckWins => set_text(text.as_mut(), &dw),
        SlotField::DeckLosses => set_text(text.as_mut(), &dl),
        SlotField::DeckDraws => set_text(text.as_mut(), &dd),
        SlotField::DeckRate => set_text(text.as_mut(), &dr),
        SlotField::DeckSubtitle => {
            node.display = if has_deck_stats {
                Display::None
            } else {
                Display::Flex
            };
            let sub = if seat.deck_subtitle.is_empty() {
                seat.format_label.as_str()
            } else {
                seat.deck_subtitle.as_str()
            };
            set_text(text.as_mut(), sub);
        }
        SlotField::DeckBadgeGlow => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_glow(
                commands,
                entity,
                seat.deck_badge,
                current_glow,
                vis.as_mut(),
            );
        }
        SlotField::DeckBadgeArt => {
            #[cfg(not(target_arch = "wasm32"))]
            sync_art(commands, entity, seat.deck_badge, current_art, vis.as_mut());
        }
        SlotField::DeckBadgeFallback => {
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
        .map(|d| {
            (
                d.name.as_str(),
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
                let mut s = seat(
                    &identity.display_name,
                    own,
                    identity.is_ai,
                    identity.team,
                    room.and_then(|room| listed_seat(room, id)),
                    lang,
                );
                if let Some((name, ref fmt, ref art_url)) = fallback_deck {
                    if own {
                        if s.deck_name == Phrase::ArrivalDeckUndisclosed.text(lang)
                            && !name.is_empty()
                        {
                            name.clone_into(&mut s.deck_name);
                        }
                        if s.deck_art_path.is_none() && !s.deck_private {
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
                let s = seat(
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
                let s = {
                    let mut s = s;
                    enrich.seat(&mut s, Some(chair), None, lang);
                    s
                };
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
            let mut own_seat = seat(Phrase::You.text(lang), true, false, None, None, lang);
            if let Some((name, ref fmt, ref art_url)) = fallback_deck {
                if !name.is_empty() {
                    name.clone_into(&mut own_seat.deck_name);
                }
                if !fmt.is_empty() {
                    fmt.clone_into(&mut own_seat.format_label);
                    fmt.clone_into(&mut own_seat.deck_rank);
                }
                own_seat.deck_art_path.clone_from(art_url);
            }
            let diff_wire = baylee_core::preset::AIProfile::NAMED
                .get(lobby.play.difficulty)
                .map_or("steady", |(wire, _)| *wire);
            let level = baylee_client_core::i18n::ai_name(lang, diff_wire).unwrap_or("AI");
            let house_label = format!("{level} 1");
            let mut house_seat = seat(&house_label, false, true, None, None, lang);
            if let Some((_, ref fmt, _)) = fallback_deck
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
        ai: ai.then_some(baylee_client_core::aiplayers::AiKind::House),
        team,
        is_ranked: false,
        format_label: format_label.clone(),
        tier_index: None,
        player_rank: String::new(),
        player_elo: String::new(),
        season_stats: None,
        deck_name: chair.filter(|chair| !chair.deck.is_empty()).map_or_else(
            || Phrase::ArrivalDeckUndisclosed.text(lang).into(),
            |chair| chair.deck.clone(),
        ),
        deck_private: false,
        deck_art_path: None,
        deck_tier_index: None,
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
    }
}

fn display_handle(seat: &Seat) -> &str {
    seat.ai.map_or(seat.handle.as_str(), |_| {
        baylee_client_core::aiplayers::display_name(&seat.handle)
    })
}

fn player_rank_display(seat: &Seat, lang: Lang) -> &str {
    if !seat.player_rank.is_empty() {
        seat.player_rank.as_str()
    } else if !seat.format_label.is_empty() {
        seat.format_label.as_str()
    } else {
        Phrase::RankedUnranked.text(lang)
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

fn seat_accent(seat: &Seat) -> Color {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(tier) = seat.tier_index {
        return RankArt::tier_metal(tier);
    }
    if seat.own {
        GOLD_ACCENT
    } else {
        Color::srgb(0.70, 0.75, 0.88)
    }
}

fn deck_accent(seat: &Seat) -> Color {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(tier) = seat.deck_tier_index {
        return RankArt::tier_metal(tier);
    }
    seat_accent(seat)
}

fn seat_gem(seat: &Seat) -> Color {
    #[cfg(target_arch = "wasm32")]
    let _ = seat;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(tier) = seat.tier_index {
        return RankArt::tier_gem(tier);
    }
    GOLD_ACCENT
}

fn seat_rim(seat: &Seat, accent: Color) -> Color {
    if seat.own || seat.is_ranked {
        accent.with_alpha(if seat.own { 0.72 } else { 0.54 })
    } else {
        Color::srgba(0.50, 0.56, 0.72, 0.48)
    }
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

#[allow(clippy::too_many_arguments)]
fn draw_layout(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    seats: &[Seat],
    plan: &LayoutPlan,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) {
    // Team wing headers & vertical team binding rails for TwoTeams layouts.
    for hdr in &plan.team_headers {
        let wing_hdr = spawn_team_wing_header(commands, fonts, *hdr, lang);
        let wing_rail = spawn_team_wing_rail(commands, *hdr);
        commands.entity(root).add_children(&[wing_hdr, wing_rail]);
    }

    // Spawn each redesigned Player Plate + Ornate Separator + Hanging Deck Sub-Plate.
    for place in &plan.placements {
        let Some(seat) = seats.get(place.seat_idx) else {
            continue;
        };
        let assembly = spawn_seat_assembly(
            commands,
            fonts,
            place.seat_idx,
            seat,
            *place,
            plan.scale,
            deck_art,
            images,
            lang,
        );
        commands.entity(root).add_child(assembly);
    }

    // Floating center crest anchored cleanly below `loading.wesl`'s milestone lights:
    // `V S` for 1v1 & Two-Team matchups, `F F A` for Free-For-All orbital tables!
    if let Some(vs_top) = plan.vs_top_px {
        let ranked = seats.first().is_some_and(|s| s.is_ranked);
        let label = match plan.mode {
            LayoutMode::OrbitalFfa => "F F A",
            _ => "V S",
        };
        let crest = spawn_center_crest(commands, fonts, label, ranked, vs_top);
        commands.entity(root).add_child(crest);
    }
}

fn spawn_team_wing_header(
    commands: &mut Commands,
    fonts: &UiFonts,
    hdr: TeamWingHeader,
    lang: Lang,
) -> Entity {
    let tint = if hdr.ally { TEAM_ALLY } else { TEAM_FOE };
    let label = Phrase::ArrivalTeam
        .fill(lang, &[&hdr.team_number.to_string()])
        .to_uppercase();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(hdr.left),
                top: Val::Px(hdr.top),
                width: Val::Px(hdr.width),
                height: Val::Px(20.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.38)),
                Pickable::IGNORE,
            ));
            row.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(2.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(999.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(5.0),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.12)),
                BorderColor::all(tint.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                pill.spawn((
                    Text::new(glyph::SHIELD.to_string()),
                    icon_tf(fonts, 9.5),
                    TextColor(tint),
                    Pickable::IGNORE,
                ));
                pill.spawn((
                    Text::new(label),
                    tf_bold(fonts, 10.5),
                    TextColor(tint),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.38)),
                Pickable::IGNORE,
            ));
        })
        .id()
}

fn spawn_team_wing_rail(commands: &mut Commands, hdr: TeamWingHeader) -> Entity {
    let tint = if hdr.ally { TEAM_ALLY } else { TEAM_FOE };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(hdr.rail_left),
                top: Val::Px(hdr.rail_top + 6.0),
                width: Val::Px(2.5),
                height: Val::Px((hdr.rail_height - 12.0).max(8.0)),
                border_radius: BorderRadius::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(tint.with_alpha(0.52)),
            Pickable::IGNORE,
        ))
        .id()
}

fn spawn_center_crest(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    ranked: bool,
    vs_top_px: f32,
) -> Entity {
    let accent = if ranked {
        GOLD_ACCENT
    } else {
        Color::srgb(0.78, 0.75, 0.68)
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
                    padding: UiRect::axes(Val::Px(15.0), Val::Px(4.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(999.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.04, 0.07, 0.84)),
                BorderColor::all(accent.with_alpha(0.58)),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                pill.spawn((
                    Text::new(label),
                    TextFont {
                        font: fonts.serif.clone().into(),
                        font_size: 13.5.into(),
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

/// Complete seat assembly:
/// 1. Upper **Player Plate** (exact 3-row height-aligned Avatar | Name, Rating/Elo, Season Record with icons | Borderless Shadow-Glow Rank Emblem)
/// 2. Flush **Hanging Deck Sub-Plate** inset slightly on left & right with a richly ornamented filigree separator + suspension clasps, left Deck Picture / ornamental private card-back crest, center Deck Name + current-season Rank/Elo/Record, and right borderless Shadow-Glow Deck Rank Emblem!
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn spawn_seat_assembly(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    place: SeatPlacement,
    s: PlateScale,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) -> Entity {
    let accent = seat_accent(seat);
    let rim = seat_rim(seat, accent);
    let deck_acc = deck_accent(seat);
    let deck_rim = deck_subplate_rim(seat, deck_acc);

    let assembly = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(place.left),
                top: Val::Px(place.top),
                width: Val::Px(place.width),
                height: Val::Px(place.height),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // --- 1. Upper Player Plate ---
    let bottom_corner = (s.deck_inset - 1.0).clamp(5.0, 9.0);
    let player_plate = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::CardFrame,
            },
            Node {
                width: Val::Px(place.width),
                height: Val::Px(s.player_plate_height()),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(s.border_w)),
                border_radius: BorderRadius {
                    top_left: Val::Px(12.0).into(),
                    top_right: Val::Px(12.0).into(),
                    bottom_left: Val::Px(bottom_corner).into(),
                    bottom_right: Val::Px(bottom_corner).into(),
                },
                ..default()
            },
            BackgroundColor(if seat.own { SURFACE_OWN } else { SURFACE_OTHER }),
            BorderColor::all(rim),
            crate::hud::soft_shadow(),
            ZIndex(2),
            Pickable::IGNORE,
        ))
        .id();

    // Inset top metallic accent crown bar (avoids needing Overflow::clip on the
    // outer plate so the right rank emblem's shadow-glow radiates cleanly).
    let top_bar = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::TopBar,
            },
            Node {
                width: Val::Px((place.width - 28.0).max(40.0)),
                height: Val::Px(s.top_bar_h),
                align_self: AlignSelf::Center,
                border_radius: BorderRadius {
                    top_left: Val::Px(0.0).into(),
                    top_right: Val::Px(0.0).into(),
                    bottom_left: Val::Px(2.0).into(),
                    bottom_right: Val::Px(2.0).into(),
                },
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(accent.with_alpha(if seat.own { 0.90 } else { 0.62 })),
            Pickable::IGNORE,
        ))
        .id();

    let player_body = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(s.pad_x), Val::Px(s.pad_y)),
                column_gap: Val::Px(s.col_gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let avatar_disc = spawn_portrait(commands, fonts, seat_idx, seat, s.header_h);
    let middle_col = spawn_player_three_rows(commands, fonts, seat_idx, seat, accent, s, lang);
    let player_emblem = spawn_borderless_glow_emblem(
        commands,
        fonts,
        seat_idx,
        SlotField::PlayerBadgeGlow,
        SlotField::PlayerBadgeArt,
        SlotField::PlayerBadgeFallback,
        #[cfg(not(target_arch = "wasm32"))]
        seat.player_badge,
        glyph::SHIELD,
        accent,
        s.header_h,
    );

    commands
        .entity(player_body)
        .add_children(&[avatar_disc, middle_col, player_emblem]);
    commands
        .entity(player_plate)
        .add_children(&[top_bar, player_body]);

    // --- 2. Hanging Deck Sub-Plate (slightly narrower, suspended underneath) ---
    let deck_w = (place.width - 2.0 * s.deck_inset).max(200.0);
    let deck_plate = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::DeckSubPlate,
            },
            Node {
                width: Val::Px(deck_w),
                height: Val::Px(s.deck_plate_height()),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                border: UiRect {
                    left: Val::Px(s.border_w),
                    right: Val::Px(s.border_w),
                    bottom: Val::Px(s.border_w),
                    top: Val::Px(0.0),
                },
                border_radius: BorderRadius {
                    top_left: Val::Px(0.0).into(),
                    top_right: Val::Px(0.0).into(),
                    bottom_left: Val::Px(11.0).into(),
                    bottom_right: Val::Px(11.0).into(),
                },
                ..default()
            },
            BackgroundColor(if seat.own {
                DECK_SURFACE_OWN
            } else {
                DECK_SURFACE_OTHER
            }),
            BorderColor::all(deck_rim),
            crate::hud::soft_shadow(),
            ZIndex(1),
            Pickable::IGNORE,
        ))
        .id();

    let separator = spawn_ornate_separator(commands, seat_idx, accent, seat_gem(seat), s);
    let deck_body = spawn_deck_content_row(
        commands, fonts, seat_idx, seat, deck_acc, s, deck_art, images, lang,
    );

    commands
        .entity(deck_plate)
        .add_children(&[separator, deck_body]);
    commands
        .entity(assembly)
        .add_children(&[player_plate, deck_plate]);
    assembly
}

/// Center 3-row player text stack whose exact height equals `s.header_h`,
/// matching both the left Avatar and the right Borderless Shadow-Glow Emblem.
#[allow(clippy::too_many_lines)]
fn spawn_player_three_rows(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    accent: Color,
    s: PlateScale,
    lang: Lang,
) -> Entity {
    let id_tint = identity_tint(seat);
    let id_icon = seat
        .ai
        .map_or(glyph::PERSON, crate::aibadge::glyph)
        .to_string();
    let has_elo = !seat.player_elo.is_empty();
    let has_season = seat.season_stats.is_some_and(|st| st.games > 0);
    let stats = seat.season_stats.unwrap_or_default();

    commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::Px(0.0),
                height: Val::Px(s.header_h),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|col| {
            // Row 1: Player / AI icon BEFORE the name.
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.row1_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row1| {
                row1.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::IdentityIcon,
                    },
                    Text::new(id_icon),
                    icon_tf(fonts, s.name_icon_sz),
                    TextColor(id_tint),
                    Node {
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
                row1.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::Name,
                    },
                    Text::new(display_handle(seat)),
                    tf_bold(fonts, s.name_sz),
                    TextColor(palette::INK),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });

            // Row 2: Season Rating + subtle Elo (`Diamant II  ·  1942 Elo`).
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.row2_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row2| {
                row2.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerRank,
                    },
                    Text::new(player_rank_display(seat, lang)),
                    tf_bold(fonts, s.rank_sz),
                    TextColor(accent),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                row2.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerEloSep,
                    },
                    Node {
                        display: if has_elo {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new("·"),
                    tf(fonts, s.elo_sz),
                    TextColor(palette::MUTED.with_alpha(0.50)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                row2.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::PlayerElo,
                    },
                    Node {
                        display: if has_elo {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new(seat.player_elo.clone()),
                    tf(fonts, s.elo_sz),
                    TextColor(palette::INK.with_alpha(0.64)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });

            // Row 3: Current-season Wins / Losses / Draws / Winrate with crisp icons.
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.row3_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row3| {
                spawn_icon_record_row(
                    row3,
                    fonts,
                    seat_idx,
                    has_season,
                    stats,
                    SlotField::SeasonStatsRow,
                    SlotField::SeasonWins,
                    SlotField::SeasonLosses,
                    SlotField::SeasonDraws,
                    SlotField::SeasonRate,
                    s.stat_sz,
                    s.stat_icon_sz,
                    s.stat_gap,
                    lang,
                );
                row3.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::SeasonEmpty,
                    },
                    Node {
                        display: if has_season {
                            Display::None
                        } else {
                            Display::Flex
                        },
                        ..default()
                    },
                    Text::new(if seat.format_label.is_empty() {
                        "—"
                    } else {
                        seat.format_label.as_str()
                    }),
                    tf(fonts, s.stat_sz),
                    TextColor(palette::MUTED.with_alpha(0.75)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
        })
        .id()
}

#[allow(clippy::too_many_arguments)]
fn spawn_icon_record_row(
    parent: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    seat_idx: usize,
    visible: bool,
    stats: SeasonStats,
    row_field: SlotField,
    wins_field: SlotField,
    losses_field: SlotField,
    draws_field: SlotField,
    rate_field: SlotField,
    font_sz: f32,
    icon_sz: f32,
    gap: f32,
    lang: Lang,
) {
    let (w_txt, l_txt, d_txt, r_txt) = format_stat_values(stats, lang);
    let items = [
        (glyph::TROPHY, WIN_INK, wins_field, w_txt),
        (glyph::SKULL, LOSS_INK, losses_field, l_txt),
        (glyph::SHIELD, DRAW_INK, draws_field, d_txt),
        (glyph::BULLSEYE, RATE_INK, rate_field, r_txt),
    ];

    parent
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: row_field,
            },
            Node {
                display: if visible {
                    Display::Flex
                } else {
                    Display::None
                },
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(gap),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|strip| {
            for (icon, tint, field, value) in items {
                strip
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(3.5),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|cell| {
                        cell.spawn((
                            Text::new(icon.to_string()),
                            icon_tf(fonts, icon_sz),
                            TextColor(tint),
                            Pickable::IGNORE,
                        ));
                        cell.spawn((
                            SeatSlot {
                                seat: seat_idx,
                                field,
                            },
                            Text::new(value),
                            tf(fonts, font_sz),
                            TextColor(palette::INK.with_alpha(0.86)),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ));
                    });
            }
        });
}

/// Richly ornamented double-stepped filigree separator + riveted gilded
/// suspension clasps at the top of the Hanging Deck Sub-Plate.
#[allow(clippy::too_many_lines)]
fn spawn_ornate_separator(
    commands: &mut Commands,
    seat_idx: usize,
    accent: Color,
    gem: Color,
    s: PlateScale,
) -> Entity {
    let diamond_rot = UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4));
    let pip_sz = (s.gem_sz * 0.46).max(3.0);

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(s.sep_h),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(18.0)),
                column_gap: Val::Px(7.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            // Left & right sculpted brass suspension clasps hooking onto the Player Plate rim.
            for is_left in [true, false] {
                let clasp_h = (s.sep_h * 0.78).clamp(5.0, 10.0);
                let mut clasp_node = Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    width: Val::Px(4.5),
                    height: Val::Px(clasp_h),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::FlexEnd,
                    padding: UiRect::bottom(Val::Px(1.5)),
                    border: UiRect {
                        left: Val::Px(0.8),
                        right: Val::Px(0.8),
                        bottom: Val::Px(0.8),
                        top: Val::Px(0.0),
                    },
                    border_radius: BorderRadius {
                        top_left: Val::Px(0.0).into(),
                        top_right: Val::Px(0.0).into(),
                        bottom_left: Val::Px(2.5).into(),
                        bottom_right: Val::Px(2.5).into(),
                    },
                    ..default()
                };
                if is_left {
                    clasp_node.left = Val::Px(9.0);
                } else {
                    clasp_node.right = Val::Px(9.0);
                }
                bar.spawn((
                    clasp_node,
                    BackgroundColor(Color::srgba(0.16, 0.14, 0.12, 0.96)),
                    BorderColor::all(GOLD_ACCENT.with_alpha(0.85)),
                    Pickable::IGNORE,
                ))
                .with_children(|pin| {
                    pin.spawn((
                        Node {
                            width: Val::Px(2.0),
                            height: Val::Px(2.0),
                            border_radius: BorderRadius::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(GOLD_ACCENT),
                        Pickable::IGNORE,
                    ));
                });
            }

            spawn_filigree_wing(bar, seat_idx, accent, pip_sz, diamond_rot, true);

            // Central sculpted diamond jewel flourish with double filigree halo.
            bar.spawn((
                Node {
                    width: Val::Px(s.gem_sz + 3.0),
                    height: Val::Px(s.gem_sz + 3.0),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|center| {
                // Soft outer jewel halo diamond
                center.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(s.gem_sz + 4.0),
                        height: Val::Px(s.gem_sz + 4.0),
                        border: UiRect::all(Val::Px(0.8)),
                        ..default()
                    },
                    BackgroundColor(gem.with_alpha(0.14)),
                    BorderColor::all(accent.with_alpha(0.45)),
                    diamond_rot,
                    Pickable::IGNORE,
                ));
                // Sculpted golden bezel + luminous tier gem core
                center
                    .spawn((
                        Node {
                            width: Val::Px(s.gem_sz),
                            height: Val::Px(s.gem_sz),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.2)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.06, 0.12, 0.98)),
                        BorderColor::all(GOLD_ACCENT.with_alpha(0.94)),
                        diamond_rot,
                        Pickable::IGNORE,
                    ))
                    .with_children(|bezel| {
                        bezel.spawn((
                            SeatSlot {
                                seat: seat_idx,
                                field: SlotField::SeparatorGem,
                            },
                            Node {
                                width: Val::Px((s.gem_sz * 0.50).max(2.5)),
                                height: Val::Px((s.gem_sz * 0.50).max(2.5)),
                                ..default()
                            },
                            BackgroundColor(gem),
                            Pickable::IGNORE,
                        ));
                    });
            });

            spawn_filigree_wing(bar, seat_idx, accent, pip_sz, diamond_rot, false);
        })
        .id()
}

fn spawn_filigree_wing(
    bar: &mut ChildSpawnerCommands,
    seat_idx: usize,
    accent: Color,
    pip_sz: f32,
    diamond_rot: UiTransform,
    left_side: bool,
) {
    bar.spawn((
        Node {
            flex_grow: 1.0,
            height: Val::Px(5.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(5.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|wing| {
        let outer = (
            SeatSlot {
                seat: seat_idx,
                field: SlotField::SeparatorRule,
            },
            Node {
                flex_grow: 1.0,
                height: Val::Px(1.0),
                ..default()
            },
            BackgroundColor(accent.with_alpha(0.46)),
            Pickable::IGNORE,
        );
        let pip = (
            Node {
                width: Val::Px(pip_sz),
                height: Val::Px(pip_sz),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(GOLD_ACCENT.with_alpha(0.84)),
            diamond_rot,
            Pickable::IGNORE,
        );
        let mid_bar = (
            Node {
                width: Val::Px(18.0),
                height: Val::Px(1.6),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(GOLD_ACCENT.with_alpha(0.72)),
            Pickable::IGNORE,
        );
        let inner_dot = (
            Node {
                width: Val::Px((pip_sz * 0.65).max(2.0)),
                height: Val::Px((pip_sz * 0.65).max(2.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(accent.with_alpha(0.92)),
            diamond_rot,
            Pickable::IGNORE,
        );
        if left_side {
            wing.spawn(outer);
            wing.spawn(pip);
            wing.spawn(mid_bar);
            wing.spawn(inner_dot);
        } else {
            wing.spawn(inner_dot);
            wing.spawn(mid_bar);
            wing.spawn(pip);
            wing.spawn(outer);
        }
    });
}

/// Content row inside the Hanging Deck Sub-Plate:
/// Left: Framed Deck Picture / ornamental private card-back crest (`deck_art_w × deck_h`)
/// Center: Deck Name + Current-Season Deck Rank/Elo + Current-Season Record (`deck_h`)
/// Right: Borderless Shadow-Glow Deck Rank Badge (`deck_h × deck_h`)
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn spawn_deck_content_row(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    deck_acc: Color,
    s: PlateScale,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect {
                    left: Val::Px(s.deck_pad_x),
                    right: Val::Px(s.deck_pad_x),
                    top: Val::Px(s.deck_pad_top),
                    bottom: Val::Px(s.deck_pad_bot),
                },
                column_gap: Val::Px(s.deck_col_gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    let art_box = spawn_deck_picture_slot(
        commands, fonts, seat_idx, seat, deck_acc, s, deck_art, images,
    );

    let has_deck_elo = !seat.deck_elo.is_empty();
    let has_deck_stats = seat.deck_stats.is_some_and(|st| st.games > 0);
    let d_stats = seat.deck_stats.unwrap_or_default();

    let center_col = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::Px(0.0),
                height: Val::Px(s.deck_h),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|col| {
            // Row 1: Deck Name (explicit height matching deck_h invariant)
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.deck_row1_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|name_row| {
                name_row.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckName,
                    },
                    Text::new(seat.deck_name.clone()),
                    if seat.deck_private {
                        tf_italic(fonts, s.deck_name_sz)
                    } else {
                        tf_bold(fonts, s.deck_name_sz)
                    },
                    TextColor(if seat.deck_private {
                        palette::INK.with_alpha(0.72)
                    } else {
                        palette::INK
                    }),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });

            // Row 2: Deck Current-Season Rank + subtle Elo
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(s.deck_row2_h),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(5.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|rank_row| {
                rank_row.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckRank,
                    },
                    Text::new(deck_rank_display(seat)),
                    tf_bold(fonts, s.deck_rank_sz),
                    TextColor(deck_acc),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                rank_row.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckEloSep,
                    },
                    Node {
                        display: if has_deck_elo {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new("·"),
                    tf(fonts, s.deck_elo_sz),
                    TextColor(palette::MUTED.with_alpha(0.55)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
                rank_row.spawn((
                    SeatSlot {
                        seat: seat_idx,
                        field: SlotField::DeckElo,
                    },
                    Node {
                        display: if has_deck_elo {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        ..default()
                    },
                    Text::new(seat.deck_elo.clone()),
                    tf(fonts, s.deck_elo_sz),
                    TextColor(palette::INK.with_alpha(0.66)),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });

            // Optional Row 3: Deck Current-Season Record with icons (shown on WideFull, Full & Medium)
            if s.show_deck_row3 {
                col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(s.deck_row3_h),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|rec_row| {
                    spawn_icon_record_row(
                        rec_row,
                        fonts,
                        seat_idx,
                        has_deck_stats,
                        d_stats,
                        SlotField::DeckStatsRow,
                        SlotField::DeckWins,
                        SlotField::DeckLosses,
                        SlotField::DeckDraws,
                        SlotField::DeckRate,
                        s.deck_stat_sz,
                        s.deck_stat_icon_sz,
                        (s.stat_gap - 1.5).max(6.0),
                        lang,
                    );
                    rec_row.spawn((
                        SeatSlot {
                            seat: seat_idx,
                            field: SlotField::DeckSubtitle,
                        },
                        Node {
                            display: if has_deck_stats {
                                Display::None
                            } else {
                                Display::Flex
                            },
                            ..default()
                        },
                        Text::new(if seat.deck_subtitle.is_empty() {
                            seat.format_label.as_str()
                        } else {
                            seat.deck_subtitle.as_str()
                        }),
                        tf(fonts, s.deck_stat_sz),
                        TextColor(palette::MUTED.with_alpha(0.75)),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                    ));
                });
            }
        })
        .id();

    let deck_emblem = spawn_borderless_glow_emblem(
        commands,
        fonts,
        seat_idx,
        SlotField::DeckBadgeGlow,
        SlotField::DeckBadgeArt,
        SlotField::DeckBadgeFallback,
        #[cfg(not(target_arch = "wasm32"))]
        seat.deck_badge,
        glyph::LIBRARY,
        deck_acc,
        s.deck_h,
    );

    commands
        .entity(row)
        .add_children(&[art_box, center_col, deck_emblem]);
    row
}

/// Framed Deck Picture/Artwork slot on the left of the Hanging Deck Sub-Plate.
/// Shows featured/commander card artwork when available and loaded; always
/// layers a tasteful ornamental card-back / deck crest underneath for private
/// opponent decks or while artwork is decoding (zero blank frames).
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn spawn_deck_picture_slot(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    seat: &Seat,
    deck_acc: Color,
    s: PlateScale,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
) -> Entity {
    let resolved = resolved_deck_art(seat, deck_art, images);
    let crest_glyph = if seat.deck_private {
        glyph::LOCK
    } else {
        glyph::LIBRARY
    };
    let diamond_rot = UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4));

    let frame = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: SlotField::DeckArtFrame,
            },
            Node {
                width: Val::Px(s.deck_art_w),
                height: Val::Px(s.deck_h),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.2)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(CARD_BACK_BG),
            BorderColor::all(deck_acc.with_alpha(0.55)),
            Pickable::IGNORE,
        ))
        .id();

    // Ornamental card-back / deck crest underlay (always visible for private decks!).
    let crest = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(3.0),
                right: Val::Px(3.0),
                top: Val::Px(3.0),
                bottom: Val::Px(3.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(3.5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.065, 0.075, 0.135, 0.85)),
            BorderColor::all(GOLD_ACCENT.with_alpha(0.36)),
            Pickable::IGNORE,
        ))
        .with_children(|inner| {
            // Subtle inner diamond halo behind the lock/deck crest.
            let medallion_sz = (s.deck_h * 0.44).clamp(14.0, 24.0);
            inner.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(medallion_sz),
                    height: Val::Px(medallion_sz),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(deck_acc.with_alpha(0.10)),
                BorderColor::all(GOLD_ACCENT.with_alpha(0.34)),
                diamond_rot,
                Pickable::IGNORE,
            ));
            inner.spawn((
                SeatSlot {
                    seat: seat_idx,
                    field: SlotField::DeckCrestIcon,
                },
                Text::new(crest_glyph.to_string()),
                icon_tf(fonts, (s.deck_h * 0.30).clamp(10.0, 16.0)),
                TextColor(GOLD_ACCENT.with_alpha(0.84)),
                Pickable::IGNORE,
            ));
        })
        .id();

    // Artwork overlay (shown seamlessly when featured deck art is available & decoded).
    let mut img_ent = commands.spawn((
        SeatSlot {
            seat: seat_idx,
            field: SlotField::DeckArtImage,
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        if resolved.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        ZIndex(1),
        Pickable::IGNORE,
    ));
    if let Some(handle) = resolved {
        img_ent.insert(ImageNode::new(handle));
    }
    let img_id = img_ent.id();

    commands.entity(frame).add_children(&[crest, img_id]);
    frame
}

/// Borderless seasonal Rank Emblem with zero background box/circle and a custom
/// animated WGSL/WESL silhouette-aware Shadow-Glow underlay (`shaders/rank_glow.wesl`),
/// sized to match the exact combined height of the adjacent text rows.
#[allow(clippy::too_many_arguments)]
fn spawn_borderless_glow_emblem(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat_idx: usize,
    glow_field: SlotField,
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

    // Completely transparent, borderless container reserving exact `size × size`.
    let holder = commands
        .spawn((
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // Animated silhouette-aware Shadow-Glow shader quad radiating softly past the emblem edges.
    #[cfg(not(target_arch = "wasm32"))]
    {
        let pad = (size * GLOW_PAD_RATIO).round();
        let glow_target = art.or_else(|| RankArt::badge("unranked", None, false, None));
        let mut glow_ent = commands.spawn((
            SeatSlot {
                seat: seat_idx,
                field: glow_field,
            },
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-pad),
                right: Val::Px(-pad),
                top: Val::Px(-pad),
                bottom: Val::Px(-pad),
                ..default()
            },
            if glow_target.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            ZIndex(0),
            Pickable::IGNORE,
        ));
        if let Some(target) = glow_target {
            glow_ent.insert(RankGlow(target));
        }
        let glow_id = glow_ent.id();
        commands.entity(holder).add_child(glow_id);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = glow_field;

    // Borderless fallback crest (only shown when no seasonal RankArt exists).
    let fallback = commands
        .spawn((
            SeatSlot {
                seat: seat_idx,
                field: fallback_field,
            },
            Text::new(fallback_glyph.to_string()),
            icon_tf(fonts, size * 0.44),
            TextColor(accent.with_alpha(0.62)),
            if has_art {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
            ZIndex(1),
            Pickable::IGNORE,
        ))
        .id();

    // Borderless seasonal RankArt painting (5% optical bleed compensates for the
    // ~5% transparent canvas margin around the painted crown & division clasp so
    // visible top/bottom ink aligns flush with the left Avatar/Deck Art & text rows).
    let art_pad = -(size * 0.05);
    let art_node = commands.spawn((
        SeatSlot {
            seat: seat_idx,
            field: art_field,
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(art_pad),
            right: Val::Px(art_pad),
            top: Val::Px(art_pad),
            bottom: Val::Px(art_pad),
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
    let art_entity = art_node.id();
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(art) = art {
        commands.entity(art_entity).insert(art);
    }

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
                        .insert(UiTransform::from_scale(Vec2::splat(frame.portrait_scale())));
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

    fn test_seats(count: usize, teams: bool) -> Vec<Seat> {
        (0..count)
            .map(|i| {
                let team = teams.then_some(u8::from(i >= count / 2));
                seat(
                    &format!("Player{i}#100{i}"),
                    i == 0,
                    false,
                    team,
                    None,
                    Lang::De,
                )
            })
            .collect()
    }

    fn rects_overlap(a: SeatPlacement, b: SeatPlacement) -> bool {
        let eps = 0.5;
        a.left < b.left + b.width - eps
            && a.left + a.width > b.left + eps
            && a.top < b.top + b.height - eps
            && a.top + a.height > b.top + eps
    }

    fn rect_hits_circle(r: SeatPlacement, cx: f32, cy: f32, radius: f32) -> bool {
        let closest_x = cx.clamp(r.left, r.left + r.width);
        let closest_y = cy.clamp(r.top, r.top + r.height);
        let dx = closest_x - cx;
        let dy = closest_y - cy;
        dx * dx + dy * dy < radius * radius
    }

    #[test]
    fn avatar_three_rows_and_emblem_share_exact_combined_height() {
        for s in [
            PlateScale::wide_full(),
            PlateScale::full(),
            PlateScale::medium(),
            PlateScale::compact(),
        ] {
            let combined = s.row1_h + s.row2_h + s.row3_h + 2.0 * s.row_gap;
            assert!(
                (combined - s.header_h).abs() < 0.01,
                "3 text rows ({combined}) must match Avatar & Emblem height ({})",
                s.header_h
            );
            let deck_combined = s.deck_rows_height();
            assert!(
                (deck_combined - s.deck_h).abs() < 0.01,
                "deck text rows ({deck_combined}) must match Deck Art & Emblem height ({})",
                s.deck_h
            );
            // Guarantee generous >= 1.32x line-height ratio on every row so Bevy
            // CosmicText ascenders/descenders and FontAwesome icons never clip.
            assert!(s.row1_h >= s.name_sz * 1.32, "row1 clip risk: {s:?}");
            assert!(s.row2_h >= s.rank_sz * 1.32, "row2 clip risk: {s:?}");
            assert!(s.row3_h >= s.stat_sz * 1.32, "row3 clip risk: {s:?}");
            assert!(
                s.deck_row1_h >= s.deck_name_sz * 1.32,
                "deck_row1 clip risk: {s:?}"
            );
            assert!(
                s.deck_row2_h >= s.deck_rank_sz * 1.32,
                "deck_row2 clip risk: {s:?}"
            );
            if s.show_deck_row3 {
                assert!(
                    s.deck_row3_h >= s.deck_stat_sz * 1.32,
                    "deck_row3 clip risk: {s:?}"
                );
            }
            assert!(s.deck_inset >= 6.0 && s.deck_inset <= 14.0);
            assert!(
                s.deck_h >= 32.0,
                "compact deck height {} must prevent 2-line descender clipping",
                s.deck_h
            );
        }
    }

    #[test]
    fn versus_layout_clears_astrolabe_header_footer_and_outer_frame_across_desktop_resolutions() {
        let seats = test_seats(2, false);
        for (w, h) in [(1280.0_f32, 720.0_f32), (1440.0, 900.0), (1920.0, 1080.0)] {
            let plan = compute_layout(Vec2::new(w, h), &seats);
            assert_eq!(plan.mode, LayoutMode::Versus);
            assert_eq!(plan.placements.len(), 2);

            let cx = w * 0.5;
            let cy = h * 0.44;
            let astrolabe_r = h * 0.214; // outer ranked astrolabe ring
            for p in &plan.placements {
                assert!(
                    !rect_hits_circle(*p, cx, cy, astrolabe_r + 6.0),
                    "{w}x{h}: versus plate overlaps central astrolabe: {p:?}"
                );
                assert!(
                    p.left >= plan.gold_inner_x + 18.0,
                    "{w}x{h}: left margin too close to gold border ({} vs {})",
                    p.left,
                    plan.gold_inner_x
                );
                assert!(
                    p.left + p.width <= w - plan.gold_inner_x - 18.0,
                    "{w}x{h}: right edge too close to gold border"
                );
                assert!(
                    p.top >= plan.safe_top && p.top + p.height <= plan.safe_bottom,
                    "{w}x{h}: vertical overflow ({p:?} vs {}..{})",
                    plan.safe_top,
                    plan.safe_bottom
                );
            }
            let vs_top = plan.vs_top_px.expect("VS crest in 1v1");
            assert!(vs_top >= h * 0.675 + 10.0);
            assert!(vs_top + 26.0 <= plan.safe_bottom + 2.0);
        }
    }

    #[test]
    fn orbital_ffa_and_team_layouts_clear_astrolabe_and_never_overlap_for_3_to_8_players() {
        for (w, h) in [(1280.0_f32, 720.0_f32), (1440.0, 900.0), (1920.0, 1080.0)] {
            let cx = w * 0.5;
            let cy = h * 0.44;
            let astrolabe_r = h * 0.214;

            for count in 3..=8 {
                for teams in [false, true] {
                    if teams && count % 2 != 0 {
                        continue;
                    }
                    let seats = test_seats(count, teams);
                    let plan = compute_layout(Vec2::new(w, h), &seats);
                    assert_eq!(
                        plan.mode,
                        if teams {
                            LayoutMode::TwoTeams
                        } else {
                            LayoutMode::OrbitalFfa
                        }
                    );
                    assert_eq!(plan.placements.len(), count);
                    for (i, a) in plan.placements.iter().enumerate() {
                        assert!(
                            !rect_hits_circle(*a, cx, cy, astrolabe_r + 6.0),
                            "{count}P (teams={teams}) @ {w}x{h}: seat {i} overlaps astrolabe: {a:?}"
                        );
                        assert!(
                            a.left >= plan.gold_inner_x + 10.0
                                && a.left + a.width <= w - plan.gold_inner_x - 10.0,
                            "{count}P (teams={teams}) @ {w}x{h}: seat {i} encroaches outer gold frame: {a:?}"
                        );
                        assert!(
                            a.top >= plan.safe_top - 1.0
                                && a.top + a.height <= plan.safe_bottom + 2.0,
                            "{count}P (teams={teams}) @ {w}x{h}: seat {i} overflows vertical band: {a:?} ({}..{})",
                            plan.safe_top,
                            plan.safe_bottom
                        );
                        for (j, b) in plan.placements.iter().enumerate().skip(i + 1) {
                            assert!(
                                !rects_overlap(*a, *b),
                                "{count}P (teams={teams}) @ {w}x{h}: seats {i} and {j} overlap: {a:?} vs {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn enriching_seat_stats_and_deck_updates_in_place_without_rebuilding_cards_and_omits_forbidden_tags()
     {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(UiFonts::default())
            .insert_resource(Journey {
                destination: Destination::Table,
                ..default()
            });
        let fonts = app.world().resource::<UiFonts>().clone();
        let root = app.world_mut().spawn((Lineup, Node::default())).id();
        let mut initial = vec![
            seat("Viktor#4201", true, false, None, None, Lang::De),
            seat("Klara#8819", false, false, None, None, Lang::De),
        ];
        let plan = compute_layout(Vec2::new(1440.0, 900.0), &initial);
        let deck_art = HashMap::new();
        let mut commands = app.world_mut().commands();
        draw_layout(
            &mut commands,
            root,
            &fonts,
            &initial,
            &plan,
            &deck_art,
            None,
            Lang::De,
        );
        app.world_mut().flush();

        // Verify none of the forbidden tags ("Spieler", "Bereit", "Am Tisch") appear anywhere!
        let all_texts: Vec<String> = app
            .world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|t| t.0.clone())
            .collect();
        for forbidden in ["Spieler", "Bereit", "Am Tisch"] {
            assert!(
                !all_texts.iter().any(|t| t.contains(forbidden)),
                "forbidden tag {forbidden:?} found in rendered plate texts: {all_texts:?}"
            );
        }

        let original_cards: Vec<Entity> = app
            .world_mut()
            .query::<(Entity, &SeatSlot)>()
            .iter(app.world())
            .filter(|(_, s)| s.field == SlotField::CardFrame)
            .map(|(e, _)| e)
            .collect();
        assert_eq!(original_cards.len(), 2);

        // Simulate async stats, rank, Elo, and deck arrival updating strictly in place:
        initial[0].player_rank = "Diamant II".into();
        initial[0].player_elo = "1942 Elo".into();
        initial[0].season_stats = Some(SeasonStats {
            games: 48,
            wins: 31,
            losses: 16,
            draws: 1,
        });
        initial[0].deck_name = "Azorius Tempo Control".into();
        initial[0].deck_rank = "Platin I".into();
        initial[0].deck_elo = "1875 Elo".into();

        let mut system_state = bevy::ecs::system::SystemState::<(
            Commands,
            Query<SlotRow<'_>, SlotFilter>,
        )>::new(app.world_mut());
        {
            let (mut cmds, mut q) = system_state.get_mut(app.world_mut()).expect("slot query");
            apply_slot_updates(&mut cmds, &mut q, &initial, &deck_art, None, Lang::De);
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

        let wins_text: String = app
            .world_mut()
            .query::<(&SeatSlot, &Text)>()
            .iter(app.world())
            .find(|(s, _)| s.seat == 0 && s.field == SlotField::SeasonWins)
            .map(|(_, t)| t.0.clone())
            .unwrap();
        assert_eq!(wins_text, "31 S");

        let rate_text: String = app
            .world_mut()
            .query::<(&SeatSlot, &Text)>()
            .iter(app.world())
            .find(|(s, _)| s.seat == 0 && s.field == SlotField::SeasonRate)
            .map(|(_, t)| t.0.clone())
            .unwrap();
        assert_eq!(rate_text, "65%");
    }
}
