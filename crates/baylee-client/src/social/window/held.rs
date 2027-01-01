//! The window in the player's hand: its whole head moves it, every edge and
//! corner pulls it, in the lobby and at a table, as the windows of a desktop
//! do. Nothing is drawn for it, the pointer's shape alone says so (owner,
//! 01.01.2027). This device keeps where it was put and how large it was made,
//! for the lobby and for a table by themselves.
//!
//! A [`Panel`] is the window in unscaled interface pixels, measured from the
//! screen's lower-left corner, the corner it is anchored by. [`Limits`] is the
//! room it may take there. What is kept is read through the limits every
//! frame and never written back for a smaller screen.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use crate::settings::{ChatLayout, ChatWindowPlace, ChatWindowSize, ClientSettings};
use crate::shellkit::pointer::{Grabbable, Pullable};
use bevy::picking::events::{PointerClick, PointerDrag, PointerDragEnd};
use bevy::picking::pointer::PointerButton;
use bevy::window::SystemCursorIcon;

/// The air between the window and the edge of its room when it is put there.
const MARGIN: f32 = 12.0;
/// How near an edge of its room the window is drawn to [`MARGIN`].
const SNAP: f32 = 10.0;
/// How deep an edge and a corner reach into the window. Inside, because the
/// window clips what it holds; the controls of its head and rail keep clear.
const EDGE: f32 = 5.0;
const CORNER: f32 = 12.0;
/// How wide a double press on the head makes it.
const WIDE: f32 = 960.0;

/// The window in interface pixels from the screen's lower-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Panel {
    pub(super) left: f32,
    pub(super) bottom: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

/// Where a window may stand, and the least it may measure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limits {
    low: Vec2,
    high: Vec2,
    least: Vec2,
}

impl Limits {
    /// `room` in the screen's pixels, whose y runs down, in a `window` whose
    /// chat is drawn at `zoom`.
    pub(super) fn of(room: Rect, window: Vec2, zoom: f32, layout: ChatLayout) -> Self {
        let zoom = if zoom.is_finite() && zoom > 0.0 {
            zoom
        } else {
            1.0
        };
        let low = Vec2::new(room.min.x, window.y - room.max.y) / zoom;
        let high = (Vec2::new(room.max.x, window.y - room.min.y) / zoom).max(low);
        let least = match layout {
            ChatLayout::Roomy => Vec2::new(400.0, 260.0),
            ChatLayout::Compact => Vec2::new(320.0, 200.0),
            ChatLayout::Dense => Vec2::new(260.0, 140.0),
        };
        Self {
            low,
            high,
            least: least.min(high - low),
        }
    }

    fn room(&self) -> Vec2 {
        self.high - self.low
    }
}

impl Panel {
    /// As large as its room allows and whole inside it. What is not a number
    /// takes the place of `or`.
    fn within(self, limits: &Limits, or: Self) -> Self {
        let clean = |value: f32, or: f32| if value.is_finite() { value } else { or };
        let room = limits.room();
        let width = clean(self.width, or.width).clamp(limits.least.x, room.x);
        let height = clean(self.height, or.height).clamp(limits.least.y, room.y);
        Self {
            left: clean(self.left, or.left).clamp(limits.low.x, limits.high.x - width),
            bottom: clean(self.bottom, or.bottom).clamp(limits.low.y, limits.high.y - height),
            width,
            height,
        }
    }

    /// Carried by `by`, the screen's y running down. Near an edge of its room
    /// it is drawn to the margin every window keeps there.
    fn carried(self, by: Vec2, limits: &Limits) -> Self {
        let snap = |at: f32, size: f32, low: f32, high: f32| {
            let near = |to: f32| (at - to).abs() <= SNAP;
            if near(low + MARGIN) {
                low + MARGIN
            } else if near(high - MARGIN - size) {
                high - MARGIN - size
            } else {
                at
            }
            .clamp(low, (high - size).max(low))
        };
        Self {
            left: snap(self.left + by.x, self.width, limits.low.x, limits.high.x),
            bottom: snap(self.bottom - by.y, self.height, limits.low.y, limits.high.y),
            ..self
        }
    }

