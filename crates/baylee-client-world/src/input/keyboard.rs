//! Camera-relative keyboard steering. Only a heading crosses the socket.
//! The worker owns speed, sliding along obstacles, and the final stop.

use baylee_world_protocol::Point;
use bevy::prelude::*;

const DIRECTIONS: [KeyCode; 4] = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
const SHORTCUTS: [KeyCode; 6] = [
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::AltLeft,
    KeyCode::AltRight,
    KeyCode::SuperLeft,
    KeyCode::SuperRight,
];

#[derive(Component, Default)]
pub(crate) struct Drive {
    sent: Point,
    next: f64,
    refresh: f64,
    muted: bool,
}

impl Drive {
    /// A press owned by chat, a panel or a mouse click must be released
    /// before it can move the hero, even when focus changes while held.
    pub(super) fn sample(
        &mut self,
        keys: Option<&ButtonInput<KeyCode>>,
        camera: Option<&GlobalTransform>,
        blocked: bool,
        now: f64,
    ) -> Option<Point> {
        let held = keys.filter(|k| k.any_pressed(DIRECTIONS));
        if held.is_none() {
            self.muted = false;
        } else if blocked || held.is_some_and(|k| k.any_pressed(SHORTCUTS)) {
            self.muted = true;
        }
        let heading = match (held, camera) {
            (Some(keys), Some(camera)) if !self.muted => heading(keys, camera.rotation()),
            _ => Point::default(),
        };
        if heading == Point::default() {
            if self.sent == heading {
                return None;
            }
            // Key-up always wins, even just after a direction change. Delay
            // only the next start to bound rapid press/release pairs.
            self.next = now + 0.08;
        } else {
            if now < self.next || (heading == self.sent && now < self.refresh) {
                return None;
            }
            // At most 25 changes/second against the 30 command/s player
            // limit. Steady movement renews only once per simulation tick.
            self.next = now + 0.04;
            self.refresh = now + 0.1;
        }
        self.sent = heading;
        Some(heading)
    }
}

fn heading(keys: &ButtonInput<KeyCode>, camera: Quat) -> Point {
    let axis = |positive, negative| {
        f32::from(u8::from(keys.pressed(positive))) - f32::from(u8::from(keys.pressed(negative)))
    };
    let right = (camera * Vec3::X).xz().normalize_or_zero();
    let up = Vec2::new(right.y, -right.x);
    let direction =
        right * axis(KeyCode::KeyD, KeyCode::KeyA) + up * axis(KeyCode::KeyW, KeyCode::KeyS);
    let unit = direction.normalize_or_zero() * 100.0;
    Point {
        x: unit.x.round() as i16,
        z: unit.y.round() as i16,
    }
}

#[cfg(test)]
mod tests;
