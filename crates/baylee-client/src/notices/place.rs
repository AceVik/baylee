//! Where the lobby's lane of notices keeps clear: of the update card in the
//! same corner, of the `About` pill under it and of a sheet's foot.

use super::Notices;
use crate::shellkit::{px_fixed, surfaces};
use bevy::prelude::*;

/// The lane's root.
#[derive(Component)]
pub(crate) struct ToastLane;

/// Where a desktop lane rests in the bottom-right corner with nothing under
/// it: `edge` from the window's right, clear of the bottom-right `About` pill
/// (one `gap` above it), its toasts `gap` apart.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct LaneRest {
    pub(crate) edge: f32,
    pub(crate) gap: f32,
}

impl LaneRest {
    /// The lane's `right` and `bottom` clear of the footer pill and an update
    /// card alone.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn place(self, card: Option<(f32, f32)>) -> (Val, Val) {
        self.place_above(card, None)
    }

    /// The lane's `right` and `bottom`. The bottom-right `About` pill sits at
    /// `FOOTER_BOTTOM` with height `FOOTER_PILL_H`, the update card holds the
    /// same corner (`update::card`), and a modal dialog's footer (`ModalFoot`,
    /// such as the terms sheet's Accept button) spans the lower band: the lane
    /// rests one gap above whichever of them stands highest.
    pub(crate) fn place_above(
        self,
        card: Option<(f32, f32)>,
        modal_foot: Option<f32>,
    ) -> (Val, Val) {
        let footer_clear = crate::lobby::front::door::FOOTER_BOTTOM
            + crate::lobby::front::door::FOOTER_PILL_H
            + self.gap;
        let (right, mut bottom) = match card {
            Some((right, top)) => (right, (top + self.gap).max(footer_clear)),
            None => (self.edge, self.edge.max(footer_clear)),
        };
        if let Some(foot_top) = modal_foot {
            bottom = bottom.max(foot_top + self.gap);
        }
        (px_fixed(right), px_fixed(bottom))
    }
}

/// Active modal scrims and feet, disjoint from `ToastLane` and `UpdateToast`.
pub(crate) type ModalStateQuery<'w, 's> = (
    Query<'w, 's, (Entity, Option<&'static ComputedNode>), With<surfaces::ModalScrim>>,
    Query<
        'w,
        's,
        (Entity, &'static ComputedNode, &'static UiGlobalTransform),
        With<surfaces::ModalFoot>,
    >,
    Query<'w, 's, &'static ChildOf>,
    Query<'w, 's, &'static Visibility, Without<ToastLane>>,
    Query<'w, 's, &'static Node, (Without<ToastLane>, Without<crate::update::UpdateToast>)>,
);

pub(super) fn ancestor_visible(
    mut cur: Entity,
    parents: &Query<&ChildOf>,
    vis: &Query<&Visibility, Without<ToastLane>>,
    nodes: &Query<&Node, (Without<ToastLane>, Without<crate::update::UpdateToast>)>,
) -> bool {
    loop {
        if matches!(vis.get(cur), Ok(Visibility::Hidden)) {
            return false;
        }
        if nodes.get(cur).is_ok_and(|n| n.display == Display::None) {
            return false;
        }
        let Ok(parent) = parents.get(cur) else {
            return true;
        };
        cur = parent.parent();
    }
}

/// Asks whether a sheet is up, also one spawned earlier in the same frame,
/// whose inherited visibility is not worked out yet.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct ModalProbe<'w, 's> {
    scrims: Query<'w, 's, Entity, With<surfaces::ModalScrim>>,
    parents: Query<'w, 's, &'static ChildOf>,
    vis: Query<'w, 's, &'static Visibility, Without<ToastLane>>,
    nodes: Query<'w, 's, &'static Node, (Without<ToastLane>, Without<crate::update::UpdateToast>)>,
}

impl ModalProbe<'_, '_> {
    pub(crate) fn up(&self) -> bool {
        self.scrims
            .iter()
            .any(|scrim| ancestor_visible(scrim, &self.parents, &self.vis, &self.nodes))
    }
}

