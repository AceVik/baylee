//! A call with a contact as it is seen: somebody rings, a bar while one
//! talks, and a window with the picture. What the call does is
//! `baylee-call`'s; this side draws a [`Call`] and hands on each [`Press`]
//! ([`state`] is the whole of what the two say to each other).
//! The rules are in `docs/client/calls.md`.
//!
//! What changes the shape of a surface ([`Shape`]) draws it anew. What moves
//! all the time (the clock, the voice's ring, the line's sign) is written
//! into what stands.

mod draw;
mod hold;
#[cfg(feature = "dev-control")]
pub(crate) mod scene;
// The glue that runs a call is the other user.
#[allow(dead_code)]
pub(crate) mod state;

use super::{hint_bundle, zoom};
use baylee_client_core::i18n::{ChatPhrase as P, Lang};
use bevy::prelude::*;
use state::{Call, Calls, End, Line, Press, Size, Stage};
use std::time::Duration;

/// Where the player put the call, and how long they have been still over it.
#[derive(Resource, Default)]
struct Placed {
    /// The upper left corner, in the layout's pixels, once it was moved.
    at: Option<Vec2>,
    /// Where it stood when the hand took it.
    from: Option<Vec2>,
    /// How wide the window with the picture is.
    wide: f32,
    /// Since when no pointer has moved over the picture.
    still: f32,
}

/// A press that only changes how the call is shown.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
struct Show(Size);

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
            Stage::Incoming if call.film => P::CallIncomingVideo,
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
                End::Missed => P::CallMissed,
                End::Elsewhere => P::CallElsewhere,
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

/// How long both have been there.
fn talked(call: &Call) -> Duration {
    call.since.map_or(Duration::ZERO, |since| since.elapsed())
}

/// Hands a press on to the glue, and answers what only changes the look.
fn press(
    mut clicks: crate::ui_button::Clicks<Press>,
    mut shows: crate::ui_button::Clicks<Show>,
    mut asked: MessageWriter<Press>,
    mut calls: ResMut<Calls>,
) {
    asked.write_batch(clicks.read());
    for Show(size) in shows.read() {
        calls.size = size;
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Calls>()
        .init_resource::<state::Devices>()
        .init_resource::<Placed>()
        .add_message::<Press>()
        .add_systems(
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
    #[cfg(feature = "dev-control")]
    scene::install(app);
}

#[test]
fn a_calls_clock_grows_an_hour_only_when_it_has_one() {
    let at = |s| clock(Duration::from_secs(s));
    assert_eq!(at(0), "0:00");
    assert_eq!(at(247), "4:07");
    assert_eq!(at(3729), "1:02:09");
}
