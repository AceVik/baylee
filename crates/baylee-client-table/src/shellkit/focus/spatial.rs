//! One step of the focus towards a side of the screen
//! (`docs/client/input.md`).
//!
//! `Tab` follows a table a person wrote ([`TabOrder`](super::TabOrder)). A
//! direction needs none: it goes to the drawn [`Stop`] that lies there. Only a
//! controller walks by it. An arrow key does what the screen has it do, and
//! many a sheet scrolls by it.
//!
//! - **What scrolls is a room.** A step looks inside the innermost list first
//!   and leaves it only where nothing lies that way, so a row hidden under a
//!   footer comes before the footer.
//! - **In line comes first.** What lies straight ahead is nearer than what lies
//!   nearer but aside ([`nearest`]).
//! - **Some places walk themselves** ([`Walked`]): the rows of the deck
//!   builder, the cards of a pack, a slider. A controller's direction is an
//!   arrow key there, and where that moved nothing, a step after all.

use baylee_client_core::padmap::{ShellKey, Way};
use bevy::ecs::system::SystemParam;
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use super::{
    Current, OwnArrows, Remembered, Stop, StopQuery, TabTables, WalkerYields, active, entries,
    table_open, visible_stops,
};
use crate::shellkit::controls::Slider;
use baylee_client_kit::scroll::ListScrolled;

/// What a controller asks of the focus.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Steer {
    /// One step this way. A place that walks itself is sent the arrow.
    Step(Way),
    /// To be seen: a button that acts on what has the focus was pressed where
    /// no ring said what that is.
    Show,
}

/// The directions a place reads the arrows for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Along {
    /// All four.
    Both,
    /// Left and right.
    Across,
    /// Up and down.
    Down,
}

impl Along {
    const fn has(self, way: Way) -> bool {
        match self {
            Self::Both => true,
            Self::Across => matches!(way, Way::Left | Way::Right),
            Self::Down => matches!(way, Way::Up | Way::Down),
        }
    }
}

/// What an arrow does at a place that reads the arrows itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Keeps {
    /// It moves the focus. Where it did not, at the end of a list, the step
    /// goes on past it.
    Focus,
    /// It moves a cursor of the place's own, under one stop. The place says
    /// [`Stayed`] at its end, and the step goes on past it.
    Cursor,
    /// It changes a value, which is no sign that nothing was there: another
    /// side or `Tab` leaves the place.
    Value,
}

/// An arrow found the cursor of a place ([`Keeps::Cursor`]) at its end.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stayed;

/// Stops whose screen reads the arrows itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Walked {
    /// Their table.
    pub table: &'static str,
    /// Their names; empty for every one of the table.
    pub ids: &'static [&'static str],
    /// The arrows it reads.
    pub along: Along,
    /// What it does with them.
    pub keeps: Keeps,
}

impl Walked {
    fn walks(&self, stop: Stop, way: Way) -> bool {
        self.table == stop.table
            && (self.ids.is_empty() || self.ids.contains(&stop.id))
            && self.along.has(way)
    }
}

/// Every place that walks itself, as its screen registered it ([`walked`]).
#[derive(Resource, Default, Debug)]
pub struct WalkedPlaces {
    walked: Vec<Walked>,
    /// A table and the stop of it that a first step goes to.
    begins: Vec<(&'static str, &'static str)>,
}

impl WalkedPlaces {
    /// What an arrow of `way` on `stop` does, where its screen reads it. `own`
    /// is what stands on the control: its `OwnArrows`, and that it is a slider.
    fn theirs(&self, own: Option<(bool, bool)>, stop: Stop, way: Way) -> Option<Keeps> {
        let (arrows, slider) = own.unwrap_or_default();
        let place = self.walked.iter().find(|place| place.walks(stop, way));
        match place {
            Some(place) => Some(place.keeps),
            None => (arrows || slider && Along::Across.has(way)).then_some(Keeps::Value),
        }
    }
}

/// Adds `places` to the ones that walk themselves.
pub fn walked(app: &mut App, places: &[Walked]) {
    let mut known = app.world_mut().get_resource_or_init::<WalkedPlaces>();
    for place in places {
        if !known.walked.contains(place) {
            known.walked.push(*place);
        }
    }
}

