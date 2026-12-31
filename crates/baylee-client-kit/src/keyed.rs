//! Ordered children with stable identities. Like the log's virtual list,
//! the key describes the item, never its position or its current text.

use crate::children::{add_children_if_alive, replace_children_if_alive};
use bevy::prelude::*;
use std::collections::{HashMap, hash_map::Entry};
use std::hash::Hash;

/// Keep one list per container. R holds the painted value and handles to
/// the parts the patch function can change.
pub struct List<K, R> {
    rows: HashMap<K, (Entity, R)>,
    order: Vec<Entity>,
}

impl<K, R> Default for List<K, R> {
    fn default() -> Self {
        Self {
            rows: HashMap::new(),
            order: Vec::new(),
        }
    }
}

impl<K: Eq + Hash, R> List<K, R> {
    /// A mounted row, including its handles.
    pub fn get(&self, key: &K) -> Option<(Entity, &R)> {
        self.rows.get(key).map(|(e, r)| (*e, r))
    }

    /// The order on screen.
    pub fn entities(&self) -> &[Entity] {
        &self.order
    }
}

/// The container belongs to this list alone. Spawn a detached root, patch
/// changed parts of surviving rows, and despawn or reparent departing roots
/// in leave. The first occurrence of a duplicate key wins.
pub fn sync<K: Eq + Hash, R, T>(
    commands: &mut Commands,
    parent: Entity,
    list: &mut List<K, R>,
    items: impl IntoIterator<Item = (K, T)>,
    mut spawn: impl FnMut(&mut Commands, &T) -> (Entity, R),
    mut patch: impl FnMut(&mut Commands, Entity, &mut R, &T),
    mut leave: impl FnMut(&mut Commands, Entity, R),
) {
    let mut next = HashMap::with_capacity(list.rows.len());
    let mut order = Vec::with_capacity(list.order.len());
    for (key, item) in items {
        if let Entry::Vacant(slot) = next.entry(key) {
            let row = if let Some((entity, mut state)) = list.rows.remove(slot.key()) {
                patch(commands, entity, &mut state, &item);
                (entity, state)
            } else {
                spawn(commands, &item)
            };
            order.push(row.0);
            slot.insert(row);
        }
    }
    // A full page loses its first row on every append. Leaving already
    // detaches the old rows. Avoid reparenting every survivor in that case.
    if !list.rows.is_empty() {
        let gone: bevy::ecs::entity::EntityHashSet = list.rows.values().map(|r| r.0).collect();
        list.order.retain(|e| !gone.contains(e));
    }
    for (_, (entity, state)) in list.rows.drain() {
        leave(commands, entity, state);
    }
    if order != list.order {
        if let Some(tail) = order.strip_prefix(list.order.as_slice()) {
            add_children_if_alive(commands, parent, tail);
        } else {
            replace_children_if_alive(commands, parent, &order);
        }
        list.order = order;
    }
    list.rows = next;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorder_patch_append_and_leave_keep_survivors_and_their_children() {
        let mut world = World::new();
        let parent = world.spawn_empty().id();
        let mut list = List::<u8, (u8, Entity)>::default();
        let mut paint = |world: &mut World, values: &[(u8, u8)]| {
            sync(
                &mut world.commands(),
                parent,
                &mut list,
                values.iter().copied(),
                |c, value| {
                    let child = c.spawn_empty().id();
                    (c.spawn_empty().add_child(child).id(), (*value, child))
                },
                |_, _, state, value| state.0 = *value,
                |c, e, _| {
                    c.entity(e).despawn();
                },
            );
            world.flush();
            assert_eq!(
                world.get::<Children>(parent).unwrap().as_ref(),
                list.entities()
            );
            list.get(&2).map(|(e, r)| (e, *r)).unwrap()
        };
        let (second, (_, child)) = paint(&mut world, &[(1, 1), (2, 2)]);
        let first = world.get::<Children>(parent).unwrap()[0];
        let expected = (second, (3, child));
        assert_eq!(paint(&mut world, &[(1, 1), (2, 3), (3, 4)]), expected);
        world.clear_trackers();
        assert_eq!(paint(&mut world, &[(2, 3), (3, 4), (4, 5)]), expected);
        assert!(
            !world
                .entity(second)
                .get_ref::<ChildOf>()
                .unwrap()
                .is_changed()
        );
        assert_eq!(paint(&mut world, &[(3, 4), (2, 3), (2, 5)]), expected);
        assert!(world.get_entity(first).is_err());
        assert_eq!(world.get::<ChildOf>(child).unwrap().parent(), second);
        world.clear_trackers();
        paint(&mut world, &[(3, 4), (2, 3)]);
        assert!(
            !world
                .entity(parent)
                .get_ref::<Children>()
                .unwrap()
                .is_changed()
        );
    }
}
