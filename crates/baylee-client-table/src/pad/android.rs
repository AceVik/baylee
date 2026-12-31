//! What an Android phone says of its controllers, as Bevy's own gamepad
//! events (`docs/client/input.md`).
//!
//! Android knows buttons as keys and everything else as axes, and one
//! controller sends its triggers as the one, another as the other, and a third
//! as both. The same is true of the cross. Here is only what the numbers mean,
//! so that it can be tested without a phone; `hud/scale/android/pads.rs` hears
//! them.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use bevy::input::gamepad::{
    GamepadAxis, GamepadButton, GamepadConnection, RawGamepadAxisChangedEvent,
    RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::prelude::Entity;

/// `SOURCE_GAMEPAD` and `SOURCE_JOYSTICK` of `InputDevice`.
const GAMEPAD: u32 = 0x0000_0401;
const JOYSTICK: u32 = 0x0100_0010;

/// The first and the last of the keys of the cross, which a keyboard's arrows
/// are too, and of the buttons that only a controller has (`KeyEvent`).
const CROSS: [u32; 2] = [19, 22];
const BUTTONS: [u32; 2] = [96, 110];

/// One thing Android said of a device.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Said {
    /// The key of this number went down or up.
    Key(u32, bool),
    /// The axis of this number stands here.
    Axis(u32, f32),
}

/// One thing Bevy is told of a controller.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change {
    /// A button is pressed this far.
    Button(GamepadButton, f32),
    /// An axis stands here, up and right being more.
    Axis(GamepadAxis, f32),
}

impl Change {
    /// The same as Bevy hears it from any controller.
    #[must_use]
    pub fn of(self, gamepad: Entity) -> RawGamepadEvent {
        match self {
            Self::Button(button, far) => {
                RawGamepadButtonChangedEvent::new(gamepad, button, far).into()
            }
            Self::Axis(axis, far) => RawGamepadAxisChangedEvent::new(gamepad, axis, far).into(),
        }
    }
}

/// A device as Android lists it.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Device {
    /// Its number, which it has until it is unplugged.
    pub id: i32,
    /// What kinds of input it has.
    pub sources: u32,
    /// What it calls itself.
    pub name: String,
    /// Its maker's number, which chooses the pictures; 0 if nobody knows it.
    pub vendor: u16,
    /// Its own number with that maker, or 0.
    pub product: u16,
}

impl Device {
    const fn is_a_controller(&self) -> bool {
        self.sources & GAMEPAD == GAMEPAD || self.sources & JOYSTICK == JOYSTICK
    }

    /// How it is introduced to Bevy. Android has 0 for a number it does not
    /// know.
    #[must_use]
    pub fn connected(self) -> GamepadConnection {
        let known = |number: u16| (number != 0).then_some(number);
        GamepadConnection::Connected {
            vendor_id: known(self.vendor),
            product_id: known(self.product),
            name: self.name,
        }
    }
}

/// Whether the key of this number is one that only a controller has.
const fn only_a_controllers(key: u32) -> bool {
    key >= BUTTONS[0] && key <= BUTTONS[1]
}

/// Whether the key of this number is the cross on a controller and an arrow on
/// a keyboard.
const fn is_the_cross(key: u32) -> bool {
    key >= CROSS[0] && key <= CROSS[1]
}

/// Whether the key of this number is a button on a controller.
#[must_use]
pub const fn is_a_button(key: u32) -> bool {
    is_the_cross(key) || only_a_controllers(key)
}

/// The button a key is. The lower one is Android's A, whatever is printed on
/// it: Android's own tables see to that for the controllers they know.
const fn button(key: u32) -> Option<GamepadButton> {
    Some(match key {
        19 => GamepadButton::DPadUp,
        20 => GamepadButton::DPadDown,
        21 => GamepadButton::DPadLeft,
        22 => GamepadButton::DPadRight,
        96 => GamepadButton::South,
        97 => GamepadButton::East,
        98 => GamepadButton::C,
        99 => GamepadButton::West,
        100 => GamepadButton::North,
        101 => GamepadButton::Z,
        102 => GamepadButton::LeftTrigger,
        103 => GamepadButton::RightTrigger,
        104 => GamepadButton::LeftTrigger2,
        105 => GamepadButton::RightTrigger2,
        106 => GamepadButton::LeftThumb,
        107 => GamepadButton::RightThumb,
        108 => GamepadButton::Start,
        109 => GamepadButton::Select,
        110 => GamepadButton::Mode,
        _ => return None,
    })
}

