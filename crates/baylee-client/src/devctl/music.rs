//! Audition every suite/movement through the real persistent audio player,
//! and the recorded soundtrack's scenes and stingers.
use baylee_client_core::music::{Movement, SampleSet, Scene, Stinger, Theme};
use bevy::prelude::*;
use std::sync::atomic::{AtomicU8, Ordering};

/// Keep `"adventure":true` for the town. Desktop auditions can also
/// name a zone directly, for example `"adventure":"Gorge"`.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Adventure {
    Enabled(bool),
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    Zone(baylee_world_protocol::Zone),
}

impl Adventure {
    fn scene(self) -> Option<Scene> {
        match self {
            Self::Enabled(enabled) => enabled.then_some(Scene::Adventure),
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            Self::Zone(zone) => Some(crate::music::AdventureMix::place_for(zone).into()),
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview {
    theme: Theme,
    movement: Movement,
    #[serde(default)]
    samples: SampleSet,
    /// Play the recorded soundtrack's bed for this movement instead.
    #[serde(default)]
    recorded: bool,
    /// The Tower's scene (a lobby movement only): the Tower's bed.
    #[serde(default)]
    tower: bool,
    /// The Adventure world uses the lobby movement with its own recording.
    #[serde(default)]
    adventure: Option<Adventure>,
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
        Ok(preview) => {
            let mut request = preview.movement.request(preview.theme);
            request.samples = preview.samples;
            request.recorded = preview.recorded && baylee_client_core::music::RECORDED;
            if let Some(scene) = preview.adventure.and_then(Adventure::scene) {
                if preview.tower || request.scene != Scene::Lobby {
                    return serde_json::json!({"error":"adventure requires the lobby movement without tower"}).to_string();
                }
                request.scene = scene;
            }
            if preview.tower && request.scene == Scene::Lobby {
                request.scene = Scene::Tower;
            }
            request.stingers = STINGERS.load(Ordering::Relaxed);
            if let Some(kind) = preview.stinger {
                request.stingers = STINGERS.fetch_add(1, Ordering::Relaxed).wrapping_add(1) & 7;
                request.stinger_epic = kind == Stinger::Epic;
            }
            commands.insert_resource(crate::music::Audition(request));
            serde_json::json!({"ok":true,"theme":preview.theme,"movement":preview.movement,
                "samples":preview.samples,"recorded":request.recorded,"scene":format!("{:?}", request.scene),
                "stinger":preview.stinger,
                "recorded_source_rate":44100,"synthesis_rate":48000,"rate":baylee_client_core::music::RATE})
            .to_string()
        }
        Err(error) => serde_json::json!({"error":error.to_string()}).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::Audition;

    #[test]
    fn preview_the_town_until_the_director_resumes() {
        let mut world = World::new();
        let mut send = |body: &str| {
            let reply = preview(body, &mut world.commands());
            world.flush();
            let scene = world.get_resource::<Audition>().map(|a| a.0.scene);
            (
                serde_json::from_str::<serde_json::Value>(&reply).unwrap(),
                scene,
            )
        };
        let (reply, scene) =
            send(r#"{"theme":"ember","movement":"lobby","recorded":true,"adventure":true}"#);
        assert_eq!(scene, Some(Scene::Adventure));
        assert_eq!(reply["scene"], "Adventure");
        assert_eq!(reply["recorded"], baylee_client_core::music::RECORDED);
        for invalid in [
            r#"{"theme":"ember","movement":"lobby","tower":true,"adventure":true}"#,
            r#"{"theme":"ember","movement":"combat","adventure":true}"#,
            r#"{"theme":"ember","movement":"lobby","adventure":"Unknown"}"#,
        ] {
            let (reply, scene) = send(invalid);
            assert!(reply["error"].is_string());
            assert_eq!(scene, Some(Scene::Adventure));
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        for zone in baylee_world_protocol::Zone::ALL {
            let body = serde_json::json!({
                "theme":"ember", "movement":"lobby", "recorded":true, "adventure":zone
            });
            let (reply, scene) = send(&body.to_string());
            assert_eq!(reply["ok"], true);
            assert_eq!(
                scene,
                Some(crate::music::AdventureMix::place_for(zone).into())
            );
        }
        assert_eq!(send(r#"{"auto":true}"#).1, None);
    }
}
