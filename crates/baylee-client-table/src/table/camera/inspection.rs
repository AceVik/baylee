//! A close-up of the cloth. Never take the wheel from a scrollable surface,
//! never interpret either of the two releases as a tap on a permanent.

use super::{Arrangement, CameraRig, Canvas, Duel, Lens, PlayerId, ShownRig, TABLE_Y};
use bevy::picking::{hover::HoverMap, pointer::PointerId};
use bevy::prelude::*;

/// Manual framing belongs to one seat and one viewport. Keep the two touch
/// IDs beyond the end of the drag until *both* fingers have been released.
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Inspection {
    followed: Option<PlayerId>,
    capture: Option<[u64; 2]>,
    grip: Option<Grip>,
    close: Option<Close>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Grip {
    centre: Vec2,
    span: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Close {
    arrangement: Arrangement,
    visit: Option<PlayerId>,
    window: Vec2,
    surface: UVec2,
    target: Vec2,
    height: f32,
    fit: f32,
}

impl Inspection {
    pub(crate) fn reset(&mut self) {
        self.followed = None;
        self.clear_close_up();
    }

    pub(super) fn clear_close_up(&mut self) {
        self.grip = None;
        self.close = None;
    }

    pub(crate) fn follow(&mut self, seat: PlayerId) {
        self.reset();
        self.followed = Some(seat);
    }

    /// An automatic turn change highlights the active player without
    /// excluding other players. Explicit visits still use their close-up. A
    /// phone's table has no view of all of them: there it goes to the board.
    pub(crate) fn overview(self, duel: &Duel) -> bool {
        self.followed.is_some()
            && !crate::boards::one_at_a_time(duel)
            && self.followed == duel.visiting
            && matches!(
                duel.arrangement,
                Arrangement::Ring
                    | Arrangement::UprightRing
                    | Arrangement::Pods
                    | Arrangement::Free
            )
    }

    pub(crate) fn adjusted(self) -> bool {
        self.close.is_some()
    }

    pub(super) fn moving(self) -> bool {
        self.grip.is_some() && self.adjusted()
    }

    pub(crate) fn consumed(self, id: PointerId) -> bool {
        matches!(id, PointerId::Touch(id) if self.capture.is_some_and(|ids| ids.contains(&id)))
    }

    pub(super) fn applies(self, duel: &Duel, window: Vec2, surface: UVec2) -> bool {
        self.close.is_none_or(|close| {
            close.arrangement == duel.arrangement
                && close.visit == duel.visiting
                && close.window == window
                && close.surface == surface
                && duel.tear.is_none()
        })
    }

    pub(super) fn pose(self, fit: CameraRig) -> Option<CameraRig> {
        let close = self.close?;
        Some(CameraRig {
            target: close.target,
            distance: close.height.min(fit.distance),
            ..fit
        })
    }

    fn pinch(
        &mut self,
        touches: &Touches,
        scale: f32,
        available: impl Fn(PointerId, Vec2) -> bool,
    ) -> Option<Grip> {
        if self.capture.is_some_and(|ids| {
            ids.iter().all(|&id| {
                touches.get_pressed(id).is_none()
                    && !touches.just_released(id)
                    && !touches.just_canceled(id)
            })
        }) {
            self.capture = None;
        }
        if self.capture.is_none() && touches.any_just_pressed() {
            let mut active = touches.iter();
            if let (Some(a), Some(b), None) = (active.next(), active.next(), active.next())
                && [a, b]
                    .iter()
                    .all(|t| available(PointerId::Touch(t.id()), t.start_position()))
            {
                self.capture = Some([a.id(), b.id()]);
            }
        }
        let [a, b] = self.capture?;
        let a = touches.get_pressed(a)?.position();
        let b = touches.get_pressed(b)?.position();
        Some(Grip {
            centre: a.midpoint(b) / scale,
            span: a.distance(b) / scale,
        })
    }
}

/// Anchor the same point on the felt under the centroid through both a
/// pinch and a pan. A fixed pixels/unit scale would drift on the far side
/// of the table or after rotating to visit another chair.
fn anchored(
    from: CameraRig,
    window: Vec2,
    before: Grip,
    after: Grip,
    fit: f32,
    bounds: Rect,
) -> Option<CameraRig> {
    let height = from.distance * before.span.max(16.) / after.span.max(16.);
    let mut next = CameraRig {
        distance: height.clamp(CameraRig::MIN_DISTANCE.min(fit), fit),
        ..from
    };
    let start = Lens::new(from, window).on_plane(before.centre, TABLE_Y)?;
    let end = Lens::new(next, window).on_plane(after.centre, TABLE_Y)?;
    let target = from.target + Vec2::new(start.x - end.x, start.z - end.z);
    if !target.is_finite() || !next.distance.is_finite() {
        return None;
    }
    next.target = target.clamp(bounds.min, bounds.max);
    Some(next)
}

/// Two fingers on the battlefield, or a middle drag (Ctrl + vertical drag
/// on desktop to change magnification). No scroll, orbit or keyboard pan.
#[allow(clippy::too_many_arguments)]
pub(crate) fn inspect_table(
    mut duel: ResMut<Duel>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    shown: Res<ShownRig>,
    touches: Option<Res<Touches>>,
    hovers: Option<Res<HoverMap>>,
    nodes: Query<(), With<Node>>,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    outer: Option<Res<crate::outside::OuterKeys>>,
) {
    let middle = buttons
        .as_ref()
        .is_some_and(|b| b.pressed(MouseButton::Middle));
    let mut state = duel.inspection;
    if !middle
        && state.capture.is_none()
        && state.grip.is_none()
        && !touches.as_ref().is_some_and(|t| t.any_just_pressed())
    {
        return;
    }
    let (Ok(window), Some(from)) = (windows.single(), shown.rig()) else {
        return;
    };
    let size = crate::hud::scale::space(window, ui.as_deref());
    let u = ui.as_ref().map_or(1., |u| u.0.max(f32::EPSILON));
    let canvas = Canvas::for_table(size, duel.arrangement).with_hand(&duel);
    let free = Rect::new(
        canvas.left,
        canvas.top,
        size.x - canvas.right,
        size.y - canvas.bottom,
    );
    let available = |id: PointerId, p: Vec2| {
        free.contains(p / u)
            && !hovers
                .as_ref()
                .and_then(|h| h.get(&id))
                .is_some_and(|hits| hits.keys().any(|e| nodes.contains(*e)))
    };
    let blocked = duel.tear.is_some()
        || shown.moving()
        || duel.game_menu
        || duel.arrangement_menu.is_some()
        || duel.tower_inventory
        || outer.is_some_and(|outer| outer.hold_the_table() || outer.account);
    let old = state.grip.take();
    let mut here = touches
        .as_deref()
        .and_then(|t| state.pinch(t, u, |id, p| !blocked && available(id, p)));
    if middle
        && state.capture.is_none()
        && let Some(p) = window.cursor_position()
        && (old.is_some()
            || (buttons
                .as_ref()
                .is_some_and(|b| b.just_pressed(MouseButton::Middle))
                && available(PointerId::Mouse, p)))
    {
        let zoom = keys
            .as_ref()
            .is_some_and(|keys| keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]));
        here = Some(Grip {
            centre: p / u,
            span: if zoom { 100. } else { 0. },
        });
    }
    if !blocked {
        state.grip = here;
        if let (Some(previous), Some(current)) = (old, here)
            && previous != current
        {
            state.close = adjust(
                &duel,
                from,
                size,
                window.physical_size(),
                previous,
                current,
                state.capture.is_none(),
            );
        }
    }
    if state != duel.inspection {
        duel.inspection = state;
    }
}

fn adjust(
    duel: &Duel,
    from: CameraRig,
    window: Vec2,
    surface: UVec2,
    before: Grip,
    mut after: Grip,
    mouse: bool,
) -> Option<Close> {
    let (lo, hi) = duel.framed_layout()?.extent()?;
    let bounds = Rect::new(lo.x, -hi.y, hi.x, -lo.y);
    let fit = duel.inspection.close.map_or(from.distance, |c| c.fit);
    if mouse {
        if (before.span > 0.) != (after.span > 0.) {
            return duel.inspection.close;
        }
        if after.span > 0. {
            after.span *= ((before.centre.y - after.centre.y) / 180.).exp();
            after.centre = before.centre;
        }
    }
    let next = anchored(from, window, before, after, fit, bounds)?;
    if after.span < before.span && next.distance >= fit {
        return None;
    }
    Some(Close {
        arrangement: duel.arrangement,
        visit: duel.visiting,
        window,
        surface,
        target: next.target,
        height: next.distance,
        fit,
    })
}

#[cfg(test)]
mod tests;
