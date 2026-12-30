//! A press that outlives the control it landed on.
//!
//! The screens are drawn from their state, and drawn anew when it changes: a
//! message that comes in, a field that gives its caret up, the counts on a
//! chat's tabs. Any of it can fall between a button's going down and its
//! coming up. Bevy's click is a release over the *entity* that was pressed,
//! and that entity is gone by then, so the press did nothing and the player
//! pressed again.
//!
//! A control is what it does, not its entity. What does something is named
//! here once per kind ([`know`]; [`Clicks`](super::Clicks) names its own), a
//! press keeps what the control under it does, and a release over a control
//! that does the same is its click: Bevy's own where that arrives, otherwise
//! one raised here on what stands there now, for observers and readers alike.
//!
//! The table's own questions are left out on purpose. *Pass* in the place of
//! an earlier *Pass* answers another question, and a press meant for the
//! first must not answer it.

use super::{GivesWay, Hold, Holds, TouchHelp, UiButton, another_lies_there};
use bevy::ecs::entity::EntityHashMap;
use bevy::ecs::message::MessageCursor;
use bevy::ecs::system::SystemParam;
use bevy::picking::backend::HitData;
use bevy::picking::events::{Pointer, PointerClick};
use bevy::picking::hover::{HoverMap, PreviousHoverMap};
use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use std::any::{Any, TypeId};
use std::marker::PhantomData;
use std::sync::Arc;

/// What a control does. Two controls that do the same are one control.
pub trait Deed: Component + Clone + PartialEq {}
impl<T: Component + Clone + PartialEq> Deed for T {}

type AnyDeed = Arc<dyn Any + Send + Sync>;

/// One kind of deed, for readers that do not know its type.
#[derive(Clone, Copy)]
struct Kind {
    id: TypeId,
    read: fn(&World, Entity) -> Option<AnyDeed>,
    same: fn(&AnyDeed, &AnyDeed) -> bool,
}

#[derive(Resource, Default)]
struct Kinds(Vec<Kind>);

/// Names `T` as what its controls do, so that a press on one of them outlives
/// a redraw. Naming it again changes nothing.
pub fn know<T: Deed>(world: &mut World) {
    let mut kinds = world.get_resource_or_init::<Kinds>();
    let id = TypeId::of::<T>();
    if kinds.0.iter().any(|kind| kind.id == id) {
        return;
    }
    kinds.0.push(Kind {
        id,
        read: |world, entity| {
            let deed = world.get::<T>(entity)?;
            Some(Arc::new(deed.clone()) as AnyDeed)
        },
        same: |a, b| {
            let (a, b) = (a.downcast_ref::<T>(), b.downcast_ref::<T>());
            a.is_some() && a == b
        },
    });
}

/// Lets go of every press held down on something within one of `panels`: what
/// is drawn there next means something else, whatever it looks like.
pub fn forget(world: &mut World, panels: &[Entity]) {
    let Some(mut presses) = world.remove_resource::<Presses>() else {
        return;
    };
    presses.down.retain(|down| {
        !std::iter::successors(Some(down.control.entity), |at| {
            world.get::<ChildOf>(*at).map(ChildOf::parent)
        })
        .any(|at| panels.contains(&at))
    });
    world.insert_resource(presses);
}

/// A system's own word that it reads `T`: [`know`], said when the system is
/// first built.
pub(super) struct Known<T>(PhantomData<fn() -> T>);

impl<T: Deed> FromWorld for Known<T> {
    fn from_world(world: &mut World) -> Self {
        know::<T>(world);
        Self(PhantomData)
    }
}

/// A control, and everything named that it does.
#[derive(Clone)]
struct Control {
    entity: Entity,
    does: Vec<(Kind, AnyDeed)>,
}

