//! The two Adventure markers the chat and its card preview look for. Where
//! Adventure is built (the desktop), they are the world crates' own. A build
//! without the world crates (the browser, Android, iOS) gets local markers
//! that nothing ever inserts, so the queries that ask for them stay empty and
//! the chat behaves as on a table with no Adventure.

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(crate) use baylee_client_world::WorldCamera;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(crate) use baylee_client_world_ui::AdventureCardLink;

/// Never inserted here: this build has no Adventure world.
#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
#[allow(
    dead_code,
    reason = "a marker only ever asked for, on a build without Adventure"
)]
#[derive(bevy::prelude::Component)]
pub(crate) struct WorldCamera;

/// Never inserted here: this build has no Adventure chat.
#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
#[allow(
    dead_code,
    reason = "a marker only ever asked for, on a build without Adventure"
)]
#[derive(bevy::prelude::Component)]
pub(crate) struct AdventureCardLink;
