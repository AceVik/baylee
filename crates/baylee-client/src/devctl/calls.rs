//! What a call is like right now: `GET /call`. A call between two driven
//! clients is judged by these figures, as nobody listens to it.

use super::{DevControl, Job};
use crate::social::SocialHost;
use crate::social::call::state::Calls;
use bevy::prelude::*;
use serde_json::{Value, json};

/// Requests that wait for [`answer`].
#[derive(Resource, Default)]
pub(super) struct Asked(Vec<Job>);

pub(super) fn install(app: &mut App) {
    app.init_resource::<Asked>()
        .add_systems(Last, answer.run_if(resource_exists::<DevControl>));
}

impl Asked {
    /// Queues one.
    pub(super) fn ask(job: Job, commands: &mut Commands) {
        commands.queue(move |world: &mut World| {
            world.get_resource_or_init::<Self>().0.push(job);
        });
    }
}

fn answer(
    mut asked: ResMut<Asked>,
    calls: Option<Res<Calls>>,
    mut host: Option<ResMut<SocialHost>>,
) {
    if asked.0.is_empty() {
        return;
    }
    let figures = host
        .as_deref_mut()
        .and_then(crate::social::exchange::figures)
        .map_or(Value::Null, |look| figures(&look));
    let calls = calls.as_deref();
    let call = calls.and_then(|calls| calls.call.as_ref());
    let answer = json!({
        "ready": calls.is_some_and(|calls| calls.ready),
        "stage": call.map(|call| format!("{:?}", call.stage)),
        "film": call.map(|call| call.film),
        "seconds": call
            .and_then(|call| call.since)
            .map(|since| since.elapsed().as_secs_f32()),
        "muted": call.map(|call| call.own.muted),
        "pictures": call.map(|call| {
            [&call.own, &call.theirs].map(|side| side.picture.is_some())
        }),
        "still": call.map(|call| call.theirs.held),
        "seen": calls.map(|calls| calls.seen.to_array()),
        "phone": figures,
    })
    .to_string();
    for job in asked.0.drain(..) {
        let _ = job.reply.send(answer.clone());
    }
}

fn flow(flow: Option<baylee_phone::film::Flow>) -> Value {
    flow.map_or(Value::Null, |flow| {
        json!({
            "size": [flow.size.0, flow.size.1],
            "rate": flow.rate,
            "kbit": flow.bits / 1000,
        })
    })
}

fn figures(look: &baylee_phone::Look) -> Value {
    let level = &look.level;
    let film = &look.film;
    let line = look.state.as_ref().map(|state| {
        json!({
            "trip_ms": state.health.trip.map(|trip| trip.as_secs_f32() * 1000.0),
            "loss": state.health.loss,
            "room": state.room,
            "spare": state.spare,
            "given": state.voice.given,
            "invented": state.voice.invented,
            "gaps": state.voice.gaps,
            "waits_ms": state.voice.waiting,
            "theirs_muted": state.theirs.mute,
            "theirs_camera": state.theirs.film,
            "theirs_wants": [u32::from(state.theirs.side) * 16, u32::from(state.theirs.pace)],
            "theirs_late_ms": u32::from(state.theirs.late) * 4,
        })
    });
    json!({
        "relayed": look.relayed,
        "own": level.own,
        "theirs": level.theirs,
        "no_microphone": level.no_heard,
        "no_loudspeaker": level.no_played,
        "dry": level.dry,
        "camera": film.on,
        "without": film.without.map(|why| format!("{why:?}")),
        "rests": film.rests,
        "goes": flow(film.goes),
        "comes": flow(film.comes),
        "took_ms": film.took.as_millis() as u64,
        "line": line,
    })
}