impl Control {
    /// The innermost control at or above `hit`. A button that does nothing
    /// named here is no control of ours, and what it lies in is not pressed
    /// through it.
    fn above(world: &World, hit: Entity) -> Option<Self> {
        let kinds = world.get_resource::<Kinds>()?;
        let mut at = Some(hit);
        while let Some(entity) = at {
            let does: Vec<_> = kinds
                .0
                .iter()
                .filter_map(|kind| Some((*kind, (kind.read)(world, entity)?)))
                .collect();
            if !does.is_empty() {
                return Some(Self { entity, does });
            }
            if world.get::<UiButton>(entity).is_some() {
                return None;
            }
            at = world.get::<ChildOf>(entity).map(ChildOf::parent);
        }
        None
    }

    /// The control under the pointer now, and the node of it that was hit.
    fn under(world: &World, hits: &EntityHashMap<HitData>) -> Option<(Entity, Self)> {
        let mut hits: Vec<_> = hits.iter().collect();
        // The topmost first.
        hits.sort_by(|a, b| a.1.depth.total_cmp(&b.1.depth));
        hits.into_iter()
            .find_map(|(hit, _)| Some((*hit, Self::above(world, *hit)?)))
            .filter(|(_, control)| world.get::<InteractionDisabled>(control.entity).is_none())
    }

    fn does_the_same_as(&self, other: &Self) -> bool {
        self.does.len() == other.does.len()
            && self
                .does
                .iter()
                .zip(&other.does)
                .all(|((kind, a), (_, b))| (kind.same)(a, b))
    }
}

struct Down {
    pointer: PointerId,
    since: Instant,
    control: Control,
    last: Location,
    camera: Entity,
}

impl Down {
    /// Bevy can remove a finger before dispatching its release. Prefer
    /// its last hits. If that panel has been replaced too, test the last
    /// position against the new layout, respecting clips and blockers.
    fn at_lift(&self, world: &World) -> EntityHashMap<HitData> {
        use bevy::ui::{CalculatedClip, ComputedUiTargetCamera, UiGlobalTransform, UiStack};
        if let Some(hits) = world
            .get_resource::<PreviousHoverMap>()
            .and_then(|h| h.get(&self.pointer))
            && !hits.is_empty()
            && hits.keys().all(|e| world.entities().contains(*e))
        {
            return hits.clone();
        }
        let mut hits = EntityHashMap::default();
        let Some(stack) = world.get_resource::<UiStack>() else {
            return hits;
        };
        let mut at = self.last.position;
        if let Some(camera) = world.get::<Camera>(self.camera) {
            at *= camera.target_scaling_factor().unwrap_or(1.);
            if let Some(viewport) = camera.physical_viewport_rect() {
                if !viewport.as_rect().contains(at) {
                    return hits;
                }
                at -= viewport.min.as_vec2();
            }
        }
        for &entity in stack.uinodes.iter().rev() {
            let Some(node) = world.get::<ComputedNode>(entity) else {
                continue;
            };
            let Some(transform) = world.get::<UiGlobalTransform>(entity) else {
                continue;
            };
            let camera = world
                .get::<ComputedUiTargetCamera>(entity)
                .and_then(ComputedUiTargetCamera::get);
            if camera.unwrap_or(Entity::PLACEHOLDER) != self.camera
                || !world
                    .get::<InheritedVisibility>(entity)
                    .is_some_and(|v| v.get())
                || node.size() == Vec2::ZERO
                || !node.contains_point(*transform, at)
                || world
                    .get::<CalculatedClip>(entity)
                    .is_some_and(|clip| !clip.contains_point(at))
            {
                continue;
            }
            let pick = world.get::<Pickable>(entity).copied().unwrap_or_default();
            if pick.is_hoverable {
                let depth = f32::from(u16::try_from(hits.len()).unwrap_or(u16::MAX));
                hits.insert(entity, HitData::new(self.camera, depth, None, None));
            }
            if pick.should_block_lower {
                break;
            }
        }
        hits
    }
}

