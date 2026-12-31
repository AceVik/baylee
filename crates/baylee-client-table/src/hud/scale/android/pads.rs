//! Controllers on a phone (`docs/client/input.md`).
//!
//! winit hands on what Android says: a button as a key and, with the change in
//! `vendor/winit`, a stick as an axis. Bevy passes the axes on only among
//! winit's own events, and there both come with the number of their device.
//! What they mean is [`crate::pad::android`]'s to say.
//!
//! What a device is, Android says when it is asked: when one speaks that is not
//! known yet, and every two seconds while a controller is connected, because
//! nothing tells a native activity that one was switched off.

use super::on_ui;
use crate::pad::android::{Controllers, Device, Do, Said, is_a_button, number};
use bevy::input::ButtonState;
use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadEvent};
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput, NativeKey, NativeKeyCode};
use bevy::prelude::*;
use bevy::winit::RawWinitWindowEvent;
use jni::{
    Env,
    errors::Result,
    jni_sig, jni_str,
    objects::{JIntArray, JObject, JString, JValue},
};
use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use winit::event::WindowEvent;
use winit::keyboard as keys;

/// How often a connected controller is looked for.
const EVERY: Duration = Duration::from_secs(2);
/// How long Android has to say what a device is.
const ANSWERS: Duration = Duration::from_millis(500);

pub(super) fn install(app: &mut App) {
    let (send, receive) = channel();
    app.insert_non_send(Lists { send, receive })
        .add_systems(PreUpdate, hear.before(bevy::input::InputSystems));
}

/// The way back from the activity's thread.
struct Lists {
    send: Sender<Vec<Device>>,
    receive: Receiver<Vec<Device>>,
}

/// What this system remembers.
#[derive(Default)]
struct Heard {
    all: Controllers,
    /// Bevy's gamepad for each of Android's numbers.
    pads: BTreeMap<i32, Entity>,
    /// When Android was asked last, and whether it still owes the answer.
    asked: Duration,
    owes: bool,
}

/// Turns what Android's devices say into Bevy's gamepad events.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn hear(
    mut raw: MessageReader<RawWinitWindowEvent>,
    mut typed: MessageMutator<KeyboardInput>,
    lists: NonSend<Lists>,
    clock: Res<Time<Real>>,
    mut heard: Local<Heard>,
    mut connections: MessageWriter<GamepadConnectionEvent>,
    mut changes: MessageWriter<RawGamepadEvent>,
    mut commands: Commands,
) {
    let heard = &mut *heard;
    let now = clock.elapsed();
    let mut todo = heard.all.late();
    // The keys of a controller, which are no keyboard's.
    let mut own = Vec::new();
    for event in raw.read() {
        let (device, said) = match &event.event {
            WindowEvent::KeyboardInput {
                device_id, event, ..
            } => {
                let Some(key) = key(event.physical_key) else {
                    continue;
                };
                (device_id, Said::Key(key, event.state.is_pressed()))
            }
            #[allow(clippy::cast_possible_truncation)] // an `f32` before winit widened it
            WindowEvent::AxisMotion {
                device_id,
                axis,
                value,
            } => (device_id, Said::Axis(*axis, *value as f32)),
            _ => continue,
        };
        let id = number(&format!("{device:?}")).unwrap_or(i32::MIN);
        if let Said::Key(key, down) = said
            && is_a_button(key)
            && heard.all.is_one(id)
        {
            own.push((key, down));
        }
        todo.extend(heard.all.hears(id, said));
    }
    for typed in typed.read() {
        let mine = own.iter().position(|(key, down)| {
            bevys(*key) == typed.key_code && *down == (typed.state == ButtonState::Pressed)
        });
        if let Some(at) = mine {
            let (key, _) = own.remove(at);
            typed.key_code = KeyCode::Unidentified(NativeKeyCode::Android(key));
            typed.logical_key = Key::Unidentified(NativeKey::Android(key));
            typed.text = None;
        }
    }
    for list in lists.receive.try_iter() {
        heard.owes = false;
        todo.extend(heard.all.listed(&list));
    }
    if heard.owes && now > heard.asked + ANSWERS {
        // It will not say. The controller works without its name.
        heard.owes = false;
        todo.extend(heard.all.unanswered());
    }
    let looks = heard.all.any() && now > heard.asked + EVERY;
    if !heard.owes && (heard.all.asks() || looks) {
        heard.owes = heard.all.asks();
        heard.asked = now;
        let send = lists.send.clone();
        on_ui(move |env, _| {
            let _ = send.send(devices(env)?);
            Ok(())
        });
    }
    for one in todo {
        match one {
            Do::Connect(device) => {
                let gamepad = commands.spawn_empty().id();
                heard.pads.insert(device.id, gamepad);
                connections.write(GamepadConnectionEvent::new(gamepad, device.connected()));
            }
            Do::Drop(id) => {
                if let Some(gamepad) = heard.pads.remove(&id) {
                    connections.write(GamepadConnectionEvent::new(
                        gamepad,
                        GamepadConnection::Disconnected,
                    ));
                }
            }
            Do::Change(id, change) => {
                if let Some(gamepad) = heard.pads.get(&id) {
                    changes.write(change.of(*gamepad));
                }
            }
        }
    }
}

