//! The open sheet kept off the creatures a combat question asks about.
//!
//! The sheet grows upward out of the shelf over the middle of the window,
//! which is where the local seat's own battlefield is drawn. A combat
//! declaration is answered on that battlefield, card by card, so a sheet
//! standing over one of the creatures it asks about took the click meant
//! for the card (QA 06.12.2026, #13: Questing Beast stood under the open
//! attack sheet once Archangel Avacyn was picked, and only folding the
//! sheet with `X` reached it).
//!
//! The sheet slides sideways instead, by the drawer root's own `left` and
//! `right` offsets: [`super::sync_drawer`] owns the root's padding (the slide
//! over the question and the stack panel's clearance) and
//! [`super::zoom_the_drawer`] the panel's `UiTransform`, so neither is
//! written twice. The slide moves the whole content box, so the sheet keeps
//! its width and wraps no differently wherever it stands.

use super::{DrawerRoot, DrawerZoom, Duel, EDGE, SheetPill};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};

/// The air left between the sheet and a creature it slides beside.
const AIR: f32 = 8.0;

/// The drawer's panels as laid out, and whether each is on its way out.
type Panels<'w, 's> = Query<
    'w,
    's,
    (
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static DrawerZoom,
    ),
>;

/// Slides the drawer sideways so the open sheet leaves every creature the
/// standing combat question can take uncovered; back to the middle once no
/// such question stands, once the sheet that asked it has gone.
///
/// It reads the panel's own laid-out box, a frame old as every placer's is
/// (`hud::sheet::place_ability_sheet` says why), and the cards where they
/// rest. When no place along the shelf clears every creature, it takes the
/// one covering the fewest, nearest where the sheet stands: folding the
/// sheet stays the way to reach the rest.
#[allow(clippy::needless_pass_by_value)] // a system's parameters
pub fn keep_the_asked_clear(
    duel: Res<Duel>,
    shown: Res<crate::table::ShownRig>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    cards: Query<(&crate::table::CardVisual, &crate::table::CardRest)>,
    panels: Panels,
    pills: Query<(), With<SheetPill>>,
    mut root: Query<&mut Node, With<DrawerRoot>>,
) {
    let Ok(mut node) = root.single_mut() else {
        return;
    };
    let current = match node.left {
        Val::Px(x) => x,
        _ => 0.0,
    };
    let next = windows.single().ok().map_or(0.0, |window| {
        let space = crate::hud::scale::space(window, ui.as_deref());
        let asked = duel
            .interaction
            .as_ref()
            .filter(|i| i.is_combat())
            .zip(duel.view.as_ref());
        let phone = baylee_client_core::tableview::TableFrame::of(space.x, space.y)
            == baylee_client_core::tableview::TableFrame::Phone;
        let panel = panels.iter().find(|(_, _, zoom)| !zoom.closing);
        // A sheet on its way out leaves from where it stood rather than
        // jumping to the middle as it shrinks; a pill stands at the edge.
        let leaving =
            panel.is_none() && pills.is_empty() && panels.iter().any(|(_, _, zoom)| zoom.closing);
        let (Some((i, view)), Some((computed, at, _)), Some(rig), false) =
            (asked, panel, shown.rig(), phone)
        else {
            // No question, or only its pill at the window's edge.
            return if leaving { current } else { 0.0 };
        };
        let size = computed.size() * computed.inverse_scale_factor;
        if size.x <= 0.0 {
            // Not laid out yet: where it stands is all there is to go on.
            return current;
        }
        let bottom = space.y - (crate::hud::HAND_ZONE_H - 1.0);
        let centre = at.translation.x * computed.inverse_scale_factor - current;
        let sheet = Rect::new(
            centre - size.x / 2.0,
            bottom - size.y,
            centre + size.x / 2.0,
            bottom,
        );
        let lens = crate::table::Lens::new(rig, space);
        let asked: Vec<Rect> = cards
            .iter()
            .filter(|(visual, _)| {
                i.is_selectable(visual.object)
                    && view.battlefield.iter().any(|o| o.id == visual.object)
            })
            .filter_map(|(_, rest)| crate::table::card_box(&lens, &rest.0))
            .map(|(mid, size)| Rect::from_center_size(mid, size))
            .collect();
        let right = EDGE.max(crate::hud::stack::stack_clearance(&duel, space));
        slide(sheet, &asked, (EDGE, space.x - right), current)
    });
    if (next - current).abs() > 0.5 {
        node.left = Val::Px(next);
        node.right = Val::Px(-next);
    }
}

/// How far to slide `sheet` along the shelf, between `lo` and `hi`, so it
/// covers as few of `cards` as it can: none where there is room, and then
/// as little a way from where it stands (`current`) as there is.
///
/// Only the cards beside the sheet's own height count; a sheet wider than
/// the room it may stand in stays where it is.
pub(super) fn slide(sheet: Rect, cards: &[Rect], (lo, hi): (f32, f32), current: f32) -> f32 {
    let beside: Vec<Rect> = cards
        .iter()
        .filter(|card| card.min.y < sheet.max.y && card.max.y > sheet.min.y)
        .copied()
        .collect();
    let fits = |dx: f32| sheet.min.x + dx >= lo - 0.5 && sheet.max.x + dx <= hi + 0.5;
    let covered = |dx: f32| {
        beside
            .iter()
            .filter(|card| card.min.x < sheet.max.x + dx && card.max.x > sheet.min.x + dx)
            .count()
    };
    if fits(current) && covered(current) == 0 {
        return current;
    }
    let mut tries = vec![0.0, current, lo - sheet.min.x, hi - sheet.max.x];
    for card in &beside {
        tries.push(card.min.x - AIR - sheet.max.x);
        tries.push(card.max.x + AIR - sheet.min.x);
    }
    tries
        .into_iter()
        .filter(|dx| fits(*dx))
        .min_by(|a, b| {
            covered(*a)
                .cmp(&covered(*b))
                .then((a - current).abs().total_cmp(&(b - current).abs()))
        })
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests;
