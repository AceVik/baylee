//! The system is short of memory: the client lets go of what it can fetch
//! again.
//!
//! A phone ends an app that holds too much, and a game with it. Before that
//! it warns ([`warned`]), and it is likeliest to choose an app that is not
//! on screen. So both moments ask for the same: every cache that hears
//! [`LetGo`] keeps what is being looked at and drops the rest. What was
//! dropped comes back from the disk's cache the next time it is drawn.
//!
//! Nothing says so on a desktop or in a page, and there the message never
//! comes.

use bevy::prelude::*;
use bevy::window::AppLifecycle;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Asks every cache to keep only what is being looked at.
#[derive(Message, Clone, Copy, Debug)]
pub struct LetGo;

/// Whether anybody beside the cache that asks holds `handle`: a node or a
/// card on the table that shows it.
#[must_use]
pub fn shown<A: Asset>(handle: &Handle<A>) -> bool {
    match handle {
        Handle::Strong(held) => Arc::strong_count(held) > 1,
        // Nobody holds one of these; it costs its cache nothing.
        Handle::Uuid(..) => true,
    }
}

/// The system's warning, until the next frame hears it.
static WARNED: AtomicBool = AtomicBool::new(false);

/// The system said it is short of memory. From any thread, at any time, also
/// before there is an app to hear it.
pub fn warned() {
    WARNED.store(true, Ordering::Release);
}

// PLATFORM(android): the system is asked, too; nothing else can be.
#[cfg(target_os = "android")]
mod android;

/// Adds the message and the table's own caches to it.
pub(crate) fn install(app: &mut App) {
    #[cfg(target_os = "android")]
    app.add_systems(PreUpdate, android::watch.before(hear));
    app.add_message::<LetGo>()
        .add_message::<AppLifecycle>()
        .add_systems(PreUpdate, hear)
        .add_systems(
            Update,
            // The materials first: each holds its card's picture.
            (
                crate::cardmat::let_go.run_if(resource_exists::<crate::cardmat::UiCardMaterials>),
                crate::table::let_go.run_if(resource_exists::<crate::table::SceneIndex>),
                crate::textures::let_go.run_if(resource_exists::<crate::textures::CardTextures>),
            )
                .chain(),
        );
}

/// Passes a warning on, and the moment before the app leaves the screen:
/// afterwards no frame runs that could act on one.
fn hear(mut lifecycle: MessageReader<AppLifecycle>, mut ask: MessageWriter<LetGo>) {
    let leaving = lifecycle
        .read()
        .any(|state| matches!(state, AppLifecycle::WillSuspend));
    if WARNED.swap(false, Ordering::AcqRel) || leaving {
        info!("memory: letting go of what is not looked at");
        ask.write(LetGo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Heard(usize);

    fn count(mut asked: MessageReader<LetGo>, mut heard: ResMut<Heard>) {
        heard.0 += asked.read().count();
    }

    /// What only the cache holds may go; what a node shows may not.
    #[test]
    fn a_picture_on_screen_is_told_from_one_only_kept() {
        let mut images = Assets::<Image>::default();
        let kept = images.add(Image::default());
        assert!(!shown(&kept));
        let node = kept.clone();
        assert!(shown(&kept));
        drop(node);
        assert!(!shown(&kept));
    }

    /// One test, because the warning is the process's.
    #[test]
    fn a_warning_and_leaving_the_screen_each_ask_once() {
        // Before the app stands, and twice: one frame hears it, once.
        warned();
        warned();
        let mut app = App::new();
        app.init_resource::<Heard>()
            .add_message::<LetGo>()
            .add_message::<AppLifecycle>()
            .add_systems(PreUpdate, hear)
            .add_systems(Update, count);
        let mut heard = |app: &mut App| {
            app.update();
            app.world().resource::<Heard>().0
        };
        assert_eq!(heard(&mut app), 1);
        assert_eq!(heard(&mut app), 1, "a quiet frame asks nothing");
        app.world_mut().write_message(AppLifecycle::WillSuspend);
        assert_eq!(heard(&mut app), 2);
        for state in [
            AppLifecycle::Suspended,
            AppLifecycle::WillResume,
            AppLifecycle::Running,
        ] {
            app.world_mut().write_message(state);
        }
        assert_eq!(heard(&mut app), 2, "coming back asks nothing");
    }
}
