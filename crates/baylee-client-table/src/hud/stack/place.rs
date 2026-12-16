//! Where the stack panel stands on a desktop, and the hand that moves it.
//!
//! The owner, 16.12.2026: the panel is moved freely, "and in return" the
//! seats' plates no longer step aside for it. So the player takes it by its
//! head and puts it anywhere over the table — from under the corner buttons
//! down to the hand zone, edge to edge ([`placed`]); it stays whole there,
//! also after the window shrinks; and this device keeps where it was put ([`StackPanelPlace`], beside the zone browser's and the chat
//! window's places in the settings). A double click on the head puts it
//! back in its column under the report button. A phone's panel stands where
//! [`panel_room`] puts it and is not moved.
//!
//! **Why not `PointerDrag`**: the panel is part of the overlay, a retained
//! tree rebuilt whenever [`crate::hud::HudRevision`] changes — a hover, a
//! view — so the head a drag chain was bound to can be despawned
//! mid-gesture. [`stack_drag`] keeps what `input::tray_drag` keeps: the
//! press records where on the panel the pointer took hold, and the cursor is
//! read every frame; neither holds an entity.
//!
//! **One writer.** The drag writes only the place in the settings;
//! [`room_for`] turns it into the panel's room for both who stand the panel
//! (`sync_overlay`) and who keep it in place every frame
//! ([`super::fold_the_stack`]), so a rebuild mid-drag stands it where the
//! hand has it.

#[allow(clippy::wildcard_imports)] // the stack panel's own vocabulary
use super::*;
use crate::settings::StackPanelPlace;
use bevy::picking::events::{PointerPress, PointerRelease};
use bevy::picking::pointer::PointerButton;

/// The panel's head — its title, count and the note whose answer is
/// awaited — which the player drags it by. The fold button on it is a
/// press of its own and never takes hold of the panel.
#[derive(Component, Clone, Copy, Debug)]
pub struct StackGrip;

/// A pointer holding the panel by its head: where on the panel it took
/// hold, in the HUD's logical pixels from the panel's top-left corner.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct StackDrag {
    held: Option<Vec2>,
    /// Where the pointer went down: a hand that has not left it has not
    /// moved the panel, and a click on the head puts nothing in the store.
    from: Vec2,
    /// Whether this hold has moved the panel yet: a press and release that
    /// moved nothing writes nothing to the disk.
    moved: bool,
    /// Whether the mouse holds it. Its button is then read every frame as
    /// well: a release outside the window reaches no entity, so it is no
    /// `PointerRelease`, and the panel would follow a hand that has let go.
    by_mouse: bool,
}

impl StackDrag {
    /// Whether the player is holding the panel right now.
    #[must_use]
    pub fn holding(&self) -> bool {
        self.held.is_some()
    }
}

/// How far the pointer travels from its press before the panel moves: a
/// hand that wobbles while it clicks the head has not dragged it.
const HOLD_SLOP: f32 = 2.0;

/// The least of a dragged panel the window keeps: its chrome and one top
/// row. A panel put lower than that would be a head with nothing under it.
const PLACED_LEAST: f32 = 58.0 + STACK_FULL_HEIGHT;

/// The panel's room on a window `window` logical pixels big: [`panel_room`]'s
/// column, or on a desktop where the player put it ([`placed`]). `tall` is
/// how much of the panel must stand above the hand zone: while it is held,
/// all of it as drawn; else its head, its controls and a top row.
#[must_use]
pub(in crate::hud) fn room_for(
    window: Vec2,
    (shown, strip_right): (f32, f32),
    place: Option<StackPanelPlace>,
    tall: f32,
) -> PanelRoom {
    let column = panel_room(window, shown, strip_right);
    match place {
        Some(at) if !column.phone => placed(window, at, column, (tall, strip_right)),
        _ => column,
    }
}

/// A panel the player put at `at`, kept whole inside the table's part of
/// `window`, which its column spans top to foot: across, between the
/// window's edges less its width; down, from under the corner buttons, where
/// its column starts, to its column's foot over the hand zone — whose bar
/// and hand are drawn over the panel, so a panel let down into it would be
/// half hidden — and over the players' strip on that zone where the panel
/// stands beside it (the strip ends `strip_right` from the window's left).
/// Its top stays high enough for `tall` of it, and at least
/// [`PLACED_LEAST`], to stand above that foot, and it grows no lower than
/// the foot. Clamped here, at every read, and never written back: a window
/// briefly made small must not move where the player put it on the window
/// they play in.
#[must_use]
pub(in crate::hud) fn placed(
    window: Vec2,
    at: StackPanelPlace,
    column: PanelRoom,
    (tall, strip_right): (f32, f32),
) -> PanelRoom {
    let width = column.width;
    let clean = |value: f32, fallback: f32| {
        if value.is_finite() { value } else { fallback }
    };
    let left = clean(at.left, window.x - column.right - width)
        .clamp(EDGE, (window.x - EDGE - width).max(EDGE));
    // The players' strip stands on the hand zone at the window's left and
    // is drawn over the panel: a panel let down beside it ends over it.
    let beside_the_strip = left < strip_right;
    let foot = column.top + column.max_height
        - if beside_the_strip {
            crate::hud::ledge::players::STRIPS_H
        } else {
            0.0
        };
    let least = tall.max(PLACED_LEAST);
    let top = clean(at.top, column.top).clamp(column.top, (foot - least).max(column.top));
    PanelRoom {
        top,
        right: window.x - left - width,
        width,
        max_height: (foot - top).max(0.0),
        phone: false,
    }
}

