//! Rows that move: one carried under the pointer or a finger, the others
//! making room for it, and every row gliding to its new place when the order
//! changes by any other way.
//!
//! The rows' nodes are laid out once for an order and moved by their
//! `UiTransform` until it changes, so a drag never rebuilds the sheet. On the
//! rebuild after a drop each new row starts from where the old one was seen.

use super::lines::{TriggerFade, TriggerVeil};
use super::{GAP, PLATE_RADIUS, SIDE, SOFT, TriggerBody, TriggerRow};
use crate::hud::scrolled;
use crate::hud::tray::{TrayBand, TrayPanel, TrayScroll};
use baylee_client_core::triggerorder::sheet::Page;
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
/// The rate at which rows glide: there in about 140 ms.
const GLIDE: f32 = 21.0;
/// How long the list rests before it settles on a whole row.
const SETTLES: Duration = Duration::from_millis(160);
/// How long a page takes to give way to another.
const TURNS: f32 = 0.14;
/// How long the sheet points at the rule it offers, once.
const GLOWS: f32 = 1.8;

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
    /// The height of the whole rows that fit, where not all of them do.
    snap: Option<f32>,
    /// Where the list was scrolled to, and since when it rests there.
    rests: (f32, Duration),
    /// The page that stood last, and how thick the veil over the next is.
    page: Page,
    veil: f32,
    /// How long the offered rule has been pointed at.
    glow: f32,
}