/// What one controller holds.
#[derive(Clone, PartialEq, Debug, Default)]
struct Held {
    keys: BTreeMap<u32, bool>,
    axes: BTreeMap<u32, f32>,
    said: Vec<Change>,
    /// Whether Android has listed it. One that it never did is not gone when a
    /// list does not have it.
    listed: bool,
}

impl Held {
    fn axis(&self, axis: u32) -> f32 {
        self.axes.get(&axis).copied().unwrap_or_default()
    }

    /// How far a button is pressed: as a key, or as an axis one way.
    fn pressed(&self, key: u32) -> f32 {
        let axis = match key {
            19 => -self.axis(16),
            20 => self.axis(16),
            21 => -self.axis(15),
            22 => self.axis(15),
            104 => self.axis(17).max(self.axis(23)),
            105 => self.axis(18).max(self.axis(22)),
            _ => 0.0,
        };
        let key = self.keys.get(&key).copied().unwrap_or_default();
        axis.max(f32::from(u8::from(key))).min(1.0)
    }

    /// Takes what was said and gives what is another than before.
    fn hears(&mut self, said: Said) -> Vec<Change> {
        // Down is more on Android, and up is more in Bevy.
        // The sum makes a plain zero of a negative one.
        let stick = |of, to: f32| vec![Change::Axis(of, to.clamp(-1.0, 1.0) + 0.0)];
        let buttons = |held: &Self, keys: &[u32]| {
            keys.iter()
                .filter_map(|key| Some(Change::Button(button(*key)?, held.pressed(*key))))
                .collect()
        };
        let now: Vec<Change> = match said {
            Said::Key(key, down) => {
                self.keys.insert(key, down);
                buttons(self, &[key])
            }
            Said::Axis(axis, to) => {
                self.axes.insert(axis, to);
                match axis {
                    0 => stick(GamepadAxis::LeftStickX, to),
                    1 => stick(GamepadAxis::LeftStickY, -to),
                    11 => stick(GamepadAxis::RightStickX, to),
                    14 => stick(GamepadAxis::RightStickY, -to),
                    15 => buttons(self, &[21, 22]),
                    16 => buttons(self, &[19, 20]),
                    17 | 23 => buttons(self, &[104]),
                    18 | 22 => buttons(self, &[105]),
                    _ => Vec::new(),
                }
            }
        };
        now.into_iter()
            .filter(|change| self.is_new(*change))
            .collect()
    }

    /// Whether Bevy was told something else last, or nothing and this is not
    /// the rest position.
    fn is_new(&mut self, change: Change) -> bool {
        let same = |was: &Change| match (was, change) {
            (Change::Button(was, _), Change::Button(now, _)) => *was == now,
            (Change::Axis(was, _), Change::Axis(now, _)) => *was == now,
            _ => false,
        };
        let far = |change| match change {
            Change::Button(_, far) | Change::Axis(_, far) => far,
        };
        if let Some(was) = self.said.iter_mut().find(|was| same(was)) {
            let another = far(*was).to_bits() != far(change).to_bits();
            *was = change;
            return another;
        }
        self.said.push(change);
        far(change) != 0.0
    }
}

/// What is to be done about a controller.
#[derive(Clone, PartialEq, Debug)]
pub enum Do {
    /// It was used for the first time.
    Connect(Device),
    /// Something on it changed.
    Change(i32, Change),
    /// It is unplugged, switched off or asleep.
    Drop(i32),
}

