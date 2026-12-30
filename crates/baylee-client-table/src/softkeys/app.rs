//! What the two apps have in common. Each has an editor of its system's
//! (`Inner::look`, `Inner::obey`); whom it types for is the [`super::relay`]'s
//! business, and what a finger tapped the [`super::fields`]'.

use super::relay::Order;
use super::{Inner, Overlay, SoftKeyboard};
use bevy::clipboard::Clipboard;
use bevy::input::InputSystems;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::{
    App, DetectChangesMut as _, Entity, IntoScheduleConfigs as _, Last, MessageReader,
    MessageWriter, PreUpdate, Query, Real, Rect, Res, ResMut, Time, Vec2, Window, With,
};
use bevy::window::PrimaryWindow;

pub(super) fn install(app: &mut App) {
    app.add_systems(PreUpdate, (feel, hear).chain().before(InputSystems))
        .add_systems(Last, settle);
}

/// A finger comes down and lifts again.
fn feel(
    mut keys: ResMut<SoftKeyboard>,
    mut touches: MessageReader<TouchInput>,
    windows: Query<&Window, With<PrimaryWindow>>,
    time: Res<Time<Real>>,
) {
    let inner = &mut keys.bypass_change_detection().inner;
    if let Ok(window) = windows.single() {
        inner.relay.scale = window.scale_factor().max(f32::EPSILON);
        inner.relay.height = window.height();
    }
    let now = time.elapsed_secs_f64() * 1000.0;
    for touch in touches.read() {
        let (x, y) = (f64::from(touch.position.x), f64::from(touch.position.y));
        match touch.phase {
            TouchPhase::Started => inner.relay.fields.pressed(x, y, now),
            TouchPhase::Ended => {
                let up = inner.covered() > 0;
                inner.relay.tapped(x, y, now, up);
            }
            TouchPhase::Canceled => inner.relay.fields.let_go(),
            TouchPhase::Moved => {}
        }
    }
}

/// What the editor took since the last frame, as keys.
pub(super) fn hear(
    mut keys: ResMut<SoftKeyboard>,
    windows: Query<Entity, With<PrimaryWindow>>,
    clipboard: Option<ResMut<Clipboard>>,
    mut out: MessageWriter<KeyboardInput>,
) {
    let inner = &mut keys.bypass_change_detection().inner;
    inner.look();
    let Ok(window) = windows.single() else {
        return;
    };
    let (pressed, paste) = inner.relay.keys(window);
    out.write_batch(pressed);
    // The game's own clipboard is this client's alone here, and the field that
    // hears the paste reads it.
    if let (Some(text), Some(mut clipboard)) = (paste, clipboard) {
        let _ = clipboard.set_text(text);
    }
}

fn settle(mut keys: ResMut<SoftKeyboard>) {
    let SoftKeyboard {
        inner,
        owner,
        served,
        ..
    } = keys.bypass_change_detection();
    for order in inner.relay.settle(served.as_ref(), owner.is_some()) {
        inner.obey(order);
    }
}

impl Inner {
    pub(super) fn yields(&mut self) {
        self.relay.yields();
    }

    /// Whether an owner gets the input back by itself: it takes a tap to raise a
    /// keyboard.
    #[allow(clippy::unused_self)] // a page answers by what its last pointer was
    pub(super) fn reopens(&mut self) -> bool {
        false
    }

    #[allow(clippy::unused_self)] // as above
    pub(super) fn wants_fields(&mut self) -> bool {
        true
    }

    pub(super) fn fields_are(&mut self, fields: Vec<Rect>, caret: Option<Rect>) {
        #[allow(clippy::cast_precision_loss)] // part of a screen
        let (scale, covered) = (self.relay.scale, self.covered() as f32);
        let left = self.relay.height - covered / scale;
        let fields_at = &mut self.relay.fields;
        #[allow(clippy::cast_possible_truncation)] // part of a screen
        let lifted = Vec2::new(0.0, fields_at.lifted as f32);
        let unmoved =
            |it: Rect| Rect::from_corners(it.min / scale + lifted, it.max / scale + lifted);
        fields_at.are(
            fields.into_iter().map(unmoved).collect(),
            caret.map(unmoved),
        );
        // The lobby closes the input itself when a sheet covers its field.
        fields_at.follow(false, covered > 0.0);
        self.relay.lift = if covered > 0.0 && left > 0.0 {
            fields_at.up(0.0, f64::from(left))
        } else {
            0.0
        };
    }

    pub(super) fn tapped_beside(&mut self) -> Option<Vec2> {
        let mut point = self.relay.fields.beside()?;
        #[allow(clippy::cast_possible_truncation)] // part of a screen
        let lifted = self.relay.fields.lifted as f32;
        point.y -= lifted;
        Some(point * self.relay.scale)
    }

    pub(super) fn rest(&mut self) {
        self.relay.rests();
        self.obey(Order::Close);
    }
}

impl Overlay for Inner {
    fn covered(&self) -> u32 {
        self.height()
    }

    #[allow(clippy::cast_possible_truncation)] // part of a screen
    fn raise(&self) -> f32 {
        self.relay.lift as f32 * self.relay.scale
    }

    fn raised(&mut self, by: f32) {
        self.relay.fields.lifted = f64::from(by / self.relay.scale);
    }

    fn is_touched(&self) -> bool {
        self.relay.fields.is_pressed()
    }
}