impl TriggerDrag {
    /// The height the list of rows is held to, so that none is cut.
    #[must_use]
    pub const fn snap(&self) -> Option<f32> {
        self.snap
    }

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

/// Spawns the gap, hidden until a row is carried: a place as wide as a row's
/// card, thinly drawn.
pub(super) fn spawn_gap(commands: &mut Commands, list: Entity, look: super::Look) {
    let beside = if look.outlook > 0.0 {
        look.outlook + GAP
    } else {
        0.0
    };
    let gap = commands
        .spawn((
            TriggerGap,
            Node {
                position_type: PositionType::Absolute,
                left: look.px(SIDE + look.rail() + GAP),
                right: look.px(SIDE + beside),
                height: px(0),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(look.px(PLATE_RADIUS)),
                ..default()
            },
            BorderColor::all(SOFT.with_alpha(0.5)),
            BackgroundColor(super::PLATE.with_alpha(0.03)),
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
        &'static mut Node,
    ),
    (With<TrayScroll>, Without<TriggerRow>, Without<TriggerGap>),
>;

/// The gap a carried row would be put into.
type Gap<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, &'static mut Visibility),
    (With<TriggerGap>, Without<TriggerRow>),
>;

/// The shades at the list's two edges.
type Fades<'w, 's> = Query<
    'w,
    's,
    (&'static TriggerFade, &'static mut Visibility),
    (Without<TriggerGap>, Without<TriggerRow>),
>;

/// What stands round the rows and follows them.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Around<'w, 's> {
    bodies: Query<'w, 's, (&'static ComputedNode, &'static ChildOf), With<TriggerBody>>,
    panels: Query<'w, 's, (&'static ComputedNode, &'static ChildOf), With<TrayPanel>>,
    bands: Query<'w, 's, &'static ComputedNode, With<TrayBand>>,
    fades: Fades<'w, 's>,
    veils: Query<'w, 's, &'static mut BackgroundColor, With<TriggerVeil>>,
    glows: Query<
        'w,
        's,
        &'static mut BorderColor,
        (With<super::foot::TriggerGlow>, Without<TriggerVeil>),
    >,
}

impl Around<'_, '_> {
    /// The room the band leaves the rows, whatever they are held to now.
    fn room(&self) -> Option<f32> {
        let (body, of) = self.bodies.iter().next()?;
        let (panel, of) = self.panels.get(of.parent()).ok()?;
        let band = self.bands.get(of.parent()).ok()?;
        let scale = panel.inverse_scale_factor();
        let bars = panel.size().y - body.size().y;
        (panel.size().y > 0.0).then(|| (band.size().y - bars) * scale)
    }

    /// The fades at the edges, the veil between two pages, and the light on
    /// the rule the sheet offers.
    #[allow(clippy::too_many_arguments)] // one frame of three small things
    fn dress(
        &mut self,
        drag: &mut TriggerDrag,
        content: f32,
        view: f32,
        at: f32,
        duel: &crate::Duel,
        delta: f32,
        still: bool,
    ) {
        let page = duel
            .trigger_sheet
            .as_ref()
            .map_or(Page::Rows, |sheet| sheet.desk.page);
        for (fade, mut shown) in &mut self.fades {
            let more = if fade.top {
                at > 1.0
            } else {
                view > 0.0 && content - view - at > 1.0
            };
            let want = if more && page == Page::Rows {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *shown != want {
                *shown = want;
            }
        }
        if drag.page != page {
            drag.page = page;
            drag.veil = 1.0;
        }
        drag.veil = if still {
            0.0
        } else {
            (drag.veil - delta / TURNS).max(0.0)
        };
        let veil = crate::hud::palette::DOCK_GROUND.with_alpha(drag.veil);
        for mut ground in &mut self.veils {
            if ground.0 != veil {
                ground.0 = veil;
            }
        }
        for mut edge in &mut self.glows {
            drag.glow = (drag.glow + delta).min(GLOWS);
            // Up and down once. Held still, it stands quietly lit instead.
            let light = if still {
                0.5
            } else {
                (drag.glow / GLOWS * std::f32::consts::PI).sin()
            };
            let want = BorderColor::all(Color::WHITE.with_alpha(light.max(0.0)));
            if *edge != want {
                *edge = want;
            }
        }
    }
}

/// Holds the list to the whole rows that fit, so that none is cut in two.
/// Where all of them fit it is as high as they are.
fn fit_whole_rows(
    drag: &mut TriggerDrag,
    around: &mut Around,
    laid: &[(Entity, Seen)],
    list: &mut Mut<Node>,
) {
    if let Some(room) = around.room() {
        let mut whole = 0.0;
        let mut all = true;
        for (_, row) in laid {
            if whole + row.height > room + 0.5 {
                all = false;
                break;
            }
            whole += row.height;
        }
        drag.snap = (!all && whole > 0.0).then_some(whole);
    }
    let want = drag.snap.map_or(Val::Auto, Val::Px);
    if list.max_height != want {
        list.max_height = want;
    }
}

/// Lets a list that was scrolled come to rest on a whole row.
fn settle(
    drag: &mut TriggerDrag,
    laid: &[(Entity, Seen)],
    view: f32,
    busy: bool,
    step: f32,
    now: Duration,
    scroll: &mut Mut<ScrollPosition>,
) {
    let (at, since) = drag.rests;
    if busy || (at - scroll.y).abs() > 0.05 {
        drag.rests = (scroll.y, now);
        return;
    }
    if now.saturating_sub(since) < SETTLES || view <= 0.0 {
        return;
    }
    let content: f32 = laid.iter().map(|(_, row)| row.height).sum();
    let last = (content - view).max(0.0);
    let near = laid
        .iter()
        .map(|(_, row)| row.top.min(last))
        .min_by(|a, b| (a - scroll.y).abs().total_cmp(&(b - scroll.y).abs()))
        .unwrap_or_default();
    let away = near - scroll.y;
    if away.abs() <= 0.05 {
        return;
    }
    let next = if away.abs() < 0.5 {
        near
    } else {
        scroll.y + away * step
    };
    scroll.y = next;
    // Its own steps are no scrolling.
    drag.rests.0 = next;
}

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
    mut around: Around,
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

    let Some((children, list, place, mut scroll, mut list_node)) = lists.iter_mut().next() else {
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
                // Never past the first place or the last, where the list
                // would cut it.
                (pointer + scroll.y - carried.grab).clamp(0.0, (top - row.height).max(0.0))
            } else {
                row.top + row.off
            };
            // A row makes room once the carried one covers half of it, from
            // whichever side it comes.
            let to = laid
                .iter()
                .enumerate()
                .filter(|(i, (_, other))| {
                    let middle = other.top + other.height / 2.0;
                    let edge = if *i > from { at + row.height } else { at };
                    *i != from && middle < edge
                })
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
            // Inside the air a row keeps round its card.
            gap = Some((slot + super::row::AIR, row.height - 2.0 * super::row::AIR));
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
    let still_scrolls = drag.pressed.is_some() || drag.carried.is_some();
    fit_whole_rows(drag, &mut around, &laid, &mut list_node);
    settle(
        drag,
        &laid,
        view,
        still_scrolls,
        step,
        time.elapsed(),
        &mut scroll,
    );
    around.dress(drag, top, view, scroll.y, &duel, time.delta_secs(), still);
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
