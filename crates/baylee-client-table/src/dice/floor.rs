//! What lies on the table where a throw might.

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{spot::Floor, stage::Seen};
use crate::{
    Duel,
    hud::{self, seatbar::attached::Panel},
    table::{self, CardRest, PileVisual},
    ui_button::UiButton,
};

/// Between a throw and whatever it keeps clear of, in the HUD's own units.
const AIR: f32 = 3.0;

type Pile = (With<PileVisual>, Without<CardRest>);
type Solid = Or<(
    With<UiButton>,
    With<hud::TrayPanel>,
    With<hud::StackPanel>,
    With<hud::PlayersStrip>,
    With<hud::PreviewBounds>,
)>;

/// Everything a throw keeps clear of. Read once a throw, as it starts.
#[derive(SystemParam)]
pub(super) struct Things<'w, 's> {
    cards: Query<'w, 's, (&'static CardRest, &'static InheritedVisibility)>,
    piles: Query<'w, 's, (&'static Transform, &'static InheritedVisibility), Pile>,
    plates: Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static InheritedVisibility,
        ),
        Solid,
    >,
}

fn round(points: &[Vec2]) -> Rect {
    let least = points.iter().copied().fold(Vec2::MAX, Vec2::min);
    let most = points.iter().copied().fold(Vec2::MIN, Vec2::max);
    Rect::from_corners(least, most)
}

impl Things<'_, '_> {
    /// Whether a card lies under `covers` as the table is seen now.
    pub(super) fn card_under(&self, lens: &table::Lens, covers: Rect) -> bool {
        self.cards.iter().any(|(rest, visible)| {
            visible.get()
                && table::card_box(lens, &rest.0).is_some_and(|(middle, size)| {
                    !covers
                        .intersect(Rect::from_center_size(middle, size))
                        .is_empty()
                })
        })
    }

    pub(super) fn floor(&self, duel: &Duel, seen: &Seen) -> Floor {
        let edge = if seen.size.y < 500.0 { 6.0 } else { 12.0 };
        let mut floor = Floor {
            free: Rect::new(
                edge,
                edge,
                seen.size.x - edge,
                (seen.hand - AIR).max(edge * 2.0),
            ),
            ..default()
        };
        for (panel, quad) in &seen.panels {
            let rect = round(quad).inflate(AIR);
            match panel {
                Panel::Phases => floor.tracks.push(rect),
                Panel::Identity | Panel::Turn | Panel::Emblems { .. } => floor.closed.push(rect),
            }
        }
        // A step of a phase track is a button of its own.
        let (tracks, closed) = (&floor.tracks, &mut floor.closed);
        let mut close = |rect: Rect| {
            if !tracks.iter().any(|track| track.contains(rect.center())) {
                closed.push(rect.inflate(AIR));
            }
        };
        let cards = self.cards.iter().map(|(rest, seen)| (&rest.0, seen));
        for (stands, visible) in cards.chain(self.piles.iter()) {
            if visible.get()
                && let Some((middle, size)) = table::card_box(&seen.lens, stands)
            {
                close(Rect::from_center_size(middle, size));
            }
        }
        for (node, stands, visible) in &self.plates {
            let size = node.size() * node.inverse_scale_factor;
            // What fills the window is a sheet over the table: the throw is
            // under it wherever it lies.
            if visible.get() && size.min_element() > 0.0 && size.y < seen.size.y * 0.8 {
                let middle = stands.translation * node.inverse_scale_factor;
                close(Rect::from_center_size(middle, size));
            }
        }
        for corner in hud::hud_corners(seen.size) {
            close(corner);
        }
        let Some(layout) = &duel.layout else {
            return floor;
        };
        floor.table = table::felt(layout).and_then(|felt| seen.lens.corners(felt));
        let reach = table::DIAL_R * baylee_client_core::dial::scale_for(layout);
        let dial = [
            Vec2::new(-reach, -reach),
            Vec2::new(reach, -reach),
            Vec2::new(reach, reach),
            Vec2::new(-reach, reach),
        ];
        floor.dial = seen
            .lens
            .corners(dial)
            .map(|dial| round(&dial).inflate(AIR));
        for slot in layout.on_felt() {
            let (sin, cos) = slot.facing.sin_cos();
            let corners = |centre: Vec2, half: Vec2| {
                let at = |x: f32, y: f32| {
                    let own = half * Vec2::new(x, y);
                    centre
                        + Vec2::new(
                            cos.mul_add(own.x, sin * own.y),
                            (-sin).mul_add(own.x, cos * own.y),
                        )
                };
                seen.lens
                    .corners([at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)])
            };
            if let Some(board) = corners(slot.footprint_center(), slot.footprint()) {
                floor.boards.push((slot.player, round(&board)));
            }
            let margin = baylee_client_core::tabletop::MAT_MARGIN * slot.scale;
            if let Some(mat) = corners(slot.center, slot.half_extent + Vec2::splat(margin)) {
                floor.mats.push(mat);
            }
        }
        floor
    }
}