/// Whether a visible [`surfaces::ModalScrim`] stands, and if its modal foot has
/// been laid out, how far that foot's top edge stands above the viewport's
/// bottom (in UI units).
pub(crate) fn modal_state(
    (scrims, feet, parents, vis, nodes): &ModalStateQuery<'_, '_>,
) -> (bool, Option<f32>) {
    let modal_up = scrims
        .iter()
        .any(|(scrim, _)| ancestor_visible(scrim, parents, vis, nodes));
    if !modal_up {
        return (false, None);
    }
    let mut foot_top: Option<f32> = None;
    for (foot, foot_cn, foot_gt) in feet {
        if foot_cn.size().y <= 0.0 || !ancestor_visible(foot, parents, vis, nodes) {
            continue;
        }
        let mut cur = parents.get(foot).ok().map(ChildOf::parent);
        let scrim_cn = loop {
            let Some(e) = cur else {
                break None;
            };
            if let Ok((_, Some(cn))) = scrims.get(e)
                && ancestor_visible(e, parents, vis, nodes)
            {
                break Some(cn);
            }
            cur = parents.get(e).ok().map(ChildOf::parent);
        };
        let Some(scrim_cn) = scrim_cn.filter(|cn| cn.size().y > 0.0) else {
            continue;
        };
        let inv = foot_cn.inverse_scale_factor();
        let top_y = (foot_gt.translation.y - foot_cn.size().y * 0.5) * inv;
        let viewport_h = scrim_cn.size().y * scrim_cn.inverse_scale_factor();
        let above_bottom = (viewport_h - top_y).max(0.0);
        foot_top = Some(foot_top.map_or(above_bottom, |prev| prev.max(above_bottom)));
    }
    (true, foot_top)
}

/// The update card as the lane reads it.
pub(super) type UpdateCards<'w, 's> =
    Query<'w, 's, (&'static ComputedNode, &'static Node), With<crate::update::UpdateToast>>;

/// The lobby's update card: how far its right edge is from the window's and
/// its top from the window's bottom, in UI units. `None` at a table, where
/// the card stands top centre, and while it has not been laid out.
pub(super) fn update_card_corner(cards: &UpdateCards<'_, '_>) -> Option<(f32, f32)> {
    cards.iter().find_map(|(drawn, node)| {
        let (Val::Px(right), Val::Px(bottom)) = (node.right, node.bottom) else {
            return None;
        };
        let height = drawn.size().y * drawn.inverse_scale_factor();
        (height > 0.0).then_some((right, bottom + height))
    })
}

/// The lanes that stand on the update card or above a modal's foot, told apart
/// from the card, which is a `Node` as they are.
pub(super) type StandingLanes<'w, 's> = Query<
    'w,
    's,
    (
        &'static LaneRest,
        &'static mut Node,
        &'static mut Visibility,
        Option<&'static mut crate::social::drawer::LaneBase>,
    ),
    (With<ToastLane>, Without<crate::update::UpdateToast>),
>;

/// Keeps a standing lane clear of the update card and any active modal footer
/// as either comes, grows and goes. Compares before it writes.
pub(crate) fn stand_over_the_update_card(
    cards: UpdateCards,
    modals: ModalStateQuery,
    mut toasts: ResMut<Notices>,
    mut lanes: StandingLanes,
) {
    let (modal_up, measured_foot) = modal_state(&modals);
    let next_foot = if modal_up {
        measured_foot.or(toasts.last_modal_foot)
    } else {
        None
    };
    if toasts.last_modal_foot != next_foot {
        toasts.bypass_change_detection().last_modal_foot = next_foot;
    }
    if lanes.is_empty() {
        return;
    }
    let card = update_card_corner(&cards);
    for (rest, mut node, mut vis, base) in &mut lanes {
        let (right, bottom) = rest.place_above(card, next_foot);
        let moved = match base {
            Some(mut base) => {
                if base.right != right || base.bottom != bottom {
                    base.right = right;
                    base.bottom = bottom;
                    true
                } else {
                    false
                }
            }
            None => node.right != right || node.bottom != bottom,
        };
        if moved {
            node.right = right;
            node.bottom = bottom;
            if measured_foot.is_some() {
                vis.set_if_neq(Visibility::Hidden);
            }
        } else if !modal_up || measured_foot.is_some() || next_foot.is_none() {
            vis.set_if_neq(Visibility::Inherited);
        }
    }
}

