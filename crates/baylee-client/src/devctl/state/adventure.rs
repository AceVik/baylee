//! A passive view of Adventure for the native driver. The driver uses the
//! same pointer, movement and HUD controls as the player. It receives no
//! player identifiers, invitation details, connection or seat credentials.

use baylee_client_world::{WorldCamera, ground};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::Point;
use bevy::{ecs::system::SystemParam, prelude::*};
use serde_json::{Value, json};

#[derive(SystemParam)]
pub(super) struct Probe<'w, 's> {
    client: Option<Res<'w, WorldClient>>,
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<WorldCamera>>,
}

impl Probe<'_, '_> {
    pub(super) fn read(&self) -> Value {
        let Some(client) = self.client.as_deref().filter(|c| c.phase != Phase::Off) else {
            return Value::Null;
        };
        let mut state = json!({
            "phase": format!("{:?}", client.phase),
            "draft": client.appearance,
            "starter": client.starter,
            "zoom": client.preview_zoom,
            "yaw": client.preview_yaw,
            "dialogue": client.dialogue,
            "conversation": client.conversation,
            "greeting": client.greeting.as_ref().map(|line| &line.de),
        });
        let Some(view) = client
            .view
            .as_deref()
            .filter(|_| client.phase == Phase::Exploring)
        else {
            return state;
        };
        let me = &view.me;
        state["player"] = json!({
            "zone": me.zone,
            "at": me.at,
            "appearance": me.appearance,
            "starter": me.starter,
            "decks": me.decks,
            "met": me.met,
            "gold": me.gold,
            "life": me.current_life(),
            "max_life": me.max_life(),
            "level": me.level(),
            "xp": me.rpg.xp,
            "recovery": me.rpg.recovery,
            "inventory": me.inventory,
            "equipped": me.equipped,
            "active": me.active,
            "completed": me.completed,
            "near_exit": view.exits.iter().any(|exit| baylee_world_protocol::near(me.at, exit.at)),
            "paused": view.paused,
        });
        let Ok((camera, pose)) = self.camera.single() else {
            return state;
        };
        let project = |at: Point, height: f32| {
            camera
                .world_to_viewport(pose, ground(at) + Vec3::Y * height)
                .ok()
                .map(|p| p.to_array())
        };
        // Orthographic ground basis, one metre along each axis. A click
        // can then be computed for any point along a walk, even after zooming.
        state["ground"] = json!({
            "origin": project(Point::default(), 0.0),
            "east": project(Point { x: 10, z: 0 }, 0.0),
            "south": project(Point { x: 0, z: 10 }, 0.0),
            "waypoint": project(view.waypoint(), 1.0),
        });
        state["npcs"] = Value::Array(
            view.npcs
                .iter()
                .map(|npc| json!({"id": npc.id, "screen": project(npc.at, 0.98)}))
                .collect(),
        );
        state
    }
}
