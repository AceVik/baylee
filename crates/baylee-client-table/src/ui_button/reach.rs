//! A finger's reach: a control may be drawn smaller than a finger is wide.
//! A finger that comes down beside it presses it all the same, as long as
//! nothing else that answers lies there. Between two neighbours the nearer
//! one has it, so two reaches never overlap.
use super::{OwnTouch, UiButton};
use crate::hud::HandCardVisual;
use bevy::ecs::message::MessageCursor;
use bevy::ecs::system::SystemParam;
use bevy::picking::PickingSystems;
use bevy::picking::backend::{HitData, PointerHits};
use bevy::picking::pointer::{PointerId, PointerLocation};
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, ComputedStackIndex, ComputedUiTargetCamera, UiGlobalTransform};

/// How many points of the window a finger's control takes across, however
/// small it is drawn.
pub const REACH: f32 = crate::shellkit::tokens::HIT;

/// What answers a press by a component of its own and is no [`UiButton`]: the
/// lobby's and the chat's controls. A finger beside it presses it as well.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Reachable;

/// A button that reaches further than the others: the one a turn is sent
/// with.
#[derive(Component, Clone, Copy, Debug)]
pub struct Reaches(pub f32);

pub(super) fn install(app: &mut App) {
    app.add_message::<PointerHits>().add_systems(
        PreUpdate,
        lend_the_nearest
            .in_set(PickingSystems::Backend)
            .after(bevy::ui::picking_backend::ui_picking),
    );
}

/// How far `at` misses a node `size` big round `centre`, on each axis.
fn miss(at: Vec2, centre: Vec2, size: Vec2) -> Vec2 {
    ((at - centre).abs() - size * 0.5).max(Vec2::ZERO)
}

/// Whether a finger that misses by `miss` still has a control `size` big that
/// takes `reach` across, and how near it is.
fn within(miss: Vec2, size: Vec2, reach: f32) -> Option<f32> {
    let more = ((Vec2::splat(reach) - size) * 0.5).max(Vec2::ZERO);
    (miss.x <= more.x && miss.y <= more.y).then(|| miss.length())
}

