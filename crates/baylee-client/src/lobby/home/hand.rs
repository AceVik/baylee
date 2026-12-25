//! The pointer on the two tables: which thing it is on, which it holds down,
//! and the press that lets go of the same thing again.
//!
//! One node takes the pointer for a whole table, and the core says what lies
//! under it (`Thing::at`). A press belongs to the thing it went down on, not
//! to a node: it is answered when it comes up on the same thing, however far
//! the pointer went in between and whatever was drawn anew meanwhile.

use super::light::{Heat, Held};
use super::places::{self, On, Ways};
use super::sounds::Sounds;
use super::{Home, Said};
use crate::lobby::press::Cx;
use crate::lobby::{LobbyState, Mailbox, Press, Scrolled};
use crate::shellkit::focus::Stop;
use crate::shellkit::pointer::Clickable;
use baylee_client_core::lobby::home::{Fit, Thing, View};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::{PointerAction, PointerId, PointerInput};
use bevy::prelude::*;

/// The node that takes the pointer for both tables.
#[derive(Component)]
pub(super) struct TableTop;

/// A line of words on a thing that has a way of its own, inside the thing's.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Way(pub(super) Press);

/// Where a pointer is on a table.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Pointed {
    pub(super) thing: Thing,
    /// The point of the picture, in per cent of the master.
    pub(super) at: (f32, f32),
}

/// The point of the picture that lies this far from the node's middle, in
/// shares of its size.
fn on_the_picture(fit: &Fit, from_the_middle: Vec2) -> (f32, f32) {
    fit.on_the_picture((
        (from_the_middle.x + 0.5) * fit.window.0,
        (from_the_middle.y + 0.5) * fit.window.1,
    ))
}

/// What lies on the table and can be met there now.
fn met(fit: &Fit, view: View, said: &Said, from_the_middle: Vec2) -> Option<Pointed> {
    let at = on_the_picture(fit, from_the_middle);
    Thing::at(view, at)
        .filter(|thing| said.0.of(*thing).offered())
        .map(|thing| Pointed { thing, at })
}

/// Everything a press may touch.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Doing<'w> {
    state: ResMut<'w, LobbyState>,
    prefs: ResMut<'w, crate::prefs::Prefs>,
    scrolled: ResMut<'w, Scrolled>,
    mailbox: Res<'w, Mailbox>,
    settings: Option<ResMut<'w, crate::settings::ClientSettings>>,
    ways: Res<'w, Ways>,
    focus: Option<ResMut<'w, InputFocus>>,
    visible: Option<ResMut<'w, InputFocusVisible>>,
}

/// What holds the whole lobby still for a moment.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Still<'w> {
    motion: Option<Res<'w, crate::lobby::front::FrontMotion>>,
    entrance: Option<Res<'w, crate::lobby::entrance::Entrance>>,
    journey: Option<Res<'w, crate::arrival::Journey>>,
}

impl Still<'_> {
    fn now(&self) -> bool {
        self.motion.as_ref().is_some_and(|m| m.moving())
            || self.entrance.as_ref().is_some_and(|e| e.active())
            || self.journey.as_ref().is_some_and(|j| j.active())
    }
}

/// Whether something is unfolded over the table: a press beside it closes it
/// and is no press on what lies there.
pub(super) fn covered(state: &LobbyState) -> bool {
    state.header_menu.is_some() || state.menu.is_some() || state.front_menu
}

/// What one pointer is on: a thing by the table itself, or by a line of words
/// on it that has a way of its own.
type Under = Option<(Pointed, Option<Press>)>;

