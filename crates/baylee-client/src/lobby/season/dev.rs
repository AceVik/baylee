//! Setting the season's clock, for pictures and tests: `BAYLEE_DEV_NOW` before
//! the client starts, `/season` while it runs. Neither is in a shipped build.

use super::{Clock, Holidays};
use baylee_client_core::season::{Civil, read};
use bevy::prelude::*;

/// Starts at the moment the environment names.
pub(super) fn from_the_environment(time: Res<Time>, mut clock: ResMut<Clock>) {
    let Ok(text) = std::env::var("BAYLEE_DEV_NOW") else {
        return;
    };
    if let Some(now) = read(&text) {
        info!("the season's clock starts at {now}");
        clock.set(Some(now), time.elapsed_secs_f64());
    } else {
        warn!("BAYLEE_DEV_NOW is no time (2026-12-31T23:59:50): {text}");
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Wanted {
    /// The date and time, or nothing for the wall's own.
    at: Option<String>,
    /// Whether the clock is set in front of the player, who then sees the
    /// season change; otherwise the client is as if it had started then.
    #[serde(default)]
    watched: bool,
}

/// `/season {"at":"2026-12-31T23:59:50","watched":true}`; `{}` gives the wall's
/// clock back.
pub(crate) fn set(body: &str, commands: &mut Commands) -> String {
    let wanted = match serde_json::from_str::<Wanted>(body) {
        Ok(wanted) => wanted,
        Err(error) => return serde_json::json!({ "error": error.to_string() }).to_string(),
    };
    let to = match wanted.at.as_deref().map(read) {
        Some(None) => return "{\"error\":\"no such time\"}".to_string(),
        to => to.flatten(),
    };
    commands.queue(move |world: &mut World| turn(world, to, wanted.watched));
    serde_json::json!({ "ok": true, "at": to.map(|to| to.to_string()) }).to_string()
}

fn turn(world: &mut World, to: Option<Civil>, watched: bool) {
    let seconds = world.resource::<Time>().elapsed_secs_f64();
    let mut clock = world.resource_mut::<Clock>();
    clock.set(to, seconds);
    let Some(now) = clock.now(seconds).filter(|_| !watched) else {
        return;
    };
    if let Some(mut holidays) = world.get_resource_mut::<Holidays>() {
        let (ready, frame) = (holidays.ready, holidays.frame);
        *holidays = Holidays::starting(now, None);
        (holidays.ready, holidays.frame) = (ready, frame);
        // The lobby has been there all along: what this moment has is there.
        holidays.follow(now, 0.0, false, true, false);
    }
}