/// The controls held down, and those clicked this frame.
#[derive(Resource, Default)]
pub(super) struct Presses {
    down: Vec<Down>,
    /// The node each click of this frame was sent to, and its control.
    clicked: Vec<(Entity, Control)>,
    /// The clicks followed so far. What is raised here is not taken for
    /// Bevy's own the next frame.
    told: MessageCursor<PointerClick>,
}

impl Presses {
    /// The clicks sent since the last frame's were followed: whose, with
    /// which button, on what.
    pub(super) fn unread(
        &self,
        clicks: &Messages<PointerClick>,
    ) -> Vec<(PointerId, PointerButton, Entity)> {
        let mut told = self.told.clone();
        told.read(clicks)
            .map(|click| (click.pointer.id, click.button, click.entity))
            .collect()
    }

    fn clicked<T: Deed>(&self, node: Entity) -> Option<T> {
        self.clicked
            .iter()
            .filter(|(hit, control)| *hit == node || control.entity == node)
            .flat_map(|(_, control)| &control.does)
            .find_map(|(_, deed)| deed.downcast_ref::<T>())
            .cloned()
    }
}

/// What this frame's clicks were on, for a reader that comes after the screen
/// was drawn anew in the same frame: the node is gone, what it did is not.
#[derive(SystemParam)]
pub struct Clicked<'w, 's> {
    presses: Option<Res<'w, Presses>>,
    nodes: Query<'w, 's, ()>,
}

impl Clicked<'_, '_> {
    /// What the clicked `node`, gone by now, did.
    #[must_use]
    pub fn gone<T: Deed>(&self, node: Entity) -> Option<T> {
        if self.nodes.contains(node) {
            return None;
        }
        self.presses.as_deref()?.clicked(node)
    }

    /// Whether a click on `node` says nothing any more. Bevy sends one to a
    /// button that was drawn anew the frame before; it is not a click beside
    /// the button.
    #[must_use]
    pub fn stale<T: Deed>(&self, node: Entity) -> bool {
        !self.nodes.contains(node) && self.gone::<T>(node).is_none()
    }
}

/// Follows every primary press from the control it lands on to the control
/// it ends on. Runs after Bevy's own dispatch, before any screen's systems.
pub(super) fn follow(
    mut inputs: MessageReader<PointerInput>,
    clicks: Res<Messages<PointerClick>>,
    mut presses: ResMut<Presses>,
    mut commands: Commands,
) {
    let presses = &mut *presses;
    presses.clicked.clear();
    let clicks: Vec<_> = presses
        .told
        .read(&clicks)
        .filter(|click| click.button == PointerButton::Primary)
        .map(|click| (click.pointer.id, click.entity))
        .collect();
    let steps: Vec<_> = inputs
        .read()
        .filter(|input| {
            matches!(
                input.action,
                PointerAction::Press(PointerButton::Primary)
                    | PointerAction::Release(PointerButton::Primary)
                    | PointerAction::Cancel
            ) || (matches!(input.pointer_id, PointerId::Touch(_))
                && matches!(input.action, PointerAction::Move { .. }))
        })
        .cloned()
        .collect();
    if steps.is_empty() && clicks.is_empty() {
        return;
    }
    commands.queue(move |world: &mut World| {
        let told: Vec<_> = clicks
            .iter()
            .filter_map(|(id, node)| Some((*id, *node, Control::above(world, *node)?)))
            .collect();
        for step in steps {
            take(world, &step, &told);
        }
        world.resource_scope(|world, mut presses: Mut<Presses>| {
            presses
                .told
                .clear(world.resource::<Messages<PointerClick>>());
            // Bevy clicks a control out of use too. It did nothing, and it
            // does nothing either once it is gone (`Clicked::gone`).
            let in_use =
                |control: &Control| world.get::<InteractionDisabled>(control.entity).is_none();
            let told = told.into_iter().map(|(_, node, control)| (node, control));
            presses
                .clicked
                .extend(told.filter(|(_, control)| in_use(control)));
        });
    });
}