/// Every device that said something, and which of them are controllers.
#[derive(Debug, Default)]
pub struct Controllers {
    /// What is known of a device: `None` for one that is no controller.
    known: BTreeMap<i32, Option<Held>>,
    /// What devices said that nothing is known of yet.
    waits: Vec<(i32, Said)>,
    /// What a controller said before it was connected.
    late: Vec<Do>,
    asks: bool,
}

impl Controllers {
    /// Whether somebody has to ask Android for its devices: one that nothing is
    /// known of has said something.
    #[must_use]
    pub const fn asks(&self) -> bool {
        self.asks
    }

    /// Whether a controller is connected, which may be unplugged.
    #[must_use]
    pub fn any(&self) -> bool {
        self.known.values().any(Option::is_some)
    }

    /// Whether this device is known to be a controller.
    #[must_use]
    pub fn is_one(&self, id: i32) -> bool {
        self.known.get(&id).is_some_and(Option::is_some)
    }

    /// Takes one thing a device said.
    pub fn hears(&mut self, id: i32, said: Said) -> Vec<Do> {
        match self.known.get_mut(&id) {
            Some(None) => Vec::new(),
            Some(Some(held)) => {
                let changes = held.hears(said).into_iter();
                changes.map(|change| Do::Change(id, change)).collect()
            }
            None => {
                self.asks = true;
                self.waits.push((id, said));
                Vec::new()
            }
        }
    }

    /// What the controllers said that were connected in the frame before. In
    /// the same frame it would be held as they appear, which is no press.
    pub fn late(&mut self) -> Vec<Do> {
        std::mem::take(&mut self.late)
    }

    /// Takes the list of what is plugged in. A device that is not in it any more
    /// is gone, and one that waited is a controller or it is not.
    pub fn listed(&mut self, devices: &[Device]) -> Vec<Do> {
        let mut out = Vec::new();
        self.known.retain(|id, held| {
            let there = devices.iter().any(|device| device.id == *id);
            let Some(held) = held else {
                return there;
            };
            held.listed |= there;
            if held.listed && !there {
                out.push(Do::Drop(*id));
            }
            there || !held.listed
        });
        for device in devices.iter().filter(|device| !device.is_a_controller()) {
            self.known.entry(device.id).or_insert(None);
        }
        out.extend(self.settles(devices));
        out
    }

    /// Android has not said what is plugged in. What waited is judged by itself,
    /// and nothing that is connected is gone.
    pub fn unanswered(&mut self) -> Vec<Do> {
        self.settles(&[])
    }

    /// Connects what waited and is a controller.
    fn settles(&mut self, devices: &[Device]) -> Vec<Do> {
        self.asks = false;
        let mut out = Vec::new();
        for (id, said) in std::mem::take(&mut self.waits) {
            let arrow = matches!(said, Said::Key(key, _) if is_the_cross(key));
            if let Entry::Vacant(new) = self.known.entry(id) {
                let device = devices.iter().find(|device| device.id == id);
                // Nothing but a controller sends the rest, whatever it is called.
                let sends = match said {
                    Said::Key(key, _) if !arrow => only_a_controllers(key),
                    Said::Key(..) => device.is_some_and(Device::is_a_controller),
                    Said::Axis(..) => true,
                };
                if !sends {
                    continue;
                }
                new.insert(Some(Held {
                    listed: device.is_some(),
                    ..Held::default()
                }));
                out.push(Do::Connect(device.cloned().unwrap_or(Device {
                    id,
                    ..Device::default()
                })));
            }
            // The arrow of a device that nobody knew has gone to the keyboard,
            // and is no second thing afterwards.
            if !arrow {
                let late = self.hears(id, said);
                self.late.extend(late);
            }
        }
        out
    }
}

/// Android's number of a device, which winit only shows: `DeviceId(DeviceId(7))`.
#[must_use]
pub fn number(shown: &str) -> Option<i32> {
    shown
        .trim_end_matches(')')
        .rsplit('(')
        .next()
        .and_then(|number| number.parse().ok())
}

#[cfg(test)]
mod tests;
