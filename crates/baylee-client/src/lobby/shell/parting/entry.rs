//! The lobby passes into the arrival of a table: its last picture lies over
//! the cover (`crate::arrival`) and goes, one step in.

use super::{AtOnce, FIRST, GOES, Going, Ink, LONGEST, Moves, ON, SHORT, STANDS, last, lay};
use crate::arrival::{Cover, Destination, Journey};
use baylee_client_kit::motion::{ReduceMotion, sanitize_dt};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// Over the cover, and under the way home from a verdict.
const OVER_THE_COVER: GlobalZIndex = GlobalZIndex(501);

/// The picture over the cover. It is no node of the lobby's, which is gone
/// before the picture is.
#[derive(Component)]
pub(crate) struct Entry(Going);

/// The cover is laid over the window in this frame: what was seen before it
/// goes from over it.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(crate) fn enter(
    mut commands: Commands,
    journey: Res<Journey>,
    cover: Query<&Visibility, With<Cover>>,
    reduce: Option<Res<ReduceMotion>>,
    at_once: Option<Res<AtOnce>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    images: Option<ResMut<Assets<Image>>>,
    wanted: Option<ResMut<last::Wanted>>,
    mut covered: Local<bool>,
) {
    let covers = cover.iter().any(|seen| *seen != Visibility::Hidden);
    let comes = covers && !*covered && journey.destination == Destination::Table;
    *covered = covers;
    if comes
        && !ReduceMotion::on(reduce.as_deref())
        && at_once.is_none()
        && let Ok(window) = windows.single()
        && let (Some(mut images), Some(mut wanted)) = (images, wanted)
    {
        let picture = images.add(last::empty(window));
        wanted.ask(picture.clone());
        let whole = lay(&mut commands, &picture, 0.0);
        commands.entity(whole).insert((
            OVER_THE_COVER,
            Entry(Going {
                age: 0.0,
                goes: GOES,
                frames: 0,
                grows: ON,
                about: Vec2::ZERO,
                waits: Some(STANDS.1),
            }),
        ));
    }
}

/// Lets it go.
pub(crate) fn pass(
    mut commands: Commands,
    time: Res<Time>,
    mut entries: Query<(Entity, &mut Entry)>,
    children: Query<&Children>,
    mut moving: Query<&mut UiTransform, With<Moves>>,
    mut inks: Query<&mut ImageNode, With<Ink>>,
    mut wanted: Option<ResMut<last::Wanted>>,
) {
    for (whole, mut entry) in &mut entries {
        let mut seconds = sanitize_dt(time.delta_secs()).min(LONGEST);
        if entry.0.frames <= FIRST {
            seconds = seconds.min(SHORT);
        }
        if entry.0.passes(seconds, true) {
            commands.entity(whole).try_despawn();
            if let Some(wanted) = &mut wanted {
                wanted.done();
            }
            continue;
        }
        for node in children.iter_descendants(whole) {
            if let Ok(mut at) = moving.get_mut(node) {
                at.set_if_neq(entry.0.pose());
            }
            if let Ok(mut image) = inks.get_mut(node) {
                image.color = Color::WHITE.with_alpha(entry.0.shown());
            }
        }
    }
}