/// Lets a first step into `table` go to `id`, where `Tab` begins at a control
/// that a controller has a button for.
pub fn begins(app: &mut App, table: &'static str, id: &'static str) {
    let mut known = app.world_mut().get_resource_or_init::<WalkedPlaces>();
    known.begins.push((table, id));
}

/// How much a step ahead counts against one aside: a stop a little aside but
/// near is where a person looks next, one far aside is not.
const AHEAD: f32 = 13.0;

/// The one of `spots` that lies `way` of `from`: straight ahead if anything
/// does, and then the nearest.
#[must_use]
pub fn nearest<T: Copy>(from: Rect, way: Way, spots: &[(T, Rect)]) -> Option<T> {
    // Turned so that every direction is "to the right".
    let turned = |r: Rect| match way {
        Way::Right => r,
        Way::Left => Rect::new(-r.max.x, r.min.y, -r.min.x, r.max.y),
        Way::Down => Rect::new(r.min.y, r.min.x, r.max.y, r.max.x),
        Way::Up => Rect::new(-r.max.y, r.min.x, -r.min.y, r.max.x),
    };
    let from = turned(from);
    // What lies in a control, like the eye in a password's field, is on the
    // side of it that it is drawn at, and the field on the other side of it.
    let holds = |a: &Rect, b: &Rect| a.contains(b.min) && a.contains(b.max);
    let ahead = |r: &Rect| {
        if holds(&from, r) || holds(r, &from) {
            from.center().x < r.center().x
        } else {
            (from.min.x < r.min.x || from.max.x <= r.min.x) && from.max.x < r.max.x
        }
    };
    let far = |r: &Rect| {
        let major = (r.min.x - from.max.x).max(0.0);
        let minor = from.center().y - r.center().y;
        AHEAD * major * major + minor * minor
    };
    let in_line = |r: &Rect| r.min.y < from.max.y && from.min.y < r.max.y;
    spots
        .iter()
        .map(|(spot, r)| (*spot, turned(*r)))
        .filter(|(_, r)| ahead(r))
        .min_by(|(_, a), (_, b)| in_line(b).cmp(&in_line(a)).then(far(a).total_cmp(&far(b))))
        .map(|(spot, _)| spot)
}

/// Where `control` is seen in `list` once that has been scrolled to it.
fn brought_into(list: Rect, control: Rect) -> Rect {
    let by = (list.min - control.min).max(Vec2::ZERO) + (list.max - control.max).min(Vec2::ZERO);
    Rect::from_corners(control.min + by, control.max + by).intersect(list)
}

/// Where the stops stand and what they scroll in.
#[derive(SystemParam)]
pub struct Room<'w, 's> {
    boxes: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform)>,
    parents: Query<'w, 's, &'static ChildOf>,
    lists: Query<'w, 's, (&'static Node, &'static mut ScrollPosition)>,
}

impl Room<'_, '_> {
    /// What one of the display's own pixels is in the interface's.
    pub(crate) fn logical(&self, entity: Entity) -> f32 {
        self.boxes
            .get(entity)
            .map_or(1.0, |(node, _)| node.inverse_scale_factor())
    }

    /// Where an entity is drawn, in the display's own pixels.
    pub(crate) fn rect(&self, entity: Entity) -> Option<Rect> {
        let (node, at) = self.boxes.get(entity).ok()?;
        (node.size().min_element() > 0.0)
            .then(|| Rect::from_center_size(at.translation, node.size()))
    }

    /// The lists an entity stands in, the innermost first.
    fn lists(&self, entity: Entity) -> Vec<Entity> {
        self.parents
            .iter_ancestors(entity)
            .filter(|above| {
                self.lists.get(*above).is_ok_and(|(node, _)| {
                    node.overflow.y == OverflowAxis::Scroll
                        || node.overflow.x == OverflowAxis::Scroll
                })
            })
            .collect()
    }