/// Follows the pointer: hover, going down, coming up.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn follow(
    (home, said): (Res<Home>, Res<Said>),
    hover: Option<Res<HoverMap>>,
    mut inputs: MessageReader<PointerInput>,
    tops: Query<(), With<TableTop>>,
    lines: Query<(&On, &Way)>,
    stops: Query<(Entity, &On), With<Stop>>,
    parents: Query<&ChildOf>,
    still: Still,
    mut heat: ResMut<Heat>,
    mut doing: Doing,
) {
    let heat = heat.bypass_change_detection();
    let table = home.fit.filter(|_| home.table() && !covered(&doing.state));
    let was = heat.pointed;
    let under = |pointer: &PointerId| -> Under {
        let fit = table.as_ref()?;
        let hits = hover.as_deref()?.get(pointer)?;
        hits.iter().find_map(|(entity, hit)| {
            if tops.contains(*entity) {
                let from = hit.position?.truncate();
                return met(fit, home.view, &said, from).map(|on| (on, None));
            }
            let (on, way) =
                std::iter::successors(Some(*entity), |e| parents.get(*e).ok().map(ChildOf::parent))
                    .find_map(|e| lines.get(e).ok())?;
            // It lies on its thing: the pointer has not left that.
            let light = on.0.light();
            let on = was.filter(|was| was.thing == on.0).unwrap_or(Pointed {
                thing: on.0,
                at: (light.x, light.y),
            });
            Some((on, Some(way.0)))
        })
    };
    let shut = still.now();
    for input in inputs.read() {
        match input.action {
            PointerAction::Press(PointerButton::Primary) => {
                heat.held = None;
                let Some((on, way)) = under(&input.pointer_id).filter(|_| !shut) else {
                    continue;
                };
                let thing = on.thing;
                let answers = places::answers(thing, said.0.of(thing));
                heat.held = Some(Held {
                    pointer: input.pointer_id,
                    thing,
                    press: way.or_else(|| {
                        answers
                            .then(|| places::press_on(thing, &doing.state, &doing.ways))
                            .flatten()
                    }),
                });
                doing.focus_on(stops.iter().find(|(_, of)| of.0 == thing));
                if way.is_none() && !answers {
                    heat.refuse(thing);
                    heat.sounds = Some(Sounds::Refuses);
                }
            }
            PointerAction::Release(PointerButton::Primary) => {
                let Some(held) = heat.held.filter(|h| h.pointer == input.pointer_id) else {
                    continue;
                };
                heat.held = None;
                // A finger that is gone was last where it was.
                let on = if hover
                    .as_deref()
                    .is_some_and(|map| map.contains_key(&held.pointer))
                {
                    under(&held.pointer).map(|(on, _)| on.thing)
                } else {
                    was.map(|on| on.thing)
                };
                if on == Some(held.thing)
                    && !shut
                    && let Some(press) = held.press
                {
                    heat.sounds = Some(Sounds::Opens(held.thing));
                    doing.press(press);
                }
            }
            PointerAction::Cancel => heat.held = None,
            _ => {}
        }
    }
    if table.is_none() || shut {
        heat.held = None;
    }
    let held = heat.held.map(|held| held.pointer);
    heat.hand = table.as_ref().zip(hover.as_deref()).and_then(|(fit, map)| {
        let hits = map.values().flat_map(|hits| hits.iter());
        let mut tops = hits.filter(|(entity, _)| tops.contains(**entity));
        let from = tops.next()?.1.position?.truncate();
        Some(on_the_picture(fit, from))
    });
    heat.pointed = hover.as_deref().and_then(|map| {
        map.keys()
            // A finger that is not down is nowhere.
            .filter(|pointer| !pointer.is_touch() || held == Some(**pointer))
            .find_map(under)
            .map(|(on, _)| on)
    });
}

impl Doing<'_> {
    /// The keys go on from where the pointer went down, and hide until they
    /// are used.
    fn focus_on(&mut self, stop: Option<(Entity, &On)>) {
        let (Some((stop, _)), Some(focus)) = (stop, self.focus.as_mut()) else {
            return;
        };
        if focus.get() != Some(stop) {
            focus.set(stop, FocusCause::Pressed);
        }
        if let Some(visible) = self.visible.as_mut().filter(|v| v.0) {
            visible.0 = false;
        }
    }

    /// Does what a press does.
    fn press(&mut self, press: Press) {
        crate::lobby::clicks::run(
            press,
            Cx {
                state: &mut self.state,
                prefs: &mut self.prefs,
                scrolled: &mut self.scrolled,
                mailbox: &self.mailbox,
                settings: &mut self.settings,
            },
        );
    }
}

/// The pointer is a hand over what a press answers.
pub(super) fn shape(
    mut commands: Commands,
    said: Res<Said>,
    heat: Res<Heat>,
    tops: Query<(Entity, Has<Clickable>), With<TableTop>>,
) {
    let answers = heat
        .pointed
        .is_some_and(|on| places::answers(on.thing, said.0.of(on.thing)));
    for (top, is) in &tops {
        if answers && !is {
            commands.entity(top).insert(Clickable);
        } else if !answers && is {
            commands.entity(top).remove::<Clickable>();
        }
    }
}
