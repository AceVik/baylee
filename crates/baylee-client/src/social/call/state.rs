//! What the interface draws of a call, and what the player wants of it. The
//! two sides of the call core's glue: it writes [`Calls`] and [`Devices`] and
//! reads [`Press`], and knows nothing of how a call looks.
//!
//! Plain values only. No network, sound or codec type belongs here.

use crate::social::media::Film;
use bevy::prelude::*;
use std::time::Duration;
use web_time::Instant;

/// The one call there is, and whether one can be made at all.
#[derive(Resource, Default)]
pub(crate) struct Calls {
    /// Calls work here: the build has the parts and Central carries the
    /// signals. Without it nothing offers a call.
    pub ready: bool,
    /// The call, from the first ring until it has been over for a moment.
    /// The glue puts it here and changes it. What is [`Stage::Over`] the
    /// interface takes away by itself.
    pub call: Option<Call>,
    /// How much room the call takes. The interface writes it.
    pub size: Size,
    /// How large their picture is on the glass, in its real pixels: nothing
    /// larger is worth asking for. Zero while it is not seen. The interface
    /// writes it.
    pub seen: UVec2,
}

/// A call with one contact.
#[derive(Clone, Debug)]
pub(crate) struct Call {
    /// The contact's tag (`af03`), which a [`Press::Ring`] names.
    pub tag: String,
    /// The contact's whole handle (`Mira#af03`).
    pub handle: String,
    pub stage: Stage,
    /// It was begun as a video call.
    pub film: bool,
    /// Since when both are there. The clock runs from here. `None` while
    /// [`Stage::Talking`] says that the call was taken and still connects.
    pub since: Option<Instant>,
    pub quality: Quality,
    pub theirs: Side,
    pub own: Side,
    /// The microphone may not be used here, or there is none.
    pub deaf: bool,
    /// Why no picture of one's own goes out, after one was wanted.
    pub blind: Option<Blind>,
}

/// Why the camera went off by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Blind {
    /// It may not be used here, somebody else has it, or there is none.
    Camera,
    /// This device makes no picture that the other side can read.
    Coder,
}

/// How a call stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// They ring here.
    Incoming,
    /// It rings there, or is about to.
    Outgoing {
        /// One of their devices has said that it rings.
        rings: bool,
    },
    Talking,
    /// The way to the other side is lost and looked for again.
    Mending,
    Over(End),
}

/// Why a call is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    /// One of the two hung up.
    HungUp,
    /// They did not want to.
    Declined,
    /// They are in another call.
    Busy,
    /// Nobody took it, or no device of theirs is there.
    Nobody,
    /// They gave up before it was taken here.
    Missed,
    /// Another device of this account took it.
    Elsewhere,
    /// The way was lost, or never found.
    Lost,
}

/// One side of a call.
#[derive(Clone, Debug, Default)]
pub(crate) struct Side {
    /// The microphone is off.
    pub muted: bool,
    /// The camera is on, also before its first picture is here.
    pub camera: bool,
    /// The picture stands still because the line carries only the voices.
    pub held: bool,
    /// The newest picture. The glue keeps one handle and writes new pixels
    /// into it, whatever their size. Another handle draws the surface anew.
    pub picture: Option<Handle<Film>>,
    /// How loud the voice is, 0 to 1.
    pub level: f32,
}

/// How good the line is, as the controller sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Line {
    #[default]
    Good,
    Weak,
    VeryWeak,
}

/// What is measured on the line. What is not known is left out.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Quality {
    pub line: Line,
    /// There and back.
    pub trip: Option<Duration>,
    /// The share of packets that did not arrive, 0 to 1.
    pub loss: Option<f32>,
    /// The picture that comes, and the one that goes out.
    pub comes: Option<Flow>,
    pub goes: Option<Flow>,
    /// It runs through the server and not straight to the other side.
    pub relayed: bool,
}

/// A picture on the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Flow {
    pub width: u32,
    pub height: u32,
    /// Pictures a second.
    pub rate: f32,
    /// Thousands of bits a second.
    pub kbit: u32,
}

/// How much room the call takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Size {
    /// A bar without the picture.
    Bar,
    #[default]
    Window,
    /// The whole glass.
    Full,
}

/// What the player wants. A button carries it as a component, and pressing
/// the button, its key or its menu row writes it as a message. The glue
/// answers it by changing [`Calls`]. A button that asks for what is already
/// so changes nothing.
#[derive(Component, Message, Clone, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(crate) enum Press {
    /// Call this contact, by tag.
    Ring { tag: String, film: bool },
    /// Take the call that rings here.
    Take { film: bool },
    /// Refuse the call that rings here.
    Decline,
    /// End the call, or stop ringing there.
    HangUp,
    /// The microphone off (`true`) or on.
    Mute(bool),
    /// The camera on (`true`) or off.
    Camera(bool),
    /// Use this device from now on, by its id; `None` is the system's own
    /// choice. The setting is already written when this arrives.
    Device(Kind, Option<String>),
    /// The settings show the microphone's level (`true`), or stop doing so.
    /// Nothing else opens a microphone outside a call.
    Listen(bool),
}

/// What a device is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Kind {
    Microphone,
    Speaker,
    Camera,
}

/// What this computer has to talk, hear and film with. The glue fills it.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(crate) struct Devices {
    /// The lists are on the glass and should be fresh. The interface writes it.
    pub wanted: bool,
    pub microphones: Vec<Device>,
    pub speakers: Vec<Device>,
    pub cameras: Vec<Device>,
    /// How loud the microphone is, 0 to 1, while [`Press::Listen`] holds it
    /// open. `None` when it is closed or cannot be used.
    pub level: Option<f32>,
}

/// One device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Device {
    /// What the setting keeps. The same device has the same id after a restart.
    pub id: String,
    /// What the system calls it.
    pub name: String,
}

impl Call {
    /// The name without its number.
    pub(super) fn name(&self) -> &str {
        self.handle
            .rsplit_once('#')
            .map_or(self.handle.as_str(), |(name, _)| name)
    }
}

impl Calls {
    /// A call goes on or rings, so no other can begin.
    pub(crate) fn busy(&self) -> bool {
        self.call
            .as_ref()
            .is_some_and(|call| !matches!(call.stage, Stage::Over(_)))
    }
}

impl Devices {
    /// The devices of one kind.
    pub(crate) fn of(&self, kind: Kind) -> &[Device] {
        match kind {
            Kind::Microphone => &self.microphones,
            Kind::Speaker => &self.speakers,
            Kind::Camera => &self.cameras,
        }
    }
}