    /// The step from `from`, first within its innermost list.
    pub(crate) fn step<T>(&self, from: Entity, way: Way, stops: &[(Entity, T)]) -> Option<Entity> {
        let start = self.rect(from)?;
        let around = self.lists(from);
        let placed: Vec<(Entity, Rect, Vec<Entity>)> = stops
            .iter()
            .filter(|(stop, _)| *stop != from)
            .filter_map(|(stop, _)| Some((*stop, self.rect(*stop)?, self.lists(*stop))))
            .collect();
        // Each list in turn, and then the whole screen.
        for room in around.iter().copied().map(Some).chain([None]) {
            let depth = room.map(|room| around.iter().position(|list| *list == room));
            // The start as the outer room sees it: where it stands once its
            // lists have been scrolled to it.
            let inner = depth
                .flatten()
                .map_or(around.as_slice(), |at| &around[..at]);
            let seen = inner.iter().fold(start, |seen, list| {
                self.rect(*list)
                    .map_or(seen, |list| brought_into(list, seen))
            });
            let spots: Vec<(Entity, Rect)> = placed
                .iter()
                .filter(|(_, _, lists)| {
                    // What the inner lists hold was asked already.
                    room.is_none_or(|room| lists.contains(&room))
                        && !inner.iter().any(|list| lists.contains(list))
                })
                .filter_map(|(stop, rect, lists)| {
                    // Of what stands in another list, only what it shows.
                    let shown = lists
                        .iter()
                        .take_while(|list| Some(**list) != room)
                        .filter(|list| !around.contains(list))
                        .try_fold(*rect, |rect, list| {
                            let both = rect.intersect(self.rect(*list)?);
                            (!both.is_empty()).then_some(both)
                        })?;
                    Some((*stop, shown))
                })
                .collect();
            if let Some(found) = nearest(seen, way, &spots) {
                return Some(found);
            }
        }
        None
    }

    /// Scrolls every list `entity` stands in until it is seen.
    pub(crate) fn reveal(&mut self, entity: Entity, moved: &mut MessageWriter<ListScrolled>) {
        for list in self.lists(entity) {
            let (Ok(control), Ok(view)) = (self.boxes.get(entity), self.boxes.get(list)) else {
                continue;
            };
            let by = super::out_of_view(control, view);
            if by == 0.0 {
                continue;
            }
            if let Ok((_, mut scroll)) = self.lists.get_mut(list) {
                scroll.y = (scroll.y + by).max(0.0);
                moved.write(ListScrolled { list, y: scroll.y });
            }
        }
    }
}

/// An arrow key was sent to a place that walks itself: from which stop, and
/// for how many more frames its answer is waited for.
#[derive(Clone, Copy, Debug)]
pub(super) struct Waiting {
    way: Way,
    from: Stop,
    frames: u8,
    keeps: Keeps,
}

/// Long enough for the key to arrive in the next frame and for the screen to
/// draw what it moved to.
const ANSWERS_IN: u8 = 3;

/// Who has the arrows.
#[derive(SystemParam)]
pub struct Around<'w> {
    tables: Res<'w, TabTables>,
    places: Res<'w, WalkedPlaces>,
    yields: Res<'w, WalkerYields>,
    phase: Option<Res<'w, State<crate::DuelPhase>>>,
    outside: Option<Res<'w, crate::outside::OuterKeys>>,
}

impl Around<'_> {
    /// The table a step goes through. `None` where the walker has no say: a
    /// screen's own editor or the chat has the keys, or a page over the duel
    /// that walks itself.
    fn order(&self, drawn: &[(Entity, Stop)]) -> Option<&'static super::TabOrder> {
        let outside = self.outside.as_deref();
        if self.yields.0 || outside.is_some_and(|outside| outside.chat || outside.chat_buttons) {
            return None;
        }
        let open = table_open(self.phase.as_deref(), outside);
        active(drawn, &self.tables).filter(|order| order.modal || open)
    }

    /// The stops a step may lead to: the sheet's own, or everything drawn while
    /// no sheet stands.
    fn near(&self, order: &super::TabOrder, drawn: &[(Entity, Stop)]) -> Vec<(Entity, Stop)> {
        drawn
            .iter()
            .copied()
            .filter(|(_, other)| {
                if order.modal {
                    other.table == order.name
                } else {
                    self.tables
                        .table(other.table)
                        .is_some_and(|table| !table.modal)
                }
            })
            .collect()
    }
}

