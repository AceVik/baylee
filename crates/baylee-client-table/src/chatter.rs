//! A mouse whose switch chatters clicks twice (report 01a2389b, 02.12.2026).
//!
//! A worn mouse switch bounces: one press of the finger reaches the client
//! as press, release, press, release, the second pair a few milliseconds
//! after the first. Every button here acts on a click, so "Passen" passed
//! twice — once for this window and once for whatever the game asked next.
//!
//! The guard sits upstream of every click path at once: it filters bevy's
//! `PointerInput` in `First`, after the picking backends wrote it and before
//! anything turns it into a `Pointer<Press>` or `Pointer<Click>`
//! (`PickingSystems::PostInput`). So `ButtonClick`, the `PointerClick` reader
//! in `input::pointing`, every per-entity observer and the lobby's
//! `Pressing` all see one click, and none of them has to know about it.
//! Only the mouse is filtered: a touch screen does not bounce, and its taps
//! are not the same finger twice.
//!
//! A press is the switch and not the hand when it comes less than
//! [`CHATTER`] after the same button came up, with the pointer still where
//! it was ([`SAME_PLACE`]). It is swallowed together with the release that
//! belongs to it. Nothing in this client reads a double click, so the only
//! thing a too-fast deliberate second click loses is itself.
//!
//! The input carries no time of its own, only the frame it is read in, so
//! the gap is known to within a frame: a release read in a frame happened
//! somewhere in that frame. The guard swallows a press only when the gap is
//! under [`CHATTER`] however late in its frame the release came, and keeps
//! it whenever it cannot tell. A slow or hitching frame lets a bounce
//! through; it never eats a click a hand made [`CHATTER`] or more after the
//! last.
//!
//! A bounce *inside* a held press (down, up, down within milliseconds, then
//! the long hold of a drag) leaves the first click standing and swallows the
//! hold; once the pointer moves [`DRAG`] away with the button still down,
//! the swallowed press is handed back, so a drag still starts.
//!
//! `ButtonInput<MouseButton>` is not filtered. What reads it here reads a
//! press to close a menu, park a caret or start a drag, and doing any of
//! those twice is doing it once.

use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::picking::PickingSystems;
use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;

/// How soon after a release a press of the same button is the switch.
///
/// A switch bounces for a few milliseconds; a hand that clicks as fast as
/// it can leaves some 50 ms between letting go and pressing again. 35 ms is
/// between the two with room on both sides, and it is long enough that at
/// 60 frames a second a bounce read one frame after its release (at most
/// two frames, 33 ms) is still caught.
pub const CHATTER: Duration = Duration::from_millis(35);
/// How far, in logical pixels, the pointer may have moved for a press to be
/// at the place the release was.
pub const SAME_PLACE: f32 = 4.0;
/// How far a swallowed press may travel with the button held before it is
/// given back as the start of a drag.
pub const DRAG: f32 = 6.0;

/// When and where a button came up.
#[derive(Clone, Copy, Debug)]
struct Release {
    /// The clock of the frame it was read in.
    at: Duration,
    /// That frame's length: how much earlier than `at` it may have happened.
    frame: Duration,
    /// Where the pointer was.
    place: Vec2,
}

/// The mouse's last release and swallowed press, per button.
#[derive(Resource, Default, Debug)]
pub struct Debounce {
    /// When and where each button last came up.
    released: [Option<Release>; 3],
    /// A press swallowed as chatter, kept until its release.
    swallowed: [Option<Location>; 3],
    /// Presses the client wrote itself (dev-control), which no finger made.
    trusted: [bool; 3],
}

/// What becomes of one input.
#[derive(Debug)]
pub enum Admit {
    /// It goes on as it came.
    Keep,
    /// It is chatter, or the release of chatter.
    Drop,
    /// A swallowed press turned out to be a drag: this press goes first,
    /// then the input.
    PressFirst(PointerInput),
}

/// The picking button a mouse button is, for the three picking knows.
#[cfg(feature = "dev-control")]
pub const fn pointer_button(button: MouseButton) -> Option<PointerButton> {
    match button {
        MouseButton::Left => Some(PointerButton::Primary),
        MouseButton::Right => Some(PointerButton::Secondary),
        MouseButton::Middle => Some(PointerButton::Middle),
        _ => None,
    }
}

const fn slot(button: PointerButton) -> usize {
    match button {
        PointerButton::Primary => 0,
        PointerButton::Secondary => 1,
        PointerButton::Middle => 2,
    }
}

