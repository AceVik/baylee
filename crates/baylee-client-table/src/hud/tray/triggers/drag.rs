//! Rows that move: one carried under the pointer or a finger, the others
//! making room for it, and every row gliding to its new place when the order
//! changes by any other way.
//!
//! The rows' nodes are laid out once for an order and moved by their
//! `UiTransform` until it changes, so a drag never rebuilds the sheet. On the
//! rebuild after a drop each new row starts from where the old one was seen.

use super::{SIDE, TriggerRow};
use crate::hud::tray::TrayScroll;
use crate::hud::{palette, scrolled};
use baylee_core::ids::ObjectId;
use bevy::picking::pointer::{PointerButton, PointerId};
use bevy::prelude::*;
use std::time::Duration;

/// How far a pressed row is pulled before it comes along.
const SLOP: f32 = 6.0;
/// How near the list's edge a carried row scrolls it.
const EDGE: f32 = 40.0;
/// How fast, in pixels a second.
const SCROLL: f32 = 520.0;
/// The rate at which rows glide.
const GLIDE: f32 = 18.0;

/// The gap a carried row would be put into.
#[derive(Component)]
pub struct TriggerGap;

/// A row's grip: a finger on it carries the row at once.
#[derive(Component)]
pub struct TriggerGrip;

/// A press on a row that may become a carry, or a finger's scroll.
#[derive(Clone, Copy, Debug)]
struct Pressed {
    pointer: PointerId,
    object: ObjectId,
    from: Vec2,
    at: Vec2,
    since: Duration,
    grip: bool,
    scrolls: bool,
}

/// The row on its way.
#[derive(Clone, Copy, Debug)]
struct Carried {
    object: ObjectId,
    /// Where in the row it was taken hold of.
    grab: f32,
    /// The place it would be put.
    to: usize,
}

/// A row as it was last seen, in the list's own coordinates.
#[derive(Clone, Copy, Debug)]
struct Seen {
    object: ObjectId,
    top: f32,
    height: f32,
    /// How far it is drawn from where it is laid out.
    off: f32,
}

/// What is moving on the sheet.
#[derive(Resource, Default)]
pub struct TriggerDrag {
    pressed: Option<Pressed>,
    carried: Option<Carried>,
    seen: Vec<Seen>,
    /// Frames for which the click that ends a drag is still to come.
    spent: u8,
}

impl TriggerDrag {
    /// A row is being carried.
    #[must_use]
    pub const fn carries(&self) -> bool {
        self.carried.is_some()
    }

    /// Whether the click arriving now is the end of a drag, and so no click.
    #[must_use]
    pub const fn takes_the_click(&self) -> bool {
        self.carried.is_some() || self.spent > 0
    }
}

