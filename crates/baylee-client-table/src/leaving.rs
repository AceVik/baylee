//! The client may be about to end, and what waits for a quieter moment to be
//! written is written now.
//!
//! Most of what the client keeps is on the disk as it happens: a window's
//! place, a deck, every step of the game being played. A few writers wait,
//! so that a slider being dragged is one file and not thirty. A client that
//! is told to end has a last frame, and one that leaves a phone's screen has
//! one too; after it the phone may end the process without another word. A
//! writer that waits says so with [`on_leaving`] and runs in that frame.
//!
//! On Android the activity's end is the process's end, and it comes on
//! another thread than the game's. There [`wait_until_put_away`] holds it
//! until that frame is over.

use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::*;
use bevy::window::AppLifecycle;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

/// Everything [`on_leaving`] was given, at the end of the last frame.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct PutAway;

/// Runs `put_away` when the client is told to end and when it leaves the
/// screen, after everything else of that frame.
pub fn on_leaving<M>(app: &mut App, put_away: impl IntoScheduleConfigs<ScheduleSystem, M>) {
    app.add_message::<AppExit>()
        .add_message::<AppLifecycle>()
        .add_systems(Last, put_away.run_if(leaving).in_set(PutAway));
}

fn leaving(mut told: MessageReader<AppExit>, mut screen: MessageReader<AppLifecycle>) -> bool {
    // Both are heard to the end: what is left would count for the next frame.
    let away = screen.read().filter(|state| is_away(**state)).count();
    told.read().count() + away > 0
}

const fn is_away(state: AppLifecycle) -> bool {
    matches!(state, AppLifecycle::WillSuspend | AppLifecycle::Suspended)
}

/// Whether the game may hold something it has not written.
struct Awake {
    now: Mutex<bool>,
    changed: Condvar,
}

/// The process's one game. Before its first frame there is nothing to write.
static GAME: Awake = Awake::new();

impl Awake {
    const fn new() -> Self {
        Self {
            now: Mutex::new(false),
            changed: Condvar::new(),
        }
    }

    fn set(&self, awake: bool) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) = awake;
        self.changed.notify_all();
    }

    /// Whether it sleeps, after at most `most`.
    fn wait_for_sleep(&self, most: Duration) -> bool {
        let now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = self.changed.wait_timeout_while(now, most, |awake| *awake);
        !waited.unwrap_or_else(PoisonError::into_inner).1.timed_out()
    }
}

/// Waits until the game has put everything away, but no longer than `most`:
/// a game that hangs must not hold the system up. For another thread than
/// the game's, and `false` when the time ran out.
pub fn wait_until_put_away(most: Duration) -> bool {
    GAME.wait_for_sleep(most)
}

/// Adds the last word of the last frame.
pub(crate) fn install(app: &mut App) {
    app.add_message::<AppExit>()
        .add_message::<AppLifecycle>()
        .add_systems(Last, (|| &GAME).pipe(note).after(PutAway));
}

/// Tells who waits whether the game is over the frame [`on_leaving`] is for.
fn note(
    game: In<&'static Awake>,
    mut told: MessageReader<AppExit>,
    mut screen: MessageReader<AppLifecycle>,
) {
    let told = told.read().count() > 0;
    match screen.read().last() {
        _ if told => game.set(false),
        Some(state) => game.set(!is_away(*state)),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[derive(Resource, Default)]
    struct Written(usize);

    /// Each way out has one frame, and the writer runs in it once.
    #[test]
    fn a_writer_that_waits_runs_in_the_last_frame() {
        let mut app = App::new();
        app.init_resource::<Written>();
        on_leaving(&mut app, |mut written: ResMut<Written>| written.0 += 1);
        let written = |app: &mut App| {
            app.update();
            app.world().resource::<Written>().0
        };
        assert_eq!(written(&mut app), 0);
        app.world_mut().write_message(AppLifecycle::WillSuspend);
        app.world_mut().write_message(AppLifecycle::Suspended);
        assert_eq!(written(&mut app), 1, "one frame, however it is said");
        app.world_mut().write_message(AppLifecycle::WillResume);
        app.world_mut().write_message(AppLifecycle::Running);
        assert_eq!(written(&mut app), 1, "coming back is not leaving");
        // The game itself says so, later in that very frame.
        app.add_systems(Update, |mut exit: MessageWriter<AppExit>| {
            exit.write(AppExit::Success);
        });
        assert_eq!(written(&mut app), 2);
    }

    /// Android's thread ends the process: it waits for the frame that writes,
    /// not for the message that announces it.
    #[test]
    fn the_end_of_the_process_waits_for_the_last_frame() {
        static HERE: Awake = Awake::new();
        static WRITTEN: AtomicBool = AtomicBool::new(false);
        const LONG: Duration = Duration::from_secs(20);

        assert!(HERE.wait_for_sleep(LONG), "no game, nothing to wait for");
        let mut app = App::new();
        on_leaving(&mut app, || {
            std::thread::sleep(Duration::from_millis(50));
            WRITTEN.store(true, Ordering::Release);
        });
        app.add_systems(Last, (|| &HERE).pipe(note).after(PutAway));
        app.world_mut().write_message(AppLifecycle::Running);
        app.update();
        assert!(!HERE.wait_for_sleep(Duration::ZERO), "it hangs, or plays");

        let end = std::thread::spawn(|| {
            let slept = HERE.wait_for_sleep(LONG);
            slept && WRITTEN.load(Ordering::Acquire)
        });
        app.world_mut().write_message(AppLifecycle::Suspended);
        app.update();
        assert!(end.join().unwrap());

        app.world_mut().write_message(AppLifecycle::Running);
        app.update();
        assert!(!HERE.wait_for_sleep(Duration::ZERO), "it came back");
        app.world_mut().write_message(AppExit::Success);
        app.update();
        assert!(HERE.wait_for_sleep(Duration::ZERO), "and was closed");
    }
}
