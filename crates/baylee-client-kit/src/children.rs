//! Attaching and dropping children of a retained node that may already be
//! gone when deferred commands apply.
//!
//! Moved out of the table's HUD (`hud.rs`), which re-exports them.

use bevy::prelude::*;

/// Attaches `child` under `parent` if `parent` is still alive when deferred
/// commands apply; otherwise despawns `child` so neither an `Entity despawned`
/// warning nor an orphan UI node is produced when a retained root goes down in
/// the same schedule.
pub fn add_child_if_alive(commands: &mut Commands, parent: Entity, child: Entity) {
    commands.queue(move |world: &mut World| {
        if let Ok(mut entity) = world.get_entity_mut(parent) {
            entity.add_child(child);
        } else if let Ok(orphan) = world.get_entity_mut(child) {
            orphan.despawn();
        }
    });
}

/// Attaches `children` under `parent` if `parent` is still alive; otherwise
/// despawns any surviving `children` without emitting `Entity despawned`.
pub fn add_children_if_alive(commands: &mut Commands, parent: Entity, children: &[Entity]) {
    let kids: Vec<Entity> = children.to_vec();
    commands.queue(move |world: &mut World| {
        if let Ok(mut entity) = world.get_entity_mut(parent) {
            entity.add_children(&kids);
        } else {
            for kid in kids {
                if let Ok(orphan) = world.get_entity_mut(kid) {
                    orphan.despawn();
                }
            }
        }
    });
}

/// Replaces `parent`'s children with `children` if `parent` is still alive;
/// otherwise despawns any surviving `children` without emitting warnings.
pub fn replace_children_if_alive(commands: &mut Commands, parent: Entity, children: &[Entity]) {
    let kids: Vec<Entity> = children.to_vec();
    commands.queue(move |world: &mut World| {
        if let Ok(mut entity) = world.get_entity_mut(parent) {
            entity.replace_children(&kids);
        } else {
            for kid in kids {
                if let Ok(orphan) = world.get_entity_mut(kid) {
                    orphan.despawn();
                }
            }
        }
    });
}

/// Despawns `parent`'s children if `parent` is still alive, silencing races
/// when an ancestor despawned `parent` earlier in the same frame.
pub fn despawn_children_if_alive(commands: &mut Commands, parent: Entity) {
    commands.queue(move |world: &mut World| {
        if let Ok(mut entity) = world.get_entity_mut(parent) {
            entity.despawn_children();
        }
    });
}
