//! A loading that took too long is no end. It waits for a gateway to answer or
//! for the graphics card to draw, and a phone does neither behind its lock: the
//! time an app is away counts for one frame, and what ran out all the same
//! starts over by itself when the app comes back, or when it is asked to.

use super::{Destination, Journey, Prepared};
use baylee_client_core::i18n::{Phrase, Refusal};
use bevy::picking::events::PointerPress;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::window::AppLifecycle;

/// How long the cover waits for a scene, in seconds the app was there for.
const PATIENCE: f64 = 125.0;
/// No frame counts for more: a longer one is an app that was put away.
const FRAME: f64 = 1.0;

/// The button under a loading that did not finish.
#[derive(Component)]
pub(super) struct Again;

/// Counts a frame of the wait, and says whether it has been long enough.
pub(super) fn waited(journey: &mut Mut<Journey>, seconds: f64) -> bool {
    // It is nobody's news, and what draws the cover asks what is new.
    let journey = journey.bypass_change_detection();
    journey.waited += seconds.min(FRAME);
    journey.waited > PATIENCE && journey.departure.is_none()
}

/// Whether the way in stands still for no other reason than the time it took.
/// A table has a way back to the lobby instead.
pub(super) fn offered(journey: &Journey) -> bool {
    journey.destination == Destination::Login
        && journey.error == Some(Refusal::Said(Phrase::ArrivalTimeout))
}

/// Starts over.
pub(super) fn start_over(
    mut journey: ResMut<Journey>,
    mut prepared: ResMut<Prepared>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut presses: MessageReader<PointerPress>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Query<(), With<Again>>,
    parents: Query<&ChildOf>,
) {
    let back = lifecycle.read().any(|now| *now == AppLifecycle::Running);
    let pressed = presses.read().any(|press| {
        press.button == PointerButton::Primary
            && std::iter::once(press.entity)
                .chain(parents.iter_ancestors(press.entity))
                .any(|at| buttons.contains(at))
    });
    let typed = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]);
    if offered(&journey) && (back || pressed || typed) {
        *journey = Journey {
            destination: Destination::Login,
            ..default()
        };
        prepared.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_button::{UiButton, testing};
    use bevy::picking::pointer::{PointerAction, PointerId};

    fn app() -> App {
        let mut app = testing::app();
        app.insert_resource(Journey {
            destination: Destination::Login,
            ..default()
        })
        .init_resource::<Prepared>()
        .add_message::<AppLifecycle>()
        .add_systems(Update, start_over);
        app
    }

    fn give_up(app: &mut App) {
        app.world_mut()
            .resource_mut::<Journey>()
            .fail_local(Phrase::ArrivalTimeout);
    }

    fn stands(app: &App) -> bool {
        offered(app.world().resource::<Journey>())
    }

    #[test]
    fn the_time_behind_a_lock_counts_for_one_frame() {
        let mut app = app();
        let mut journey = app.world_mut().resource_mut::<Journey>().into();
        assert!(!waited(&mut journey, 3600.0), "an hour in a pocket");
        for _ in 0..123 {
            assert!(!waited(&mut journey, 1.0));
        }
        assert!(!waited(&mut journey, 1.0), "exactly as long as it may");
        assert!(waited(&mut journey, 0.1));
    }

    #[test]
    fn it_starts_over_when_the_app_comes_back() {
        let mut app = app();
        give_up(&mut app);
        app.world_mut().write_message(AppLifecycle::Suspended);
        app.update();
        assert!(stands(&app), "going away changes nothing");
        app.world_mut().write_message(AppLifecycle::Running);
        app.update();
        let journey = app.world().resource::<Journey>();
        assert!(journey.error.is_none() && journey.destination == Destination::Login);
        assert!(journey.waited < 1.0, "with all its time again");
    }

    #[test]
    fn it_starts_over_when_it_is_asked_to() {
        let mut app = app();
        let button = app.world_mut().spawn((UiButton, Again)).id();
        let label = app
            .world_mut()
            .spawn((Node::default(), ChildOf(button)))
            .id();
        let elsewhere = app.world_mut().spawn(Node::default()).id();
        give_up(&mut app);
        let press = [PointerAction::Press(PointerButton::Primary)];
        testing::frame(&mut app, PointerId::Mouse, Some(elsewhere), &press);
        assert!(stands(&app), "a press beside it");
        testing::frame(&mut app, PointerId::Mouse, Some(label), &press);
        assert!(!stands(&app));
    }

    #[test]
    fn what_waiting_cannot_mend_is_not_offered_again() {
        let mut app = app();
        app.world_mut()
            .resource_mut::<Journey>()
            .fail_local(Phrase::ArrivalGraphicsFailed);
        assert!(!stands(&app));
        app.world_mut().write_message(AppLifecycle::Running);
        app.update();
        assert!(app.world().resource::<Journey>().error.is_some());
    }
}