/// One step of a pointer: down, up or taken back. `told` are the clicks Bevy
/// sent this frame.
fn take(world: &mut World, step: &PointerInput, told: &[(PointerId, Entity, Control)]) {
    let id = step.pointer_id;
    let mut presses = world.resource_mut::<Presses>();
    let held = presses.down.iter().position(|down| down.pointer == id);
    let held = held.map(|at| presses.down.swap_remove(at));
    match step.action {
        PointerAction::Press(_) => {
            if let Some(hits) = world.get_resource::<HoverMap>().and_then(|h| h.get(&id))
                && let Some((hit, control)) = Control::under(world, hits)
            {
                let camera = hits[&hit].camera;
                world.resource_mut::<Presses>().down.push(Down {
                    pointer: id,
                    since: Instant::now(),
                    control,
                    last: step.location.clone(),
                    camera,
                });
            }
        }
        PointerAction::Move { .. } => {
            if let Some(mut held) = held {
                held.last = step.location.clone();
                presses.down.push(held);
            }
        }
        PointerAction::Release(_) => {
            let consumed = |help: &TouchHelp| help.consumed(id);
            if world.get_resource::<TouchHelp>().is_some_and(consumed) {
                return;
            }
            let Some(held) = held else { return };
            let mut hits = world
                .get_resource::<HoverMap>()
                .and_then(|h| h.get(&id))
                .cloned()
                .unwrap_or_default();
            if hits.is_empty() && matches!(id, PointerId::Touch(_)) {
                if held.last.target != step.location.target
                    || held.last.position.distance(step.location.position) > super::TOUCH_SLOP
                {
                    return;
                }
                hits = held.at_lift(world);
            }
            let Some((hit, now)) = Control::under(world, &hits) else {
                return;
            };
            let same = |control: &Control| control.does_the_same_as(&held.control);
            if same(&now) && !told.iter().any(|(by, _, on)| *by == id && same(on)) {
                raise(world, &step.location, hit, now, &held, &hits);
            }
        }
        _ => {}
    }
}

/// Sends the click Bevy did not: to `hit`, a node of the control that stands
/// now where the pressed one did.
fn raise(
    world: &mut World,
    location: &Location,
    hit: Entity,
    control: Control,
    held: &Down,
    hits: &EntityHashMap<HitData>,
) {
    let id = held.pointer;
    let data = hits[&hit].clone();
    let hits = hits.keys().copied();
    let parent = |at| world.get::<ChildOf>(at).map(ChildOf::parent);
    let is_button = |at| world.get::<UiButton>(at).is_some();
    if world.get::<GivesWay>(control.entity).is_some()
        && another_lies_there(control.entity, hits, parent, is_button)
    {
        return;
    }
    // The button drawn anew takes the hold over, or its click would be one
    // nobody pressed for (`pointer_click`).
    let mut button = Some(hit);
    while let Some(at) = button.filter(|at| world.get::<UiButton>(*at).is_none()) {
        button = world.get::<ChildOf>(at).map(ChildOf::parent);
    }
    let mut holds = world.resource_mut::<Holds>();
    let primary = PointerButton::Primary;
    holds
        .0
        .retain(|hold| hold.pointer != id || hold.source != primary);
    if let Some(button) = button {
        holds.0.push(Hold {
            pointer: id,
            source: primary,
            button,
            hit,
        });
    }
    let click = PointerClick {
        entity: hit,
        pointer: Pointer::new(id, location.clone()),
        button: primary,
        hit: data,
        duration: held.since.elapsed(),
        count: 1,
    };
    world.trigger(click.clone());
    world.write_message(click);
    world.resource_mut::<Presses>().clicked.push((hit, control));
}

#[cfg(test)]
mod tests;