/// Takes the steps that were asked for.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn steer(
    (mut asked, mut stayed): (MessageReader<Steer>, MessageReader<Stayed>),
    stops: StopQuery<'_, '_>,
    current: Query<&Current>,
    own: Query<(Has<OwnArrows>, Has<Slider>)>,
    around: Around,
    mut room: Room,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
    mut remembered: ResMut<Remembered>,
    mut keys: ResMut<crate::pad::shell::PadKeys>,
    mut moved: MessageWriter<ListScrolled>,
    mut waiting: Local<Option<Waiting>>,
) {
    let mut asks: Vec<Steer> = asked.read().copied().collect();
    let at_end = stayed.read().count() > 0;
    if asks.is_empty() && waiting.is_none() {
        return;
    }
    let drawn = visible_stops(&stops);
    let Some(order) = around.order(&drawn) else {
        *waiting = None;
        for asked in asks {
            keys.press(match asked {
                Steer::Step(way) => ShellKey::Arrow(way),
                Steer::Show => ShellKey::Enter,
            });
        }
        return;
    };
    // Under a sheet that has just opened, what had the focus is behind it, and
    // no step begins there.
    let here = focus
        .get()
        .and_then(|f| drawn.iter().copied().find(|(entity, _)| *entity == f))
        .filter(|(_, stop)| !order.modal || stop.table == order.name);
    let mut past = false;
    if let Some(mut wait) = waiting.take()
        && here.is_some_and(|(_, stop)| stop == wait.from)
    {
        wait.frames -= 1;
        past = match wait.keeps {
            Keeps::Cursor => at_end,
            Keeps::Focus | Keeps::Value => wait.frames == 0,
        };
        if past {
            asks.insert(0, Steer::Step(wait.way));
        } else if wait.frames > 0 {
            *waiting = Some(wait);
        }
    }
    for ask in asks {
        let Some((entity, stop)) = here else {
            // Nothing has the focus yet: the place `Tab` begins at.
            let entries = entries(order, &drawn, &current);
            let begins =
                |(_, stop): &&(Entity, Stop)| around.places.begins.contains(&(stop.table, stop.id));
            if let Some((first, stop)) = entries.iter().find(begins).or(entries.first()) {
                focus.set(*first, FocusCause::Navigated);
                remembered.0 = Some(*stop);
                visible.0 = true;
            }
            return;
        };
        // The first press after a mouse shows where the focus is, and no more:
        // a player who cannot see it would move or press they know not what.
        if !visible.0 {
            visible.0 = true;
            return;
        }
        let Steer::Step(way) = ask else { continue };
        let theirs = around.places.theirs(own.get(entity).ok(), stop, way);
        if let Some(keeps) = theirs
            && !past
        {
            keys.press(ShellKey::Arrow(way));
            *waiting = (keeps != Keeps::Value).then_some(Waiting {
                way,
                from: stop,
                frames: ANSWERS_IN,
                keeps,
            });
            continue;
        }
        let near = around.near(order, &drawn);
        if let Some(next) = room.step(entity, way, &near) {
            focus.set(next, FocusCause::Navigated);
            remembered.0 = near.iter().find(|(e, _)| *e == next).map(|(_, stop)| *stop);
            room.reveal(next, &mut moved);
        }
        // One step a frame: the next is taken from where this one led.
        return;
    }
}

/// Where each drawn stop of the active table leads, in the order of
/// [`Way::ALL`], for the tests of every screen: what no step leads to, a
/// controller cannot reach. A direction that a control keeps for its own value
/// leads nowhere, as it does for the player.
#[cfg(any(test, feature = "test-support", feature = "dev-control"))]
pub fn leads(
    stops: StopQuery<'_, '_>,
    own: Query<(Has<OwnArrows>, Has<Slider>)>,
    around: Around,
    room: Room,
) -> Vec<(Stop, [Option<Stop>; 4])> {
    let drawn = visible_stops(&stops);
    let Some(order) = around.order(&drawn) else {
        return Vec::new();
    };
    let near = around.near(order, &drawn);
    let named = |entity: Entity| near.iter().find(|(e, _)| *e == entity).map(|(_, s)| *s);
    near.iter()
        .filter(|(entity, _)| room.rect(*entity).is_some())
        .map(|(entity, stop)| {
            let own = own.get(*entity).ok();
            let to = Way::ALL.map(|way| {
                if around.places.theirs(own, *stop, way) == Some(Keeps::Value) {
                    return None;
                }
                room.step(*entity, way, &near).and_then(named)
            });
            (*stop, to)
        })
        .collect()
}

#[cfg(test)]
mod tests;
