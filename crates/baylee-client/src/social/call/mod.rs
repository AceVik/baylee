//! A call with a contact as it is seen: somebody rings, a bar while one
//! talks, and a window with the picture. What the call does is
//! `baylee-call`'s; this side draws a [`Call`] and hands on each [`Press`]
//! ([`state`] is the whole of what the two say to each other).
//! The rules are in `docs/client/calls.md`.
//!
//! What changes the shape of a surface ([`Shape`]) draws it anew. What
//! moves all the time (the clock, the voices' rings, the pictures) is written
//! into what stands, and nothing is written while nothing changes.

pub(crate) mod ask;
mod awake;
mod draw;
pub(crate) mod entry;
mod hold;
mod keys;
mod parts;
mod picture;
mod ring;
#[cfg(feature = "dev-control")]
pub(crate) mod scene;
mod sheet;
// The glue that runs a call is the other user.
#[allow(dead_code)]
pub(crate) mod state;
#[cfg(test)]
mod tests;

use super::{hint_bundle, zoom};
use baylee_client_core::i18n::{ChatPhrase as P, Lang};
use bevy::{math::Rect, prelude::*};
use keys::Act;
pub(crate) use sheet::{choose, chosen, name};
use state::{Call, Calls, End, Line, Press, Size, Stage};
use std::time::Duration;

/// Where the player put the call, in the lobby or at a table.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Spot {
    /// The middle of the upper edge of the card and the bar.
    small: Option<Vec2>,
    /// The window with the picture.
    window: Option<Rect>,
}

/// How the call stands on the glass. Kept for the session, in the layout's
/// pixels.
#[derive(Resource, Default)]
struct Placed {
    lobby: Spot,
    table: Spot,
    /// What was drawn last, and on which glass.
    drawn: Rect,
    glass: Vec2,
    at_table: bool,
    /// What the hand holds, and where the surface stood when it was taken.
    pull: Option<(hold::Grip, Rect)>,
    /// Since when no pointer has moved over the picture, in seconds.
    still: f32,
    /// How long the end has been shown, in seconds.
    over: f32,
    /// What hangs from the surface.
    sheet: Option<Sheet>,
    /// The press that waits for an answer to it ([`ask`]).
    held: Option<Press>,
    /// The list of devices that is unfolded in it.
    unfolded: Option<state::Kind>,
    /// The keyboard walks the call's buttons.
    walking: bool,
}

impl Placed {
    fn spot(&mut self) -> &mut Spot {
        if self.at_table {
            &mut self.table
        } else {
            &mut self.lobby
        }
    }
}

/// What can hang from a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sheet {
    /// The line's figures.
    Line,
    /// Microphone, loudspeaker and camera.
    Devices,
    /// Before the first call: directly, or through the server.
    Address,
}

/// What a surface is drawn from, apart from what moves all the time.
#[derive(Clone, Debug, PartialEq)]
struct Shape {
    handle: String,
    stage: Stage,
    line: Option<Line>,
    /// What is on and off in the call, and how large the client is drawn.
    switches: [bool; 12],
    pictures: [Option<AssetId<super::media::Film>>; 2],
    face: draw::Face,
    sheet: Option<Sheet>,
    lang: Lang,
    zoom: zoom::Zoom,
}

/// A press that only changes how the call is shown.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
struct Show(Size);

/// Takes what is left of a call off the glass.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
struct Away;

/// The words under the name.
fn status(call: &Call, lang: Lang) -> Option<&'static str> {
    Some(
        match call.stage {
            Stage::Incoming if call.film => P::CallIncomingVideo,
            Stage::Incoming => P::CallIncoming,
            Stage::Outgoing { rings: true } => P::CallRings,
            Stage::Outgoing { rings: false } => P::CallReaching,
            Stage::Talking if call.since.is_none() => P::CallJoining,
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

/// How good the line is, as far as there is one.
fn line(call: &Call) -> Option<Line> {
    call.since.map(|_| call.quality.line)
}

/// How long both have been there.
fn talked(call: &Call) -> Duration {
    call.since.map_or(Duration::ZERO, |since| since.elapsed())
}

/// For how many seconds the end of a call stays: what asks for something is
/// read and answered, a plain goodbye is only seen.
const fn stays(end: End) -> f32 {
    match end {
        End::HungUp | End::Elsewhere => 3.,
        End::Declined | End::Busy | End::Nobody | End::Missed | End::Lost => 9.,
    }
}

/// Hands a press on to the glue, and answers what only changes the look.
#[allow(clippy::too_many_arguments)] // one reader for each kind of button
fn press(
    mut clicks: crate::ui_button::Clicks<Press>,
    mut shows: crate::ui_button::Clicks<Show>,
    mut aways: crate::ui_button::Clicks<Away>,
    mut walked: keys::Walked,
    mut asks: ask::Asks,
    mut calls: ResMut<Calls>,
) {
    let (presses, sizes, away) = walked.read();
    for press in clicks.read().into_iter().chain(presses) {
        asks.ask(press);
    }
    let placed = asks.placed.bypass_change_detection();
    for Show(size) in shows.read().into_iter().chain(sizes) {
        calls.size = size;
        placed.sheet = None;
    }
    if !aways.read().is_empty() || away {
        calls.call = None;
    }
}

/// Takes the end of a call away once it has been read. It waits while a
/// pointer or the keyboard is on it.
fn forget(
    time: Res<Time<Real>>,
    hovered: Query<&bevy::ui::RelativeCursorPosition, With<draw::Surface>>,
    mut calls: ResMut<Calls>,
    mut placed: ResMut<Placed>,
) {
    let placed = placed.bypass_change_detection();
    let Some(Stage::Over(end)) = calls.call.as_ref().map(|call| call.stage) else {
        placed.over = 0.;
        return;
    };
    if placed.walking
        || hovered
            .iter()
            .any(bevy::ui::RelativeCursorPosition::cursor_over)
    {
        placed.over = placed.over.min(stays(end) - 1.5);
    }
    placed.over += time.delta_secs();
    if placed.over >= stays(end) {
        calls.call = None;
    }
}

pub(super) fn install(app: &mut App) {
    keys::install(app);
    awake::install(app);
    app.init_resource::<Calls>()
        .init_resource::<state::Devices>()
        .init_resource::<Placed>()
        .add_message::<Press>()
        .add_systems(
            Update,
            (
                press,
                sheet::press,
                sheet::tell,
                forget,
                hold::hold,
                draw::stand,
                picture::fill,
                sheet::stand,
                draw::live,
                picture::rest,
                hold::show_the_hold,
                keys::wear,
                keys::land,
                entry::follow,
                ring::sound,
            )
                .chain()
                .after(keys::chords)
                .run_if(resource_exists::<crate::hud::UiFonts>),
        )
        .add_systems(
            Update,
            keys::chords
                .before(crate::outside::TellTheTable)
                .before(crate::input::keyboard),
        );
    #[cfg(feature = "dev-control")]
    scene::install(app);
}