    /// One side or two pulled by `by`, the others standing where they stood.
    fn pulled(self, side: Side, by: Vec2, limits: &Limits) -> Self {
        let mut next = self;
        match side.x {
            1 => {
                next.width = (self.width + by.x).clamp(
                    limits.least.x,
                    (limits.high.x - self.left).max(limits.least.x),
                );
            }
            -1 => {
                let right = self.left + self.width;
                next.width = (self.width - by.x)
                    .clamp(limits.least.x, (right - limits.low.x).max(limits.least.x));
                next.left = right - next.width;
            }
            _ => {}
        }
        match side.y {
            1 => {
                next.height = (self.height - by.y).clamp(
                    limits.least.y,
                    (limits.high.y - self.bottom).max(limits.least.y),
                );
            }
            -1 => {
                let top = self.bottom + self.height;
                next.height = (self.height + by.y)
                    .clamp(limits.least.y, (top - limits.low.y).max(limits.least.y));
                next.bottom = top - next.height;
            }
            _ => {}
        }
        next
    }

    /// As tall as its room and wide enough to read in.
    fn grown(self, limits: &Limits) -> Self {
        let room = limits.room() - Vec2::splat(2.0 * MARGIN);
        Self {
            left: self.left,
            bottom: limits.low.y + MARGIN,
            width: self.width.max(WIDE.min(room.x)),
            height: room.y,
        }
        .within(limits, self)
    }

    pub(super) const fn size(self) -> ChatWindowSize {
        ChatWindowSize {
            width: self.width,
            height: self.height,
        }
    }

    const fn place(self) -> ChatWindowPlace {
        ChatWindowPlace {
            left: self.left,
            bottom: self.bottom,
        }
    }
}

/// Which edges a grip pulls: 1 is right and up, -1 left and down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Side {
    x: i8,
    y: i8,
}

impl Side {
    /// The pointer that says which way it gives.
    const fn way(self) -> SystemCursorIcon {
        match (self.x, self.y) {
            (_, 0) => SystemCursorIcon::EwResize,
            (0, _) => SystemCursorIcon::NsResize,
            (1, 1) | (-1, -1) => SystemCursorIcon::NeswResize,
            _ => SystemCursorIcon::NwseResize,
        }
    }
}

/// What a press and a pull on a node do to the window.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grip {
    /// The head carries it.
    Head,
    /// An edge or a corner changes its size.
    Pull(Side),
}

/// The size and the place chosen in one kind of window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Chosen {
    size: Option<ChatWindowSize>,
    at: Option<ChatWindowPlace>,
}

/// The window as it stands and as the player holds it.
#[derive(Resource, Default)]
pub(crate) struct Held {
    /// What was drawn last, and only where it can be held.
    drawn: Option<(Frame, Panel, Limits)>,
    lobby: Chosen,
    table: Chosen,
    /// What is held and where the window stood when it was taken.
    pull: Option<(Grip, Panel)>,
    /// What a double press on the head brings back.
    before: Option<(Frame, Chosen)>,
}

impl Held {
    fn chosen(&self, frame: Frame, settings: Option<&ClientSettings>) -> Chosen {
        let (here, size, at) = if frame == Frame::Table {
            (
                self.table,
                settings.and_then(|s| s.chat_table),
                settings.and_then(|s| s.chat_table_at),
            )
        } else {
            (
                self.lobby,
                settings.and_then(|s| s.chat_window),
                settings.and_then(|s| s.chat_window_at),
            )
        };
        Chosen {
            size: here.size.or(size),
            at: here.at.or(at),
        }
    }

    /// The lobby's window: where the player put it, or in the corner.
    pub(super) fn in_the_lobby(&self, settings: Option<&ClientSettings>, limits: &Limits) -> Panel {
        let kept = self.chosen(Frame::Lobby, settings);
        let or = Panel {
            left: MARGIN,
            bottom: MARGIN,
            width: LOBBY_W,
            height: LOBBY_H,
        };
        panel(kept, or).within(limits, or)
    }

    /// A table's window: where the player put it in `free`, or in the lower
    /// right corner of `beside`, the room the stack leaves.
    pub(super) fn at_a_table(
        &self,
        settings: Option<&ClientSettings>,
        beside: &Limits,
        free: &Limits,
    ) -> Panel {
        let mut kept = self.chosen(Frame::Table, settings);
        kept.size = kept
            .size
            .or_else(|| self.chosen(Frame::Lobby, settings).size);
        let limits = if kept.at.is_some() { free } else { beside };
        let or = Panel {
            left: limits.high.x,
            bottom: limits.low.y,
            width: LOBBY_W,
            height: LOBBY_H,
        };
        panel(kept, or).within(limits, or)
    }