/// Every button, as a finger beside it finds it.
#[derive(SystemParam)]
struct Buttons<'w, 's> {
    #[allow(clippy::type_complexity)] // what Bevy's own backend reads
    all: Query<
        'w,
        's,
        (
            Entity,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static InheritedVisibility,
            Option<&'static CalculatedClip>,
            &'static ComputedStackIndex,
            &'static ComputedUiTargetCamera,
            (Option<&'static Reaches>, Option<&'static Pickable>),
        ),
        Or<(With<UiButton>, With<Reachable>)>,
    >,
    /// What answers a finger itself and is no button.
    #[allow(clippy::type_complexity)] // a Bevy query
    own: Query<'w, 's, (), Or<(With<OwnTouch>, With<HandCardVisual>)>>,
    nodes: Query<'w, 's, (&'static ComputedStackIndex, Option<&'static Pickable>)>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl Buttons<'_, '_> {
    /// Whether a finger can meet this node at all. Bevy tells of a mere
    /// drawing too, as of the bar's shade on the hand under it, and that must
    /// not hide what stands below it.
    fn is_met(&self, hit: Entity) -> bool {
        let node = self.nodes.get(hit);
        node.is_ok_and(|(_, pickable)| pickable.is_none_or(|p| p.is_hoverable))
    }

    /// The control the finger is on, or that has it for itself.
    fn holds(&self, hit: Entity) -> Option<Entity> {
        std::iter::once(hit)
            .chain(self.parents.iter_ancestors(hit))
            .find(|&at| self.all.contains(at) || self.own.contains(at))
    }

    /// The nearest button that reaches `at`, on `camera`: over `under`, what
    /// the finger met, and not beside a small button standing in a large one
    /// but in it.
    fn nearest(
        &self,
        at: Vec2,
        points: f32,
        camera: Entity,
        under: Option<Entity>,
    ) -> Option<Entity> {
        let holds = under.and_then(|hit| self.holds(hit));
        if holds.is_some_and(|has| self.own.contains(has)) {
            return None;
        }
        let floor = under
            .and_then(|hit| self.nodes.get(hit).ok())
            .map(|(i, _)| i.0);
        let mut best: Option<(f32, Entity)> = None;
        for (button, node, place, seen, clip, stack, target, (reaches, pickable)) in &self.all {
            if Some(button) == holds
                || target.get() != Some(camera)
                || !seen.get()
                || node.is_empty()
                || pickable.is_some_and(|p| !p.is_hoverable)
                || floor.is_some_and(|floor| stack.0 < floor)
                || holds.is_some_and(|has| !self.parents.iter_ancestors(button).any(|up| up == has))
            {
                continue;
            }
            let (size, centre) = (node.size(), place.translation);
            let reach = reaches.map_or(REACH, |r| r.0) * points;
            let Some(off) = within(miss(at, centre, size), size, reach) else {
                continue;
            };
            // A pixel inside: a box that clips ends where its last button does.
            let half = (size * 0.5 - Vec2::ONE).max(Vec2::ZERO);
            let edge = at.clamp(centre - half, centre + half);
            if clip.is_some_and(|clip| !clip.contains_point(edge)) {
                continue;
            }
            if best.is_none_or(|(nearest, _)| off < nearest) {
                best = Some((off, button));
            }
        }
        best.map(|(_, button)| button)
    }
}

/// Tells the picking that a finger beside a control is on it.
fn lend_the_nearest(
    fingers: Query<(&PointerId, &PointerLocation)>,
    cameras: Query<(Entity, &Camera, &bevy::camera::RenderTarget)>,
    window: Query<Entity, With<bevy::window::PrimaryWindow>>,
    buttons: Buttons,
    mut hits: ResMut<Messages<PointerHits>>,
    mut read: Local<MessageCursor<PointerHits>>,
) {
    let mut lent = Vec::new();
    if fingers.iter().any(|(id, _)| id.is_touch()) {
        let met: Vec<&PointerHits> = read.read(&hits).collect();
        for (id, place) in &fingers {
            let Some(place) = place.location().filter(|_| id.is_touch()) else {
                continue;
            };
            for (camera, view, target) in &cameras {
                if target
                    .normalize(window.single().ok())
                    .is_none_or(|target| target != place.target)
                {
                    continue;
                }
                let points = view.target_scaling_factor().unwrap_or(1.0);
                let under = met
                    .iter()
                    .filter(|told| told.pointer == *id)
                    .flat_map(|told| &told.picks)
                    .filter(|(hit, data)| data.camera == camera && buttons.is_met(*hit))
                    .min_by(|(_, a), (_, b)| a.depth.total_cmp(&b.depth))
                    .map(|(hit, _)| *hit);
                let at = place.position * points;
                if let Some(button) = buttons.nearest(at, points, camera, under) {
                    // Over all of the interface on this camera, which stands
                    // half a step over the world it is drawn on.
                    let order = view.order as f32 + 0.75;
                    let hit = HitData::new(camera, 0.0, None, None);
                    lent.push(PointerHits::new(*id, vec![(button, hit)], order));
                }
            }
        }
    }
    for hit in lent {
        hits.write(hit);
    }
    read.clear(&hits);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_control_reaches_a_fingers_width_and_a_large_one_no_further() {
        let small = Vec2::new(60.0, 34.0);
        let at = |x: f32, y: f32| within(miss(Vec2::new(x, y), Vec2::ZERO, small), small, 44.0);
        assert!(at(0.0, 21.9).is_some(), "44 points high, whatever is drawn");
        assert!(at(0.0, 22.1).is_none());
        assert!(at(30.1, 0.0).is_none(), "wide enough as it is");
    }
}
