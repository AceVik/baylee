//! The successful sign-in's flight into the lobby. Authentication and data
//! loading finish normally underneath it; this owns only presentation.

use super::{LobbyState, Screen};
use bevy::prelude::*;

const SECONDS: f32 = 1.65;

/// The aperture in `vista.wesl` starts opening at 35%. Give the tavern
/// its ordinary warm-up first. If it is still arriving, lengthen only the
/// last part of the approach. A stalled download cannot stop the flight.
#[cfg(not(target_arch = "wasm32"))]
fn approach_delta(progress: f32, delta: f32, ready: bool) -> f32 {
    const BEGIN: f32 = 0.20 * SECONDS;
    const END: f32 = 0.35 * SECONDS;
    const SPEED: f32 = (END - BEGIN) / (END - BEGIN + 0.60);
    if ready || progress >= 0.35 {
        return delta;
    }
    // Account for frames that straddle either edge of the slower stretch.
    let position = progress * SECONDS;
    let before = (BEGIN - position).clamp(0.0, delta);
    let remaining = (END - position - before).max(0.0);
    let slowed = (delta - before).min(remaining / SPEED);
    delta - slowed * (1.0 - SPEED)
}

#[derive(Resource, Default)]
pub(crate) struct Entrance {
    saw_front: bool,
    progress: Option<f32>,
}

impl Entrance {
    pub(crate) fn active(&self) -> bool {
        self.progress.is_some_and(|p| p < 1.0)
    }

    pub(super) fn progress(&self) -> f32 {
        self.progress.unwrap_or(0.0)
    }

    fn advance(&mut self, front: bool, authenticated: bool, still: bool, dt: f32) {
        if front || !authenticated || still {
            self.progress = None;
        } else if self.saw_front {
            self.progress = Some(0.0);
        } else if let Some(progress) = &mut self.progress {
            *progress = (*progress + dt.max(0.0) / SECONDS).min(1.0);
        }
        self.saw_front = front;
    }
}

pub(super) fn advance(
    time: Res<Time>,
    state: Res<LobbyState>,
    prefs: Res<crate::prefs::Prefs>,
    surfaces: Query<&crate::vista::Vista>,
    #[cfg(not(target_arch = "wasm32"))] loops: Option<Res<crate::vista::Loops>>,
    mut entrance: ResMut<Entrance>,
) {
    // An embedded/headless lobby without a scene has no visual flight to
    // wait for. A cold session restore has never shown the front door.
    let has_scene = surfaces
        .iter()
        .any(|kind| *kind == crate::vista::Vista::Front);
    let unauthenticated = matches!(state.lobby.screen(), Screen::SignIn { .. })
        && !state.central_ready()
        && !state.lobby.offline();
    let dt = time.delta_secs();
    #[cfg(not(target_arch = "wasm32"))]
    let dt = if entrance.active() {
        approach_delta(
            entrance.progress(),
            dt,
            loops
                .as_deref()
                .is_none_or(crate::vista::Loops::tavern_ready),
        )
    } else {
        dt
    };
    entrance.advance(
        unauthenticated,
        state.central_ready() || state.lobby.token().is_some(),
        prefs.all().reduce_motion || !has_scene,
        dt,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_late_tavern_extends_only_the_approach_and_never_stops_the_flight() {
        for fps in [15.0, 60.0, 120.0] {
            let dt = 1.0 / fps;
            let mut progress = 0.0;
            let mut elapsed = 0.0;
            while progress < 1.0 {
                let step = approach_delta(progress, dt, false);
                assert!(step > 0.0 && step <= dt);
                assert!((approach_delta(progress, dt, true) - dt).abs() < f32::EPSILON);
                progress += step / SECONDS;
                elapsed += dt;
                assert!(elapsed <= SECONDS + 0.60 + dt + 1e-4);
            }
            assert!(elapsed >= SECONDS + 0.60 - 1e-4);
        }
        let large_frame = approach_delta(0.0, 2.0, false);
        assert!((large_frame - 1.40).abs() < 1e-5);
    }

    #[test]
    fn only_successful_authentication_leaves_the_front_door() {
        let mut film = Entrance::default();
        film.advance(true, false, false, 0.0);
        // Waiting for HTTP and a rejected password both remain on the form.
        film.advance(true, false, false, 10.0);
        assert!(!film.active());
        film.advance(false, true, false, 0.1);
        assert!(film.active());
        film.advance(false, true, false, SECONDS * 0.5);
        assert!((film.progress() - 0.5).abs() < 1e-6);
        film.advance(false, true, false, SECONDS);
        assert!(!film.active());
        film.advance(false, true, false, 1.0);
        assert!(!film.active(), "lobby updates must not replay the flight");
    }

    #[test]
    fn restore_and_offline_have_no_flight() {
        let mut film = Entrance::default();
        film.advance(false, true, false, 0.1);
        assert!(!film.active());
        film.advance(true, false, false, 0.1);
        film.advance(false, false, false, 0.1);
        assert!(!film.active());
    }

    #[test]
    fn signout_and_reduced_motion_cancel_immediately() {
        for (front, signed_in, still) in [(true, false, false), (false, true, true)] {
            let mut film = Entrance::default();
            film.advance(true, false, false, 0.0);
            film.advance(false, true, false, 0.0);
            assert!(film.active());
            film.advance(front, signed_in, still, 0.1);
            assert!(!film.active());
        }
    }
}
