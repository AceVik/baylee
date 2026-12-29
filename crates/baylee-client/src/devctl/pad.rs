//! Play a controller at the boundary of the window backend: raw events, which
//! bevy filters and which everything above reads as from a real one.
//!
//! One controller. `{"connect":{"name":"…","vendor":1356,"product":3302}}`
//! plugs it in, `{"disconnect":true}` pulls it, `{"down":"south"}` and
//! `{"up":"south"}` hold and let go of a button (`PadButton::name`),
//! `{"press":"south"}` does both, and `{"stick":"left","x":0,"y":1}` pushes a
//! stick until it is pushed elsewhere. `{"steps":true}` answers what has the
//! focus and where every control on show leads, up, down, left and right. A
//! request is answered once the frame that carries it is over, a press once the
//! button is up again.

use super::Job;
use crate::pad::{Harness, button};
use crate::shellkit::focus::spatial::leads;
use baylee_client_core::padmap::PadButton;
use bevy::{
    ecs::message::MessageUpdateSystems,
    ecs::system::RunSystemOnce,
    input::gamepad::{
        GamepadAxis, GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
        RawGamepadButtonChangedEvent, RawGamepadEvent,
    },
    prelude::*,
};
use serde::Deserialize;
use std::{collections::VecDeque, sync::mpsc::Sender};

#[cfg(test)]
mod tests;

/// How many frames a pressed button stays down: long enough to be seen by
/// bevy's own reading and the frame after it.
const DOWN_FOR: u8 = 2;

#[derive(Resource, Default)]
struct Queue {
    waiting: VecDeque<Job>,
    /// The controller, once it was plugged in.
    pad: Option<Entity>,
    /// The button to let go of, after so many frames, and who waits for it.
    letting_go: Option<(PadButton, u8, Sender<String>)>,
    delivered: Option<Sender<String>>,
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Queue>()
        .add_message::<RawGamepadEvent>()
        .add_message::<GamepadConnectionEvent>()
        .add_systems(First, deliver.after(MessageUpdateSystems))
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
                .send(r#"{"error":"pad queue unavailable"}"#.into());
        }
    });
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
enum Asked {
    Connect {
        #[serde(default)]
        name: String,
        vendor: Option<u16>,
        product: Option<u16>,
    },
    Disconnect(bool),
    Down(String),
    Up(String),
    Press(String),
    Steps(bool),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pushed {
    stick: Side,
    x: f32,
    y: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Side {
    Left,
    Right,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Body {
    Stick(Pushed),
    Asked(Asked),
}

fn deliver(
    mut commands: Commands,
    mut queue: ResMut<Queue>,
    mut raw: MessageWriter<RawGamepadEvent>,
    mut connections: MessageWriter<GamepadConnectionEvent>,
) {
    if let Some((held, frames, reply)) = queue.letting_go.take() {
        if frames > 0 {
            queue.letting_go = Some((held, frames - 1, reply));
            return;
        }
        if let Some(pad) = queue.pad {
            raw.write(RawGamepadButtonChangedEvent::new(pad, button(held), 0.0).into());
        }
        queue.delivered = Some(reply);
        return;
    }
    // One request a frame, so that a press and its release are two.
    let Some(job) = queue.waiting.pop_front() else {
        return;
    };
    let refuse = |reply: &Sender<String>, why: &str| {
        let _ = reply.send(serde_json::json!({ "error": why }).to_string());
    };
    let Ok(body) = serde_json::from_str::<Body>(&job.body) else {
        refuse(
            &job.reply,
            "expected connect, disconnect, down, up, press, stick or steps",
        );
        return;
    };
    if let Body::Asked(Asked::Disconnect(false) | Asked::Steps(false)) = body {
        refuse(&job.reply, "say true, or leave it out");
        return;
    }
    let named = match &body {
        Body::Asked(Asked::Down(name) | Asked::Up(name) | Asked::Press(name)) => {
            if let Some(button) = PadButton::of_name(name) {
                Some(button)
            } else {
                refuse(&job.reply, "no such button");
                return;
            }
        }
        _ => None,
    };
    if let Body::Asked(Asked::Connect {
        name,
        vendor,
        product,
    }) = body
    {
        let pad = *queue
            .pad
            .get_or_insert_with(|| commands.spawn(Harness).id());
        connections.write(GamepadConnectionEvent::new(
            pad,
            GamepadConnection::Connected {
                name,
                vendor_id: vendor,
                product_id: product,
            },
        ));
        queue.delivered = Some(job.reply);
        return;
    }
    if let Body::Asked(Asked::Steps(_)) = body {
        commands.queue(move |world: &mut World| {
            let _ = job.reply.send(steps(world).to_string());
        });
        return;
    }
    let Some(pad) = queue.pad else {
        refuse(&job.reply, "no controller is connected");
        return;
    };
    match body {
        Body::Asked(Asked::Disconnect(_)) => {
            connections.write(GamepadConnectionEvent::new(
                pad,
                GamepadConnection::Disconnected,
            ));
        }
        Body::Stick(Pushed { stick, x, y }) => {
            let (across, along) = match stick {
                Side::Left => (GamepadAxis::LeftStickX, GamepadAxis::LeftStickY),
                Side::Right => (GamepadAxis::RightStickX, GamepadAxis::RightStickY),
            };
            for (axis, value) in [(across, x), (along, y)] {
                raw.write(
                    RawGamepadAxisChangedEvent::new(pad, axis, value.clamp(-1.0, 1.0)).into(),
                );
            }
        }
        Body::Asked(ref asked) => {
            let Some(named) = named else { return };
            let down = !matches!(asked, Asked::Up(_));
            let value = if down { 1.0 } else { 0.0 };
            raw.write(RawGamepadButtonChangedEvent::new(pad, button(named), value).into());
            if matches!(asked, Asked::Press(_)) {
                queue.letting_go = Some((named, DOWN_FOR, job.reply));
                return;
            }
        }
    }
    queue.delivered = Some(job.reply);
}

/// The controls on show with the four that a step leads to from each, and
/// which has the focus, by their place in the list.
fn steps(world: &mut World) -> serde_json::Value {
    let graph = world.run_system_once(leads).unwrap_or_default();
    let place = |stop| graph.iter().position(|(other, _)| *other == stop);
    let here = world
        .get_resource::<bevy::input_focus::InputFocus>()
        .and_then(bevy::input_focus::InputFocus::get)
        .and_then(|focus| world.get::<crate::shellkit::focus::Stop>(focus))
        .and_then(|stop| place(*stop));
    let stops: Vec<_> = graph
        .iter()
        .map(|(stop, to)| {
            serde_json::json!({
                "table": stop.table,
                "id": stop.id,
                "item": stop.item,
                "to": to.map(|to| to.and_then(place)),
            })
        })
        .collect();
    serde_json::json!({ "here": here, "stops": stops })
}

fn acknowledge(mut queue: ResMut<Queue>) {
    if let Some(reply) = queue.delivered.take() {
        let _ = reply.send(r#"{"ok":true}"#.into());
    }
}
