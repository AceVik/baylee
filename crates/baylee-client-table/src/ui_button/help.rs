//! Shared finger gestures for the shell and HUD. Picking still owns pointer
//! capture, release and drag/drop. Only the click part of a consumed release
//! is taken out, before Bevy sends it to observers and message readers.

use super::{PointerButton, PointerId, PointerState, SystemParam, pointer_events};
use crate::hud::{ChoicePreview, HandCardVisual, Hint, HintSeat};
use crate::table::CardVisual;
use baylee_client_kit::Role;
use baylee_client_kit::controls::{Tooltip, TouchTooltip};
use baylee_client_kit::hint::HoverHint;
use bevy::picking::{
    hover::{HoverMap, generate_hovermap},
    pointer::{PointerAction, PointerInput},
};
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use std::time::Duration;

#[cfg(test)]
mod tests;

/// How long a stationary finger rests before inspecting a control.
pub const TOUCH_HOLD: Duration = Duration::from_millis(380);
const READ: Duration = Duration::from_secs(5);
/// Logical window points. Multiplying by the minimum-canvas fit would turn
/// the same natural finger tremor into a drag on a smaller device.
pub const TOUCH_SLOP: f32 = 9.;

/// The most a release may add to a hold: the length of a slow frame. A finger
/// a frame finds down has been down since it came, but one that was let go
/// before the frame was drawn may have been up for all of it.
const SLOW: Duration = Duration::from_millis(100);

/// When a finger let go in the frame at `now` was up at the earliest, where
/// the frame before it was at `seen`.
pub(crate) fn let_go(seen: Duration, now: Duration) -> Duration {
    seen + now.saturating_sub(seen).min(SLOW)
}

/// This subtree has a specialised press-and-hold interaction.
#[derive(Component)]
pub struct OwnTouch;

/// What stands here is only a sentence: a short tap reads its hint at once.
#[derive(Component)]
pub struct TapReads;

#[derive(Clone, Copy)]
struct Target {
    entity: Entity,
    /// A tap does nothing else here, so it reads the hint without a hold.
    disabled: bool,
}

struct Finger {
    id: PointerId,
    origin: Vec2,
    start: Duration,
    target: Option<Target>,
    moved: bool,
    /// Whether it was found down for the length of a hold. A page that takes
    /// half a second to draw hands a short tap over with half a second between
    /// its two ends ([`let_go`]).
    held: bool,
}

/// The current input method and the one explanation a finger requested.
/// A real mouse movement or keyboard action restores desktop hover.
#[derive(Resource, Default)]
pub struct TouchHelp {
    touch: bool,
    fingers: Vec<Finger>,
    visible: Option<(Entity, Vec2)>,
    until: Option<Duration>,
    consumed: Vec<PointerId>,
    /// The fingers let go this frame, and whether each had held.
    ended: Vec<(PointerId, bool)>,
    /// The frame before this one.
    seen: Duration,
}

/// Whether a touch's click ends a hold. The click's own length counts the
/// frames it had to wait for ([`TouchHelp::held`]).
#[must_use]
pub fn held_long(click: &PointerClick, help: Option<&TouchHelp>) -> bool {
    let id = click.pointer.id;
    id.is_touch()
        && help
            .and_then(|help| help.held(id))
            .unwrap_or(click.duration >= TOUCH_HOLD)
}

impl TouchHelp {
    /// Whether this finger was seen down for the length of a hold; `None` of
    /// one that is not on the glass and was not let go this frame.
    #[must_use]
    pub fn held(&self, id: PointerId) -> Option<bool> {
        let down = self.fingers.iter().find(|finger| finger.id == id);
        down.map(|finger| finger.held).or_else(|| {
            let ended = self.ended.iter().find(|(ended, _)| *ended == id);
            ended.map(|(_, held)| *held)
        })
    }

    /// Also true between gestures, so a stale mouse cursor cannot show a hint.
    #[must_use]
    pub fn active(&self) -> bool {
        self.touch
    }

    /// The touched control and contact point in logical window coordinates.
    #[must_use]
    pub fn shown(&self) -> Option<(Entity, Vec2)> {
        self.visible
    }

    /// Rebuild-safe click recovery must not resurrect a swipe or a hold.
    #[must_use]
    pub fn consumed(&self, id: PointerId) -> bool {
        self.consumed.contains(&id)
    }

    fn dismiss(&mut self) {
        self.visible = None;
        self.until = None;
    }

    fn cancel(&mut self) {
        self.dismiss();
        for finger in &mut self.fingers {
            finger.moved = true;
        }
    }

    fn start(&mut self, id: PointerId, origin: Vec2, start: Duration, target: Option<Target>) {
        self.touch = true;
        self.fingers.retain(|f| f.id != id);
        self.cancel();
        self.fingers.push(Finger {
            id,
            origin,
            start,
            target,
            moved: !self.fingers.is_empty(),
            held: false,
        });
    }

    fn motion(&mut self, id: PointerId, at: Vec2) {
        if let Some(finger) = self.fingers.iter_mut().find(|f| f.id == id)
            && finger.origin.distance_squared(at) > TOUCH_SLOP * TOUCH_SLOP
        {
            finger.moved = true;
            self.dismiss();
        }
    }

    fn tick(&mut self, now: Duration) {
        if self.until.is_some_and(|end| now >= end) {
            self.dismiss();
        }
        for finger in &mut self.fingers {
            finger.held |= now.saturating_sub(finger.start) >= TOUCH_HOLD;
        }
        if let [finger] = self.fingers.as_slice()
            && !finger.moved
            && let Some(target) = finger.target
            && finger.held
        {
            self.visible = Some((target.entity, finger.origin));
        }
    }