/// The place a room stands the panel at: its top-left corner.
fn corner_of(room: PanelRoom, window: Vec2) -> Vec2 {
    Vec2::new(window.x - room.right - room.width, room.top)
}

/// Moves the stack panel by its head, and puts it back on a double click.
///
/// A press on the head ([`StackGrip`]) takes hold, unless it is on the
/// panel's own fold button; the pointer's offset from the panel's corner is
/// kept, and every frame the panel's place becomes the cursor less that
/// offset, held over the table ([`placed`], at the height the panel is
/// drawn, so it never shrinks under the hand). The offset is taken from the
/// corner where the panel stands when pressed, which for a panel let down
/// low is where [`StackFold::standing`] stood it up, not the place kept.
/// The primary button's release lets go and keeps the place on this device
/// once; another button's release leaves the hold alone, and a mouse whose
/// primary button is up lets go too, wherever it came up (outside the
/// window no release reaches the panel). Nothing here is a click: a press and its
/// release on the head answer nothing in `input::pointer`, and a release
/// that the hand carried onto an entry or the table is no click there
/// either, since it did not start on what it ends on.
///
/// No easing, for `input::tray_drag`'s reason: a panel that lagged the hand
/// holding it would be wrong at every rate.
#[allow(clippy::too_many_arguments)] // two message readers, the head's lineage, the window, the store
pub fn stack_drag(
    mut downs: MessageReader<PointerPress>,
    mut ups: MessageReader<PointerRelease>,
    grips: Query<(), With<StackGrip>>,
    buttons: Query<(), With<StackButton>>,
    parents: Query<&ChildOf>,
    panels: Query<&ComputedNode, With<StackPanel>>,
    strips: StripQuery,
    (windows, mouse): (Query<&Window>, Option<Res<ButtonInput<MouseButton>>>),
    ui: Option<Res<UiScale>>,
    (duel, fold): (Res<Duel>, Res<StackFold>),
    mut drag: ResMut<StackDrag>,
    mut settings: ResMut<crate::settings::ClientSettings>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let space = crate::hud::scale::space(window, ui.as_deref());
    let cursor = crate::hud::scale::cursor(window, ui.as_deref());
    let strips = (duel.hand_shown, strip_right(strips.iter()));
    for down in downs.read() {
        if down.button != PointerButton::Primary
            || !held_by(down.entity, &grips, &parents)
            || held_by(down.entity, &buttons, &parents)
        {
            continue;
        }
        let column = panel_room(space, strips.0, strips.1);
        if column.phone {
            continue;
        }
        if down.count >= 2 {
            // Back where it always stood.
            *drag = StackDrag::default();
            if settings.stack_panel_at.is_some() {
                settings.bypass_change_detection().stack_panel_at = None;
                settings.save();
            }
            continue;
        }
        // A press with no cursor is a harness that never moved one; holding
        // from it would take the first real position as the grip.
        let Some(at) = cursor else {
            continue;
        };
        // Against the corner as `fold_the_stack` draws it: a panel let down
        // low stands higher than its place while its controls need the room,
        // and a grip taken off the place would jump it and keep the hand
        // off the head for the whole drag.
        let room = room_for(space, strips, settings.stack_panel_at, fold.standing());
        *drag = StackDrag {
            held: Some(at - corner_of(room, space)),
            from: at,
            moved: false,
            by_mouse: down.pointer.id.is_mouse(),
        };
    }
    let mut let_go = false;
    for up in ups.read() {
        let_go |= up.button == PointerButton::Primary;
    }
    // A hand that let go where no release reaches the panel — outside the
    // window — or came back over it with the button up has let go, and
    // the cursor it brings back moves nothing. `None`: nothing reads the
    // mouse here (a harness), and the release alone says it.
    let lifted = drag.by_mouse
        && drag.held.is_some()
        && mouse
            .as_deref()
            .is_some_and(|mouse| !mouse.pressed(MouseButton::Left));
    if let (Some(grip), Some(at)) = (drag.held, cursor)
        && !lifted
        && (drag.moved || at.distance(drag.from) > HOLD_SLOP)
    {
        let tall = panels
            .iter()
            .map(|node| node.size().y * node.inverse_scale_factor())
            .fold(0.0, f32::max);
        let column = panel_room(space, strips.0, strips.1);
        let corner = at - grip;
        let room = placed(
            space,
            StackPanelPlace {
                left: corner.x,
                top: corner.y,
            },
            column,
            (tall, strips.1),
        );
        let next = corner_of(room, space);
        let next = StackPanelPlace {
            left: next.x,
            top: next.y,
        };
        // Unmarked: the place is read every frame (`fold_the_stack`), and a
        // store marked changed on every frame of a drag would wake all that
        // watches it. The release keeps it on the disk.
        if settings.stack_panel_at != Some(next) {
            settings.bypass_change_detection().stack_panel_at = Some(next);
        }
        drag.moved = true;
    }
    if (let_go || lifted) && drag.held.is_some() {
        if drag.moved {
            settings.save();
        }
        *drag = StackDrag::default();
    }
}

/// Whether `entity` or one of its ancestors carries what `query` asks for.
fn held_by(
    entity: Entity,
    query: &Query<(), With<impl Component>>,
    parents: &Query<&ChildOf>,
) -> bool {
    let mut current = Some(entity);
    for _ in 0..8 {
        let Some(e) = current else {
            return false;
        };
        if query.contains(e) {
            return true;
        }
        current = parents.get(e).ok().map(ChildOf::parent);
    }
    false
}

#[cfg(test)]
mod tests;