/// Keep a visible stack (which can be dragged), question and dialog controls
/// usable even for urgent notices. All rectangles are in physical pixels.
fn free_corner(lane: Rect, bounds: Rect, obstacles: &[Rect]) -> Option<Vec2> {
    let fits = |offset: Vec2| {
        let shifted = Rect::from_center_size(lane.center() + offset, lane.size());
        bounds.contains(shifted.min)
            && bounds.contains(shifted.max)
            && !obstacles.iter().any(|o| !o.intersect(shifted).is_empty())
    };
    if fits(Vec2::ZERO) {
        return Some(Vec2::ZERO);
    }
    let xs = [0., bounds.min.x - lane.min.x, bounds.max.x - lane.max.x];
    let ys = [0., bounds.min.y - lane.min.y, bounds.max.y - lane.max.y];
    let x = xs.into_iter().chain(
        obstacles
            .iter()
            .flat_map(|o| [o.min.x - lane.max.x, o.max.x - lane.min.x]),
    );
    let y = ys.into_iter().chain(
        obstacles
            .iter()
            .flat_map(|o| [o.min.y - lane.max.y, o.max.y - lane.min.y]),
    );
    x.flat_map(|left| y.clone().map(move |top| Vec2::new(left, top)))
        .filter(|&delta| fits(delta))
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
}

type Obstacle = Or<(
    With<crate::hud::StackPanel>,
    With<crate::hud::PromptButton>,
    With<surfaces::ModalFoot>,
    With<crate::social::drawer::Drawer>,
)>;

type Floating = Or<(With<ToastLane>, With<super::bubble::SpeechBubble>)>;

pub(super) fn clear_controls(
    mut notices: ResMut<Notices>,
    windows: Query<&Window>,
    obstacles: Query<(Entity, &ComputedNode, &InheritedVisibility), Obstacle>,
    mut lanes: Query<(Entity, &ComputedNode, &mut Visibility, Has<ToastLane>), Floating>,
    mut positions: Query<&mut UiGlobalTransform>,
    children: Query<&Children>,
) {
    let state = notices.bypass_change_detection();
    let last_lane = state.obscured.take();
    let last_bubble = state.hidden_bubble.take();
    if lanes.is_empty() {
        return;
    }
    let Some(window) = windows.iter().next() else {
        return;
    };
    let mut occupied: Vec<_> = obstacles
        .iter()
        .filter(|(_, n, v)| v.get() && n.size().min_element() > 0.)
        .filter_map(|(e, n, _)| {
            Some(Rect::from_center_size(positions.get(e).ok()?.translation, n.size()).inflate(4.))
        })
        .collect();
    let table = state.place == super::Place::Table;
    for (root, node, mut visibility, is_lane) in &mut lanes {
        let (blocked, previous) = if is_lane {
            (&mut state.obscured, last_lane)
        } else {
            (&mut state.hidden_bubble, last_bubble)
        };
        let Ok(at) = positions.get(root) else {
            continue;
        };
        let lane = Rect::from_center_size(at.translation, node.size());
        let mut bounds = Rect::from_corners(Vec2::ZERO, window.physical_size().as_vec2());
        if table {
            bounds.max.y -= crate::hud::HAND_ZONE_H / node.inverse_scale_factor();
        }
        let Some(delta) = free_corner(lane, bounds, &occupied) else {
            *blocked = Some(root);
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        if previous == Some(root) {
            visibility.set_if_neq(Visibility::Inherited);
        }
        occupied.push(Rect::from_center_size(lane.center() + delta, lane.size()).inflate(4.));
        if delta == Vec2::ZERO {
            continue;
        }
        let by = UiGlobalTransform::from_xy(delta.x, delta.y);
        for child in std::iter::once(root).chain(children.iter_descendants(root)) {
            if let Ok(mut pos) = positions.get_mut(child) {
                *pos = by * *pos;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn around_the_stack_and_above_the_hand() {
        let bounds = Rect::new(0., 0., 844., 255.);
        let toast = Rect::new(282., 46., 562., 98.);
        let stack = Rect::new(410., 0., 844., 255.);
        let foot = Rect::new(0., 192., 844., 255.);
        assert_eq!(free_corner(toast, bounds, &[foot]), Some(Vec2::ZERO));
        assert_eq!(
            free_corner(toast, bounds, &[stack, foot]),
            Some(Vec2::new(-152., 0.))
        );
        assert_eq!(free_corner(toast, bounds, &[bounds]), None);
    }
}
