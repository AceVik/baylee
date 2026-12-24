//! Audition the soundtrack's scenes and stingers through the real,
//! continuously playing audio player.
use baylee_client_core::music::{Scene, ScoreRequest, Stinger};
use bevy::prelude::*;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview {
    /// The scene to play: `"Lobby"`, `"Table"`, `"Tower"`, `"Gorge"` …
    scene: Scene,
    /// Fire a stinger over the table's bed: `"call"` or `"epic"`.
    #[serde(default)]
    stinger: Option<Stinger>,
}

/// Each audition's stinger moves the counter on, so the audio side plays it.
static STINGERS: AtomicU8 = AtomicU8::new(0);

pub(super) fn preview(body: &str, commands: &mut Commands) -> String {
    if serde_json::from_str::<serde_json::Value>(body)
        .is_ok_and(|value| value == serde_json::json!({"auto": true}))
    {
        commands.remove_resource::<crate::music::Audition>();
        return "{\"ok\":true,\"auto\":true}".to_string();
    }
    match serde_json::from_str::<Preview>(body) {
        Ok(Preview { scene, stinger }) => {
            let stingers = if stinger.is_some() {
                STINGERS.fetch_add(1, Ordering::Relaxed).wrapping_add(1)
            } else {
                STINGERS.load(Ordering::Relaxed)
            };
            commands.insert_resource(crate::music::Audition(ScoreRequest {
                scene,
                stingers: stingers & 7,
                stinger_epic: stinger == Some(Stinger::Epic),
                opening: 0,
            }));
            serde_json::json!({"ok":true,"scene":scene,"stinger":stinger}).to_string()
        }
        Err(error) => serde_json::json!({"error":error.to_string()}).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::Audition;

    /// Every scene can be auditioned by its name, a stinger moves the
    /// counter on, a wrong name changes nothing, and `auto` hands the music
    /// back to the game.
    #[test]
    fn preview_a_scene_until_the_director_resumes() {
        let mut world = World::new();
        let mut send = |body: &str| {
            let reply = preview(body, &mut world.commands());
            world.flush();
            (
                serde_json::from_str::<serde_json::Value>(&reply).unwrap(),
                world.get_resource::<Audition>().map(|audition| audition.0),
            )
        };
        let (reply, request) = send(r#"{"scene":"Gorge"}"#);
        assert_eq!(reply["ok"], true);
        assert_eq!(request.unwrap().scene, Scene::Gorge);
        let before = request.unwrap().stingers;
        let (_, request) = send(r#"{"scene":"Table","stinger":"epic"}"#);
        let request = request.unwrap();
        assert_eq!(request.scene, Scene::Table);
        assert!(request.stinger_epic);
        assert_eq!(request.stingers, (before + 1) & 7);
        for invalid in [
            r#"{"scene":"Unknown"}"#,
            r#"{"theme":"ember","movement":"lobby"}"#,
        ] {
            let (reply, kept) = send(invalid);
            assert!(reply["error"].is_string());
            assert_eq!(kept, Some(request));
        }
        assert_eq!(send(r#"{"auto":true}"#).1, None);
    }
}
