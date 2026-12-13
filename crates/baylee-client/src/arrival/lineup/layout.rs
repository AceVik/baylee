#[allow(clippy::wildcard_imports)]
use super::*;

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
pub(super) struct PlateScale {
    pub(super) pad_x: f32,
    pub(super) pad_y: f32,
    pub(super) col_gap: f32,
    pub(super) top_bar_h: f32,
    pub(super) border_w: f32,
    pub(super) row1_h: f32,
    pub(super) row2_h: f32,
    pub(super) row3_h: f32,
    pub(super) row_gap: f32,
    pub(super) header_h: f32,
    pub(super) sep_h: f32,
    pub(super) gem_sz: f32,
    pub(super) deck_inset: f32,
    pub(super) deck_pad_x: f32,
    pub(super) deck_pad_top: f32,
    pub(super) deck_pad_bot: f32,
    pub(super) deck_col_gap: f32,
    pub(super) deck_row1_h: f32,
    pub(super) deck_row2_h: f32,
    pub(super) deck_row3_h: f32,
    pub(super) deck_row_gap: f32,
    pub(super) deck_h: f32,
    pub(super) deck_art_w: f32,
    pub(super) show_deck_row3: bool,
    pub(super) name_sz: f32,
    pub(super) name_icon_sz: f32,
    pub(super) rank_sz: f32,
    pub(super) elo_sz: f32,
    pub(super) stat_sz: f32,
    pub(super) stat_icon_sz: f32,
    pub(super) stat_gap: f32,
    pub(super) deck_name_sz: f32,
    pub(super) deck_rank_sz: f32,
    pub(super) deck_elo_sz: f32,
    pub(super) deck_stat_sz: f32,
    pub(super) deck_stat_icon_sz: f32,
}

impl PlateScale {
    pub(super) fn wide_full() -> Self {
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

    pub(super) fn full() -> Self {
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

    pub(super) fn medium() -> Self {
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

    pub(super) fn compact() -> Self {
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
    pub(super) fn deck_rows_height(self) -> f32 {
        if self.show_deck_row3 {
            self.deck_row1_h + self.deck_row2_h + self.deck_row3_h + 2.0 * self.deck_row_gap
        } else {
            self.deck_row1_h + self.deck_row2_h + self.deck_row_gap
        }
    }

    pub(super) fn for_slot(slot_h: f32, canvas_w: f32) -> Self {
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

    pub(super) fn player_plate_height(self) -> f32 {
        (self.top_bar_h + self.pad_y * 2.0 + self.header_h + self.border_w * 2.0).ceil()
    }

    pub(super) fn deck_plate_height(self) -> f32 {
        (self.sep_h + self.deck_pad_top + self.deck_h + self.deck_pad_bot + self.border_w).ceil()
    }

    pub(super) fn total_height(self) -> f32 {
        self.player_plate_height() + self.deck_plate_height()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SeatPlacement {
    pub(super) seat_idx: usize,
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TeamWingHeader {
    pub(super) team_number: u8,
    pub(super) ally: bool,
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) rail_left: f32,
    pub(super) rail_top: f32,
    pub(super) rail_height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct LayoutPlan {
    pub(super) mode: LayoutMode,
    pub(super) scale: PlateScale,
    pub(super) placements: Vec<SeatPlacement>,
    pub(super) team_headers: Vec<TeamWingHeader>,
    pub(super) vs_top_px: Option<f32>,
    pub(super) safe_top: f32,
    pub(super) safe_bottom: f32,
    pub(super) gold_inner_x: f32,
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
pub(super) fn compute_layout(canvas: Vec2, seats: &[Seat]) -> LayoutPlan {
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