    fn end(&mut self, id: PointerId, now: Duration, cancelled: bool) {
        let Some(index) = self.fingers.iter().position(|f| f.id == id) else {
            return;
        };
        let mut finger = self.fingers.swap_remove(index);
        finger.held |= now.saturating_sub(finger.start) >= TOUCH_HOLD;
        self.ended.push((id, finger.held));
        if cancelled || finger.moved {
            self.dismiss();
        } else if let Some(target) = finger.target
            && (target.disabled || finger.held)
        {
            self.visible = Some((target.entity, finger.origin));
            self.until = Some(now.max(self.seen) + READ);
        } else {
            return;
        }
        self.consumed.push(id);
    }
}

#[derive(SystemParam)]
struct Targets<'w, 's> {
    map: Option<Res<'w, HoverMap>>,
    parents: Query<'w, 's, &'static ChildOf>,
    labels: Query<'w, 's, (Option<&'static Hint>, Option<&'static HoverHint>)>,
    faces: Query<'w, 's, (&'static Role, &'static Children)>,
    tooltips: Query<'w, 's, (), With<Tooltip>>,
    #[allow(clippy::type_complexity)]
    disabled: Query<'w, 's, (), Or<(With<InteractionDisabled>, With<TapReads>)>>,
    #[allow(clippy::type_complexity)]
    specialised: Query<
        'w,
        's,
        (),
        Or<(
            With<OwnTouch>,
            With<HintSeat>,
            With<CardVisual>,
            With<HandCardVisual>,
            With<ChoicePreview>,
        )>,
    >,
}

impl Targets<'_, '_> {
    fn label(&self, e: Entity) -> bool {
        self.labels.get(e).is_ok_and(|(hud, shell)| {
            hud.is_some_and(|h| !h.0.trim().is_empty())
                || shell.is_some_and(|h| !h.0.trim().is_empty())
        })
    }

    fn at(&self, id: PointerId) -> Option<Target> {
        let hits = self.map.as_ref()?.get(&id)?;
        hits.keys().find_map(|&hit| {
            let mut label = None;
            let mut disabled = false;
            for e in std::iter::once(hit).chain(self.parents.iter_ancestors(hit)) {
                if self.specialised.contains(e) {
                    return None;
                }
                disabled |= self.disabled.contains(e);
                if label.is_none() {
                    if self.label(e) || self.tooltips.contains(e) {
                        label = Some(e);
                    } else if let Ok((Role::Hit, children)) = self.faces.get(e) {
                        // controls::hit makes its visual unpickable. A hint
                        // on that face also belongs to the padded hit area.
                        label = children.iter().find(|&child| self.label(child));
                    }
                }
            }
            label.map(|entity| Target { entity, disabled })
        })
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<TouchHelp>()
        .init_resource::<TouchTooltip>()
        .add_systems(
            PreUpdate,
            track.after(generate_hovermap).before(pointer_events),
        );
}

#[allow(clippy::too_many_arguments)]
fn track(
    inputs: Option<MessageReader<PointerInput>>,
    focus: Option<MessageReader<bevy::window::WindowFocused>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    clock: Option<Res<Time<Real>>>,
    targets: Targets,
    mut help: ResMut<TouchHelp>,
    mut state: ResMut<PointerState>,
    mut tooltip: ResMut<TouchTooltip>,
) {
    let Some(mut inputs) = inputs else { return };
    if !help.consumed.is_empty() || !help.ended.is_empty() {
        help.consumed.clear();
        help.ended.clear();
    }
    if focus.is_some_and(|mut events| events.read().any(|e| !e.focused)) {
        help.cancel();
        for finger in &help.fingers {
            state
                .get_mut(finger.id, PointerButton::Primary)
                .pressing
                .clear();
        }
        help.fingers.clear();
    }
    if help.touch && keys.is_some_and(|keys| keys.get_just_pressed().len() > 0) {
        help.cancel();
        help.touch = false;
    }
    let now = clock.as_deref().map_or_default(Time::elapsed);
    for event in inputs.read() {
        let id = event.pointer_id;
        if !id.is_touch() {
            if help.touch && help.fingers.is_empty() {
                help.touch = false;
                help.dismiss();
            }
            continue;
        }
        let at = event.location.position;
        match event.action {
            PointerAction::Press(PointerButton::Primary) => help.start(id, at, now, targets.at(id)),
            PointerAction::Move { .. } => help.motion(id, at),
            PointerAction::Release(PointerButton::Primary) | PointerAction::Cancel => {
                help.motion(id, at);
                let up = let_go(help.seen, now);
                help.end(id, up, matches!(event.action, PointerAction::Cancel));
                if help.consumed(id) {
                    // Leave dragging/dragging_over intact for drops, scrolling and cleanup.
                    state.get_mut(id, PointerButton::Primary).pressing.clear();
                }
            }
            _ => {}
        }
    }
    if !help.fingers.is_empty() || help.until.is_some() {
        help.tick(now);
    }
    // The clock alone wakes nothing that watches the help.
    help.bypass_change_detection().seen = now;
    tooltip.set_if_neq(TouchTooltip {
        active: help.active(),
        owner: help
            .shown()
            .map(|(e, _)| e)
            .filter(|e| targets.tooltips.contains(*e)),
    });
}
