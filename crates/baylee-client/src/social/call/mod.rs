//! A call with a contact as it is seen: somebody rings, a bar while one
//! talks, and a window with the picture. What the call does is
//! `baylee-call`'s; this side draws a [`Call`] and hands on each [`Press`].
//! The rules are in `docs/proposals/calls.md`.
//!
//! What changes the shape of a surface ([`Shape`]) draws it anew. What moves
//! all the time (the clock, the voice's ring, the line's sign) is written
//! into what stands.

mod draw;
mod hold;
#[cfg(feature = "dev-control")]
pub(crate) mod scene;

use super::{hint_bundle, zoom};
use baylee_client_core::i18n::{ChatPhrase as P, Lang};
use bevy::prelude::*;
use std::time::Duration;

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

/// Why a call is over. It stands for a moment and then goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    HungUp,
    Declined,
    Busy,
    Nobody,
    Lost,
}

/// How good the line is, from the loss and the round trip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Line {
    #[default]
    Good,
    Fair,
    Weak,
}

/// How much room the call takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Size {
    Bar,
    #[default]
    Window,
    Full,
}

/// One side's microphone and camera.
#[derive(Clone, Debug, Default)]
pub(crate) struct Side {
    pub muted: bool,
    /// The picture as it stands now, if the camera is on.
    pub picture: Option<Handle<Image>>,
    /// How loud the voice is, 0 to 1.
    pub level: f32,
}

/// The one call there is.
#[derive(Clone, Debug)]
pub(crate) struct Call {
    /// The contact's whole handle.
    pub handle: String,
    pub stage: Stage,
    /// It was begun as a video call.
    pub video: bool,
    pub talked: Duration,
    pub line: Line,
    pub theirs: Side,
    pub own: Side,
    /// The microphone may not be used here, or there is none.
    pub deaf: bool,
}

impl Call {
    fn name(&self) -> &str {
        self.handle
            .rsplit_once('#')
            .map_or(self.handle.as_str(), |(name, _)| name)
    }

    /// Somebody's picture is there to be seen.
    fn seen(&self) -> bool {
        self.theirs.picture.is_some() || self.own.picture.is_some()
    }
}

/// The call, and where the player put it.
#[derive(Resource, Default)]
pub(crate) struct Calls {
    pub call: Option<Call>,
    pub size: Size,
    /// The upper left corner, in the layout's pixels, once it was moved.
    at: Option<Vec2>,
    /// Where it stood when the hand took it.
    from: Option<Vec2>,
    /// How wide the window with the picture is.
    wide: f32,
    /// Since when no pointer has moved over the picture.
    still: f32,
}

/// What a press on a call asks for.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(crate) enum Press {
    Accept { video: bool },
    Decline,
    HangUp,
    Mute,
    Camera,
    Size(Size),
}

/// What a surface is drawn from, apart from what moves all the time.
#[derive(Clone, Debug, PartialEq)]
struct Shape {
    handle: String,
    stage: Stage,
    line: Line,
    /// A video call, one's own microphone off, theirs off, none here, at a
    /// table, on a wide glass.
    switches: [bool; 6],
    pictures: [Option<AssetId<Image>>; 2],
    size: Size,
    lang: Lang,
    zoom: u32,
}

/// The words under the name.
fn status(call: &Call, lang: Lang) -> Option<&'static str> {
    Some(
        match call.stage {
            Stage::Incoming if call.video => P::CallIncomingVideo,
            Stage::Incoming => P::CallIncoming,
            Stage::Outgoing { rings: true } => P::CallRings,
            Stage::Outgoing { rings: false } => P::CallReaching,
            Stage::Talking => return None,
            Stage::Mending => P::CallMending,
            Stage::Over(end) => match end {
                End::HungUp => P::CallEnded,
                End::Declined => P::CallDeclined,
                End::Busy => P::CallBusy,
                End::Nobody => P::CallNobody,
                End::Lost => P::CallLost,
            },
        }
        .text(lang),
    )
}

/// `4:07`, and `1:02:09` from an hour on.
fn clock(talked: Duration) -> String {
    let s = talked.as_secs();
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Answers a press. Without a call core behind it, the scene is changed.
fn press(mut clicks: crate::ui_button::Clicks<Press>, mut calls: ResMut<Calls>) {
    for action in clicks.read() {
        let calls = &mut *calls;
        let Some(call) = calls.call.as_mut() else {
            continue;
        };
        match action {
            Press::Accept { video } => {
                call.stage = Stage::Talking;
                call.video = video;
                calls.size = if video { Size::Window } else { Size::Bar };
            }
            Press::Decline | Press::HangUp => call.stage = Stage::Over(End::HungUp),
            Press::Mute => call.own.muted = !call.own.muted,
            Press::Camera => call.own.picture = None,
            Press::Size(size) => calls.size = size,
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Calls>().add_systems(
        Update,
        (
            press,
            hold::carry,
            draw::stand,
            draw::fill,
            draw::live,
            draw::rest,
        )
            .chain()
            .run_if(resource_exists::<crate::hud::UiFonts>),
    );
}

#[test]
fn a_calls_clock_grows_an_hour_only_when_it_has_one() {
    let at = |s| clock(Duration::from_secs(s));
    assert_eq!(at(0), "0:00");
    assert_eq!(at(247), "4:07");
    assert_eq!(at(3729), "1:02:09");
}