impl Debounce {
    /// Lets the next press of `button` through whatever it follows: the
    /// client is pressing it itself, frames apart, and no switch bounced.
    #[cfg_attr(not(any(test, feature = "dev-control")), allow(dead_code))]
    pub fn trust(&mut self, button: PointerButton) {
        self.trusted[slot(button)] = true;
    }

    /// Decides one input read in a frame whose clock (`Time<Real>`) says
    /// `now` and which lasted `frame`.
    ///
    /// # Panics
    ///
    /// Panics only if a swallowed press vanished between finding it and taking it, which one call cannot cause.
    pub fn admit(&mut self, input: &PointerInput, now: Duration, frame: Duration) -> Admit {
        if input.pointer_id != PointerId::Mouse {
            return Admit::Keep;
        }
        let at = input.location.position;
        match input.action {
            PointerAction::Press(button) => {
                let i = slot(button);
                if std::mem::take(&mut self.trusted[i]) {
                    self.swallowed[i] = None;
                    return Admit::Keep;
                }
                // The longest the gap can have been: the clocks' difference,
                // plus the release's frame, early in which it may have come.
                let bounced = self.released[i].is_some_and(|up| {
                    now.saturating_sub(up.at) + up.frame < CHATTER
                        && up.place.distance(at) <= SAME_PLACE
                });
                if bounced {
                    self.swallowed[i] = Some(input.location.clone());
                    Admit::Drop
                } else {
                    self.swallowed[i] = None;
                    Admit::Keep
                }
            }
            PointerAction::Release(button) => {
                let i = slot(button);
                // Stamped either way: a switch that bounces three times is
                // measured from its latest release.
                self.released[i] = Some(Release {
                    at: now,
                    frame,
                    place: at,
                });
                if self.swallowed[i].take().is_some() {
                    Admit::Drop
                } else {
                    Admit::Keep
                }
            }
            PointerAction::Move { .. } => {
                let dragged = PointerButton::iter().find(|button| {
                    self.swallowed[slot(*button)]
                        .as_ref()
                        .is_some_and(|from| from.position.distance(at) > DRAG)
                });
                match dragged {
                    Some(button) => {
                        let from = self.swallowed[slot(button)]
                            .take()
                            .expect("found swallowed just now");
                        Admit::PressFirst(PointerInput::new(
                            PointerId::Mouse,
                            from,
                            PointerAction::Press(button),
                        ))
                    }
                    None => Admit::Keep,
                }
            }
            PointerAction::Cancel => {
                self.swallowed = Default::default();
                Admit::Keep
            }
            PointerAction::Scroll { .. } => Admit::Keep,
        }
    }
}

/// Installs the guard; once per app.
pub fn install(app: &mut App) {
    if app.world().contains_resource::<Debounce>() {
        return;
    }
    app.init_resource::<Debounce>()
        .add_systems(First, drop_chatter.in_set(PickingSystems::PostInput));
}

/// Filters the pointer input written since its last run through
/// [`Debounce`].
///
/// Its own cursor, not "this frame's" buffer: under `TimePlugin` bevy swaps
/// message buffers only after a fixed update has run, so at 120 frames a
/// second the current buffer still holds the frame before, which every
/// reader has read. Nothing is rewritten on a frame with nothing to drop. On
/// a frame with chatter in it the buffers are cleared and the new survivors
/// written again: what goes with the clear is input every reader in
/// `PreUpdate` and `Update` has already read, and writing it again would
/// hand it to them twice. `clear` keeps the message count, so the survivors
/// get ids past every reader's cursor, and this cursor steps past them.
pub fn drop_chatter(
    mut inputs: ResMut<Messages<PointerInput>>,
    mut cursor: Local<MessageCursor<PointerInput>>,
    time: Res<Time<Real>>,
    mut debounce: ResMut<Debounce>,
) {
    let (now, frame) = (time.elapsed(), time.delta());
    let mut kept = Vec::new();
    let mut changed = false;
    for input in cursor.read(&inputs) {
        match debounce.admit(input, now, frame) {
            Admit::Keep => kept.push(input.clone()),
            Admit::Drop => changed = true,
            Admit::PressFirst(press) => {
                kept.push(press);
                kept.push(input.clone());
                changed = true;
            }
        }
    }
    if !changed {
        return;
    }
    inputs.clear();
    for input in kept {
        inputs.write(input);
    }
    cursor.clear(&inputs);
}

#[cfg(test)]
mod tests;