    /// The window was drawn here, or cannot be held where it is.
    pub(super) fn stands(&mut self, drawn: Option<(Frame, Panel, Limits)>) {
        self.drawn = drawn;
    }

    fn keep(
        &mut self,
        frame: Frame,
        size: Option<ChatWindowSize>,
        at: Option<ChatWindowPlace>,
        settings: Option<&mut ClientSettings>,
    ) {
        let here = if frame == Frame::Table {
            &mut self.table
        } else {
            &mut self.lobby
        };
        here.size = size.or(here.size);
        here.at = at.or(here.at);
        if let Some(settings) = settings {
            let (kept_size, kept_at) = if frame == Frame::Table {
                (&mut settings.chat_table, &mut settings.chat_table_at)
            } else {
                (&mut settings.chat_window, &mut settings.chat_window_at)
            };
            *kept_size = size.or(*kept_size);
            *kept_at = at.or(*kept_at);
        }
    }
}

fn panel(kept: Chosen, or: Panel) -> Panel {
    Panel {
        left: kept.at.map_or(or.left, |at| at.left),
        bottom: kept.at.map_or(or.bottom, |at| at.bottom),
        width: kept.size.map_or(or.width, |size| size.width),
        height: kept.size.map_or(or.height, |size| size.height),
    }
}

/// The eight sides, corners last so that they lie over the edges' ends.
const SIDES: [Side; 8] = [
    Side { x: 0, y: 1 },
    Side { x: 0, y: -1 },
    Side { x: 1, y: 0 },
    Side { x: -1, y: 0 },
    Side { x: 1, y: 1 },
    Side { x: -1, y: 1 },
    Side { x: 1, y: -1 },
    Side { x: -1, y: -1 },
];

/// The head as a grip.
pub(super) fn head() -> impl Bundle {
    (Grip::Head, Grabbable::default(), Pickable::default())
}

/// The grips round the window, drawn as nothing.
pub(super) fn grips(commands: &mut Commands) -> Entity {
    let round = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            ZIndex(30),
            Pickable::IGNORE,
        ))
        .id();
    for side in SIDES {
        let corner = side.x != 0 && side.y != 0;
        let deep = zpx(if corner { CORNER } else { EDGE });
        let along = |on: bool| if on { px(0) } else { Val::Auto };
        let grip = commands
            .spawn((
                Grip::Pull(side),
                Pullable {
                    way: side.way(),
                    held: false,
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: along(side.x <= 0),
                    right: along(side.x >= 0),
                    top: along(side.y >= 0),
                    bottom: along(side.y <= 0),
                    width: if side.x == 0 { Val::Auto } else { deep },
                    height: if side.y == 0 { Val::Auto } else { deep },
                    ..default()
                },
                Pickable::default(),
            ))
            .id();
        commands.entity(round).add_child(grip);
    }
    round
}

/// What a press on `entity` holds: itself a grip, or words and a portrait in
/// the head. A button in the head is a press and never a grip.
fn grip_of(
    entity: Entity,
    grips: &Query<&Grip>,
    buttons: &Query<(), With<UiButton>>,
    parents: &Query<&ChildOf>,
) -> Option<Grip> {
    let mut at = entity;
    loop {
        if let Ok(grip) = grips.get(at) {
            return Some(*grip);
        }
        if buttons.contains(at) {
            return None;
        }
        at = parents.get(at).ok()?.parent();
    }
}

/// What tells a grip from a button under the same pointer.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Hands<'w, 's> {
    grips: Query<'w, 's, &'static Grip>,
    buttons: Query<'w, 's, (), With<UiButton>>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl Hands<'_, '_> {
    fn on(&self, entity: Entity) -> Option<Grip> {
        grip_of(entity, &self.grips, &self.buttons, &self.parents)
    }
}