/// Android's number of a key that a controller may have.
const fn key(key: keys::PhysicalKey) -> Option<u32> {
    Some(match key {
        keys::PhysicalKey::Unidentified(keys::NativeKeyCode::Android(key)) => key,
        keys::PhysicalKey::Code(keys::KeyCode::ArrowUp) => 19,
        keys::PhysicalKey::Code(keys::KeyCode::ArrowDown) => 20,
        keys::PhysicalKey::Code(keys::KeyCode::ArrowLeft) => 21,
        keys::PhysicalKey::Code(keys::KeyCode::ArrowRight) => 22,
        _ => return None,
    })
}

/// What Bevy's keyboard calls it.
const fn bevys(key: u32) -> KeyCode {
    match key {
        19 => KeyCode::ArrowUp,
        20 => KeyCode::ArrowDown,
        21 => KeyCode::ArrowLeft,
        22 => KeyCode::ArrowRight,
        _ => KeyCode::Unidentified(NativeKeyCode::Android(key)),
    }
}

/// Every input device there is, as `android.view.InputDevice` describes it.
fn devices(env: &mut Env<'_>) -> Result<Vec<Device>> {
    let class = jni_str!("android/view/InputDevice");
    let numbers = env
        .call_static_method(class, jni_str!("getDeviceIds"), jni_sig!("()[I"), &[])?
        .l()?;
    let numbers = env.cast_local::<JIntArray>(numbers)?;
    let mut ids = vec![0; numbers.len(env)?];
    numbers.get_region(env, 0, &mut ids)?;
    let mut all = Vec::with_capacity(ids.len());
    for id in ids {
        let device = env
            .call_static_method(
                class,
                jni_str!("getDevice"),
                jni_sig!("(I)Landroid/view/InputDevice;"),
                &[JValue::Int(id)],
            )?
            .l()?;
        // Unplugged since the numbers were asked for.
        if !device.is_null() {
            all.push(described(env, id, &device)?);
        }
    }
    Ok(all)
}

fn described(env: &mut Env<'_>, id: i32, device: &JObject<'_>) -> Result<Device> {
    let sources = env
        .call_method(device, jni_str!("getSources"), jni_sig!("()I"), &[])?
        .i()?;
    let vendor = env
        .call_method(device, jni_str!("getVendorId"), jni_sig!("()I"), &[])?
        .i()?;
    let product = env
        .call_method(device, jni_str!("getProductId"), jni_sig!("()I"), &[])?
        .i()?;
    let name = env
        .call_method(
            device,
            jni_str!("getName"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let name = if name.is_null() {
        String::new()
    } else {
        env.cast_local::<JString>(name)?.try_to_string(env)?
    };
    Ok(Device {
        id,
        sources: sources.cast_unsigned(),
        name,
        vendor: u16::try_from(vendor).unwrap_or_default(),
        product: u16::try_from(product).unwrap_or_default(),
    })
}
