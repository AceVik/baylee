//! Inject a native touch sample at the same boundary as the window backend.
//! Picking reads the window stream in `First`, the gesture readers and `Touches`
//! read the typed stream, and ended pointers disappear in `Last`. Writing in
//! `pump` (`PreUpdate`) would retire a finger before picking reads its release.
use super::Job;
use bevy::{
    ecs::message::MessageUpdateSystems,
    input::touch::{TouchInput, TouchPhase, Touches},
    picking::PickingSystems,
    prelude::*,
    window::{PrimaryWindow, WindowEvent},
};
use serde::Deserialize;
use std::{
    collections::{BTreeSet, VecDeque},
    sync::mpsc::Sender,
};

const CONTACTS: usize = 10;

#[cfg(test)]
mod tests;

#[derive(Resource, Default)]
struct Queue {
    waiting: VecDeque<Job>,
    active: BTreeSet<u64>,
    delivered: Option<Sender<String>>,
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Queue>()
        .add_message::<TouchInput>()
        .add_systems(
            First,
            deliver
                .after(MessageUpdateSystems)
                .before(PickingSystems::Input),
        )
        .add_systems(Last, acknowledge);
}

pub(super) fn enqueue(commands: &mut Commands, job: Job) {
    commands.queue(move |world: &mut World| {
        if let Some(mut queue) = world.get_resource_mut::<Queue>()
            && queue.waiting.len() < 32
        {
            queue.waiting.push_back(job);
        } else {
            let _ = job
                .reply
                .send(r#"{"error":"touch queue unavailable"}"#.into());
        }
    });
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    phase: Phase,
    id: u64,
    x: f32,
    y: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Phase {
    /// Down in this frame and up in the next: a tap whose length no answer
    /// over the harness's socket adds to.
    Tap,
    Start,
    Move,
    End,
    Cancel,
}

impl Queue {
    fn sample(
        &mut self,
        body: &str,
        primary: Option<(Entity, &Window)>,
        touches: &Touches,
    ) -> Result<TouchInput, &'static str> {
        let (window, size) = primary.ok_or("no primary window")?;
        let Sample { phase, id, x, y } =
            serde_json::from_str(body).map_err(|_| "expected phase, id, x and y")?;
        let position = Vec2::new(x, y);
        // Cancellation must remain possible after a resize.
        if !position.is_finite()
            || (!matches!(phase, Phase::Cancel)
                && (!(0.0..size.width()).contains(&x) || !(0.0..size.height()).contains(&y)))
        {
            return Err("touch outside the primary window");
        }
        let phase = match phase {
            Phase::Start | Phase::Tap => {
                if self.active.len() >= CONTACTS {
                    return Err("too many touch contacts");
                }
                if touches.get_pressed(id).is_some() || !self.active.insert(id) {
                    return Err("touch contact already active");
                }
                TouchPhase::Started
            }
            _ if !self.active.contains(&id) => return Err("unknown touch contact"),
            Phase::Move => TouchPhase::Moved,
            Phase::End => TouchPhase::Ended,
            Phase::Cancel => TouchPhase::Canceled,
        };
        if matches!(phase, TouchPhase::Ended | TouchPhase::Canceled) {
            self.active.remove(&id);
        }
        Ok(TouchInput {
            phase,
            position,
            window,
            force: None,
            id,
        })
    }
}

/// The second half of a tap, due in the next frame.
fn lift_of(body: &str) -> Option<String> {
    let mut sample: serde_json::Value = serde_json::from_str(body).ok()?;
    if sample["phase"] != "tap" {
        return None;
    }
    sample["phase"] = "end".into();
    Some(sample.to_string())
}

fn deliver(
    mut queue: ResMut<Queue>,
    primary: Query<(Entity, &Window), With<PrimaryWindow>>,
    touches: Res<Touches>,
    mut typed: MessageWriter<TouchInput>,
    mut events: MessageWriter<WindowEvent>,
) {
    // At most one sample each frame, even for pipelined requests. A press
    // must reach picking and its hit test before a subsequent release.
    let Some(job) = queue.waiting.pop_front() else {
        return;
    };
    match queue.sample(&job.body, primary.single().ok(), &touches) {
        Ok(event) => {
            typed.write(event);
            events.write(WindowEvent::TouchInput(event));
            if let Some(end) = lift_of(&job.body) {
                queue.waiting.push_front(Job { body: end, ..job });
            } else {
                queue.delivered = Some(job.reply);
            }
        }
        Err(error) => {
            let _ = job
                .reply
                .send(serde_json::json!({"error": error}).to_string());
        }
    }
}

fn acknowledge(mut queue: ResMut<Queue>) {
    if let Some(reply) = queue.delivered.take() {
        let _ = reply.send(r#"{"ok":true}"#.into());
    }
}