/// Moves and sizes the window by the whole distance of a drag. Releasing it
/// keeps it on this device, once.
#[allow(clippy::too_many_arguments)] // a Bevy system: drag input, geometry and what is kept
pub(super) fn hold(
    drags: Option<MessageReader<PointerDrag>>,
    ends: Option<MessageReader<PointerDragEnd>>,
    clicks: Option<MessageReader<PointerClick>>,
    hands: Hands,
    ui: Res<ChatUi>,
    scale: Option<Res<UiScale>>,
    zoom: Res<super::super::zoom::Zoom>,
    mut held: ResMut<Held>,
    mut settings: Option<ResMut<ClientSettings>>,
) {
    let (Some(mut drags), Some(mut ends)) = (drags, ends) else {
        return;
    };
    let held = &mut *held;
    for drag in drags.read() {
        if drag.button != PointerButton::Primary || !ui.open {
            continue;
        }
        let Some((frame, now, limits)) = held.drawn else {
            continue;
        };
        let (grip, start) = if let Some(pull) = held.pull {
            pull
        } else {
            let Some(grip) = hands.on(drag.entity) else {
                continue;
            };
            *held.pull.insert((grip, now))
        };
        let by = drag.distance / (scale.as_deref().map_or(1.0, |scale| scale.0) * zoom.0);
        held.before = None;
        let (size, at) = match grip {
            Grip::Head => (None, Some(start.carried(by, &limits).place())),
            Grip::Pull(side) => {
                let next = start.pulled(side, by, &limits);
                // Pulled by its free corner a table's window stays beside the
                // stack, wherever that goes.
                let docked = frame == Frame::Table
                    && side.x <= 0
                    && side.y >= 0
                    && held.chosen(frame, settings.as_deref()).at.is_none();
                (Some(next.size()), (!docked).then(|| next.place()))
            }
        };
        held.keep(frame, size, at, settings.as_deref_mut());
    }
    for end in ends.read() {
        if end.button == PointerButton::Primary
            && held.pull.take().is_some()
            && let Some(settings) = settings.as_deref()
        {
            settings.save();
        }
    }
    for click in clicks.into_iter().flat_map(|mut clicks| {
        clicks
            .read()
            .filter(|c| c.count == 2 && c.button == PointerButton::Primary)
            .map(|c| c.entity)
            .collect::<Vec<_>>()
    }) {
        if ui.minimised || hands.on(click) != Some(Grip::Head) {
            continue;
        }
        let Some((frame, now, limits)) = held.drawn else {
            continue;
        };
        let was = held.chosen(frame, settings.as_deref());
        let before = held.before.take().filter(|(at, _)| *at == frame);
        let next = if let Some((_, before)) = before {
            before
        } else {
            let size = Some(now.size());
            held.before = Some((frame, Chosen { size, at: was.at }));
            let grown = now.grown(&limits);
            Chosen {
                size: Some(grown.size()),
                at: Some(grown.place()),
            }
        };
        held.set(frame, next, settings.as_deref_mut());
        if let Some(settings) = settings.as_deref() {
            settings.save();
        }
    }
}

impl Held {
    /// As [`Self::keep`], a missing place taking the window back to where it
    /// stands by itself.
    fn set(&mut self, frame: Frame, to: Chosen, settings: Option<&mut ClientSettings>) {
        let here = if frame == Frame::Table {
            &mut self.table
        } else {
            &mut self.lobby
        };
        *here = to;
        if let Some(settings) = settings {
            if frame == Frame::Table {
                (settings.chat_table, settings.chat_table_at) = (to.size, to.at);
            } else {
                (settings.chat_window, settings.chat_window_at) = (to.size, to.at);
            }
        }
    }
}

/// Tells the pointer what is in the hand (`crate::cursor`).
pub(super) fn show_the_hold(
    held: Res<Held>,
    mut heads: Query<(&Grip, &mut Grabbable)>,
    mut edges: Query<(&Grip, &mut Pullable)>,
) {
    let taken = held.pull.map(|(grip, _)| grip);
    for (grip, mut head) in &mut heads {
        head.set_if_neq(Grabbable {
            held: taken == Some(*grip),
        });
    }
    for (grip, mut edge) in &mut edges {
        let now = Pullable {
            held: taken == Some(*grip),
            ..*edge
        };
        edge.set_if_neq(now);
    }
}

#[cfg(test)]
mod tests;