/// Spawns the gap, hidden until a row is carried.
pub(super) fn spawn_gap(commands: &mut Commands, list: Entity, look: super::Look) {
    let gap = commands
        .spawn((
            TriggerGap,
            Node {
                position_type: PositionType::Absolute,
                left: look.px(SIDE - 6.0),
                right: look.px(SIDE - 6.0),
                height: px(0),
                border: UiRect::vertical(px(2)),
                ..default()
            },
            BorderColor::all(palette::CANDLE),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(list).add_child(gap);
}

/// The row an entity stands in, and whether it is the row's grip.
fn row_of(
    mut entity: Entity,
    rows: &Query<&TriggerRow>,
    grips: &Query<(), With<TriggerGrip>>,
    parents: &Query<&ChildOf>,
) -> Option<(ObjectId, bool)> {
    let mut grip = false;
    loop {
        grip |= grips.contains(entity);
        if let Ok(row) = rows.get(entity) {
            return Some((row.object, grip));
        }
        entity = parents.get(entity).ok()?.parent();
    }
}

/// A press on a row is remembered: it may be the start of a carry.
pub(super) fn pressed(
    press: On<PointerPress>,
    time: Res<Time>,
    rows: Query<&TriggerRow>,
    grips: Query<(), With<TriggerGrip>>,
    parents: Query<&ChildOf>,
    presses: Query<&super::TriggerPress>,
    mut drag: ResMut<TriggerDrag>,
) {
    if press.button != PointerButton::Primary || drag.pressed.is_some() {
        return;
    }
    // A control on the row is a control.
    if presses.contains(press.original_event_target())
        || parents
            .iter_ancestors(press.original_event_target())
            .any(|e| presses.contains(e))
    {
        return;
    }
    let Some((object, grip)) = row_of(press.original_event_target(), &rows, &grips, &parents)
    else {
        return;
    };
    let at = press.pointer.location().position;
    drag.pressed = Some(Pressed {
        pointer: press.pointer.id,
        object,
        from: at,
        at,
        since: time.elapsed(),
        grip,
        scrolls: false,
    });
}

/// The rows and the list they are laid out in, as the layout left them.
type Rows<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static TriggerRow,
        &'static ComputedNode,
        &'static mut UiTransform,
        &'static mut ZIndex,
    ),
>;

/// The list the rows are laid out in.
type List<'w, 's> = Query<
    'w,
    's,
    (
        &'static Children,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static mut ScrollPosition,
    ),
    (With<TrayScroll>, Without<TriggerRow>),
>;

/// The gap a carried row would be put into.
type Gap<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, &'static mut Visibility),
    (With<TriggerGap>, Without<TriggerRow>),
>;

/// Moves whatever moves. After the sheet's rebuild and before the layout, so
/// a row never shows at its new place before it starts gliding there.
#[allow(clippy::too_many_arguments)] // a Bevy system
#[allow(clippy::too_many_lines)] // one frame of one movement
pub fn move_the_rows(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    ui: Option<Res<UiScale>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    touches: Option<Res<Touches>>,
    mut moves: MessageReader<PointerMove>,
    mut drag: ResMut<TriggerDrag>,
    mut duel: ResMut<crate::Duel>,
    mut lists: List,
    mut rows: Rows,
    mut gaps: Gap,
) {
    let drag = drag.bypass_change_detection();
    drag.spent = drag.spent.saturating_sub(1);
    if rows.is_empty() {
        moves.clear();
        *drag = TriggerDrag::default();
        // Looked at before it is written: this runs whenever no sheet stands.
        let left = duel.trigger_sheet.as_ref();
        if left.is_some_and(|sheet| !sheet.desk.carried.is_empty()) {
            crate::triggersheet::carry(&mut duel, None);
        }
        return;
    }
    let ui = ui.as_deref().map_or(1.0, |ui| ui.0);
    let still = prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    let speed = prefs
        .as_ref()
        .map_or(1.0, |p| p.all().motion_speed.factor());

    // Where the pointer that pressed is now, and whether it still presses.
    let mut by = 0.0;
    for moved in moves.read() {
        if let Some(pressed) = drag.pressed.as_mut()
            && moved.pointer.id == pressed.pointer
        {
            by += moved.pointer.location().position.y - pressed.at.y;
            pressed.at = moved.pointer.location().position;
        }
    }
    let held = drag.pressed.is_some_and(|pressed| match pressed.pointer {
        PointerId::Touch(id) => touches
            .as_ref()
            .is_some_and(|touches| touches.get_pressed(id).is_some()),
        _ => mouse
            .as_ref()
            .is_some_and(|mouse| mouse.pressed(MouseButton::Left)),
    });

    let Some((children, list, place, mut scroll)) = lists.iter_mut().next() else {
        return;
    };
    // The rows from the top, each with its height: the one it has, or the one
    // it had before it was drawn anew.
    let mut laid: Vec<(Entity, Seen)> = Vec::new();
    let mut top = 0.0;
    for child in children.iter() {
        let Ok((entity, row, node, ..)) = rows.get(child) else {
            continue;
        };
        let before = drag.seen.iter().find(|seen| seen.object == row.object);
        let measured = node.size().y * node.inverse_scale_factor();
        let height = if measured > 0.0 {
            measured
        } else {
            before.map_or(0.0, |seen| seen.height)
        };
        let off = before.map_or(0.0, |seen| seen.top + seen.off - top);
        laid.push((
            entity,
            Seen {
                object: row.object,
                top,
                height,
                off,
            },
        ));
        top += height;
    }
    let scale = list.inverse_scale_factor();
    let view = list.size().y * scale;
    let list_top = place.translation.y * scale - view / 2.0;

    // ---- the press becomes a carry, a scroll, or nothing -------------------
    if let Some(pressed) = drag.pressed.as_mut() {
        let far = pressed.at.distance(pressed.from);
        let touch = pressed.pointer.is_touch();
        if held && drag.carried.is_none() && !pressed.scrolls {
            let rested =
                time.elapsed().saturating_sub(pressed.since) >= crate::ui_button::TOUCH_HOLD;
            let picks = if touch && !pressed.grip {
                rested && far <= crate::ui_button::TOUCH_SLOP
            } else {
                far > SLOP
            };
            if picks && laid.len() > 1 {
                if let Some((_, row)) = laid.iter().find(|(_, row)| row.object == pressed.object) {
                    drag.carried = Some(Carried {
                        object: row.object,
                        grab: pressed.from.y / ui - list_top + scroll.y - row.top,
                        to: usize::MAX,
                    });
                    crate::triggersheet::carry(&mut duel, Some(row.object));
                }
            } else if touch && !pressed.grip && far > crate::ui_button::TOUCH_SLOP {
                pressed.scrolls = true;
            }
        }
        if held && pressed.scrolls && by != 0.0 {
            let next = scrolled(
                scroll.y,
                -by / ui,
                list.size().y,
                list.content_size().y,
                scale,
            );
            if next.to_bits() != scroll.y.to_bits() {
                scroll.y = next;
            }
        }
    }

    // ---- where everything should be ----------------------------------------
    let mut aim: Vec<f32> = vec![0.0; laid.len()];
    let mut gap = None;
    if let (Some(carried), Some(pressed)) = (drag.carried.as_mut(), drag.pressed) {
        let pointer = pressed.at.y / ui - list_top;
        // A sheet drawn anew has no place on the screen for a frame, and
        // nothing can be measured against it.
        let stands = view > 0.0;
        if held && stands {
            let push = if pointer < EDGE {
                (pointer - EDGE).max(-EDGE) / EDGE
            } else if pointer > view - EDGE {
                (pointer - view + EDGE).min(EDGE) / EDGE
            } else {
                0.0
            };
            if push != 0.0 {
                let next = scrolled(
                    scroll.y,
                    push * SCROLL * time.delta_secs(),
                    list.size().y,
                    list.content_size().y,
                    scale,
                );
                if next.to_bits() != scroll.y.to_bits() {
                    scroll.y = next;
                }
            }
        }
        if let Some(from) = laid
            .iter()
            .position(|(_, row)| row.object == carried.object)
        {
            let row = laid[from].1;
            let at = if stands {
                (pointer + scroll.y - carried.grab).clamp(-row.height / 2.0, top - row.height / 2.0)
            } else {
                row.top + row.off
            };
            let middle = at + row.height / 2.0;
            let to = laid
                .iter()
                .enumerate()
                .filter(|(i, (_, other))| *i != from && other.top + other.height / 2.0 < middle)
                .count();
            // The order goes with the row, so the numbers and what they lead
            // to are said as it moves.
            if stands && to != carried.to {
                carried.to = to;
                crate::triggersheet::place(&mut duel, carried.object, to);
            }
            // The rows between its old place and its new one make room.
            let mut slot = 0.0;
            for (i, (_, other)) in laid.iter().enumerate() {
                if i == from {
                    aim[i] = at - row.top;
                    continue;
                }
                let place = if i > from { i - 1 } else { i };
                let shifted = if i > from { -row.height } else { 0.0 };
                aim[i] = if place >= carried.to {
                    shifted + row.height
                } else {
                    slot += other.height;
                    shifted
                };
            }
            gap = Some((slot, row.height));
            laid[from].1.off = aim[from];
        }
    }

    // ---- and one step on the way there --------------------------------------
    let step = crate::hud::motion::exp_step(GLIDE, time.delta_secs() * speed, still);
    for ((entity, row), aim) in laid.iter_mut().zip(aim) {
        let mut off = row.off + (aim - row.off) * step;
        if (off - aim).abs() < 0.3 {
            off = aim;
        }
        row.off = off;
        let Ok((.., mut transform, mut layer)) = rows.get_mut(*entity) else {
            continue;
        };
        let to = Val2::new(Val::ZERO, px(off));
        if transform.translation != to {
            transform.translation = to;
        }
        let over = i32::from(drag.carried.is_some_and(|c| c.object == row.object));
        if layer.0 != over {
            layer.0 = over;
        }
    }
    for (mut node, mut shown) in &mut gaps {
        let want = if gap.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *shown != want {
            *shown = want;
        }
        if let Some((at, height)) = gap
            && (node.top != px(at) || node.height != px(height))
        {
            node.top = px(at);
            node.height = px(height);
        }
    }
    drag.seen = laid.into_iter().map(|(_, row)| row).collect();

    // ---- let go ---------------------------------------------------------------
    if drag.pressed.is_some() && !held {
        let scrolls = drag.pressed.take().is_some_and(|pressed| pressed.scrolls);
        if let Some(carried) = drag.carried.take() {
            crate::triggersheet::place(&mut duel, carried.object, carried.to);
            crate::triggersheet::carry(&mut duel, None);
            drag.spent = 2;
        } else if scrolls {
            drag.spent = 2;
        }
    }
}
