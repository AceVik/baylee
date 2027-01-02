//! The standalone duel client, as a function rather than a `main`.
//!
//! A thin wrapper: create a window, install a host, open the duel. The
//! open-world client will do the same three things inside an app it already
//! owns, which is the point of keeping [`DuelPlugin`](crate::DuelPlugin) free
//! of any window or schedule of its own.
//!
//! Which front door depends on whether this launch was handed a seat: with a
//! game id and a seat token (from the environment natively, from the page's
//! query string in a browser) the duel opens straight against that table.
//! Without one the client shows its own lobby — sign in, pick a deck, take a
//! seat — and installs exactly the same [`NetworkHost`](crate::NetworkHost)
//! when it gets one. Nothing above the host can tell the two apart; that is
//! the whole point of the seam.
//!
//! It lives in the library and not in `main.rs` because a phone does not
//! start a program by calling `main`. Android loads a shared object and calls
//! `android_main`, which is what `#[bevy_main]` writes in
//! `baylee-client-android`; that entry point needs the same three steps, and
//! two copies of them would drift the first time one of them changed.

use crate::host::DuelHost;
use crate::{
    DuelCommand, DuelConfig, DuelPlugin, InstalledHost, LobbyPlugin, NetworkHost, SeatTicket,
};
use bevy::ecs::error::{BevyError, ContextExt};
use bevy::prelude::*;

mod errors;
#[cfg(any(test, baylee_mobile_pgo))]
mod mobile_pgo;
pub(crate) mod opening;
// PLATFORM(browser): only a browser has a page around the game.
#[cfg(target_arch = "wasm32")]
mod page;

/// Builds the app and runs it. Returns when the window closes.
pub fn run() {
    #[cfg(baylee_mobile_pgo)]
    {
        // Keep the normal entry and its cold paths in the instrumented
        // image. Otherwise the linker drops the lobby, and LLVM cannot
        // distinguish code never executed from functions missing entirely.
        // Never invoke it here: the training app cannot open player stores,
        // check seat tickets or start the lobby's background services.
        let _ = std::hint::black_box(run_player as fn());
        mobile_pgo::run();
    }
    #[cfg(not(baylee_mobile_pgo))]
    run_player();
}

fn run_player() {
    #[cfg(feature = "dev-control")]
    if let Err(reason) = crate::devctl::monitor_selection() {
        baylee_client_core::say_err!("{reason}");
        return;
    }
    // First, before anything reads a setting: this is a player's client and
    // may use their files. A test never comes through here, so a test never
    // touches them (`settings::store_is_open`).
    crate::settings::open_store();
    // Straight after: a crash from here on is written down for the next
    // start to report (#310).
    crate::report::install_panic_hook();
    // And what the last crash left of a local game's record is cut back to
    // its whole lines. Off the main thread: it reads every kept record once
    // (twenty, at most 64 MB together), and nothing waits on it.
    // PLATFORM(browser): a page's store puts a write in its place whole, so nothing is torn there.
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(crate::records::recover);
    // A passive dev-control window is never the active app, so macOS would
    // nap it (`devctl::keep_a_passive_window_awake`).
    #[cfg(all(feature = "dev-control", target_os = "macos"))]
    crate::devctl::keep_a_passive_window_awake();
    // Hot shader reload is watching from a root, and the wrong root reloads
    // nothing while looking exactly like the right one.
    #[cfg(all(feature = "dev-reload", not(target_arch = "wasm32")))]
    if let Err(reason) = watching_from_the_workspace_root() {
        baylee_client_core::say_err!("{reason}");
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    let auto_login = match crate::lobby::auto_login::from_args() {
        Ok(cfg) => cfg,
        Err(reason) => {
            baylee_client_core::say_err!("{reason}");
            return;
        }
    };
    // A ticket means somebody is already waiting at a table; anything else
    // starts at the lobby.
    let seated = match seated_host().context("Could not start the requested game") {
        Ok(host) => host,
        Err(reason) => {
            baylee_client_core::say_err!("{reason}");
            return;
        }
    };
    // The updater (#326) starts here, before the window, the renderer and
    // the lobby are built: its first check leaves at once, and is answered
    // while the rest starts. A browser build has none, an Android one adds
    // its own check below
    // (`docs/client/update.md` §"Updating").
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let updater = crate::update::native::begin(seated.is_some());
    // A `baylee:` link among the arguments (`crate::links`): a client
    // started without a launcher hands it to the one already running here
    // and ends before it opens a window; otherwise it is this client's, and
    // so is the door later links come through. After the updater, which is
    // what learns whether a launcher started this client.
    // PLATFORM(browser, mobile): only a desktop can have a second client started beside this one.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if seated.is_none() && !crate::links::door::start() {
        return;
    }

    // Before any window: Windows reads a process's AppUserModelID when its
    // first window appears.
    #[cfg(windows)]
    crate::window_icon::claim_taskbar_identity();

    let mut app = client_app(false);
    // The dev-control harness, when this build has it and the environment
    // asks for it. Added before the front door so a lobby session can be
    // driven too, not only a seated duel.
    #[cfg(feature = "dev-control")]
    if let Some(control) = crate::devctl::DevControlPlugin::from_env() {
        app.add_plugins(control);
    }
    if let Some(host) = seated {
        app.insert_resource(InstalledHost(host))
            .add_systems(Startup, open_duel);
    } else {
        app.add_plugins((crate::links::LinksPlugin, LobbyPlugin));
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        crate::world::install(&mut app);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(config) = auto_login {
            app.insert_resource(crate::lobby::auto_login::AutoLogin::new(config));
        }
        // The card cache's fill: only here, only with a lobby to steer it.
        // A seat ticket's client has no settled art base and fills nothing.
        crate::cachefill::start();
        // A debug build's panel for changing a language-model chair during
        // the game (`crate::tablellm`); a release build has none.
        if baylee_client_core::llmseat::seating::LIVE_CHANGES {
            app.add_plugins(crate::tablellm::TableLlmPlugin);
        }
    }
    if crate::testversion::marked() {
        app.add_plugins(crate::testversion::TestVersionPlugin);
    }
    // PLATFORM(android): the update is the download page, and the system has a back button.
    #[cfg(target_os = "android")]
    app.add_plugins(crate::update::phone::PhoneUpdatePlugin)
        .add_systems(PreUpdate, back_is_escape.before(bevy::input::InputSystems));
    // The updater's face, after the lobby, so its card stands over it.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    app.add_plugins(updater);
    app.run();
}

/// Android's back button arrives as a browser's back key, which no screen
/// reads. It means here what Escape means: the topmost thing closes. What no
/// Escape leaves, it leaves as a controller's button does.
// PLATFORM(android): as said.
#[cfg(target_os = "android")]
fn back_is_escape(
    mut keys: MessageMutator<bevy::input::keyboard::KeyboardInput>,
    mut went: MessageWriter<crate::pad::WentBack>,
) {
    use bevy::input::keyboard::Key;
    for key in keys.read() {
        if key.key_code == KeyCode::BrowserBack || key.logical_key == Key::BrowserBack {
            key.key_code = KeyCode::Escape;
            key.logical_key = Key::Escape;
            if key.state.is_pressed() && !key.repeat {
                went.write(crate::pad::WentBack);
            }
        }
    }
}

/// Shared window, renderer and table, before the front door chooses a host.
#[allow(clippy::too_many_lines)] // the app's assembly, in start-up order
fn client_app(training: bool) -> App {
    let assets = asset_root();
    let plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(primary_window()),
            // A watched agent run takes no real pointer: the window lets
            // clicks and hovers through to whatever lies under it, so a
            // person watching cannot nudge a check by moving the mouse
            // across it. Only dev-control's own input reaches the client.
            #[cfg(feature = "dev-control")]
            primary_cursor_options: Some(bevy::window::CursorOptions {
                hit_test: !crate::devctl::passive(),
                ..default()
            }),
            ..default()
        })
        .set(bevy::asset::AssetPlugin {
            // See `asset_root`: beside the executable for a packaged
            // desktop build, the crate's own dir under `cargo run`, and
            // trunk's `dist/assets` in a browser.
            file_path: assets.clone(),
            // This repo ships no `.meta` file at all — `find assets -name
            // '*.meta'` is empty — so the default `Always` asks for a
            // sibling that never exists, and what happens next is not a 404.
            // A static host for a single-page app answers an unknown path
            // with `index.html` and a **200**, so bevy read a page of HTML
            // as a RON `AssetMetaMinimal`, failed, and treated the *asset*
            // as failed with it: measured in Chrome against `trunk serve`,
            // all eight fonts errored and the browser client drew no text
            // anywhere — no life totals, no prompt, no button labels — while
            // the table, the cards and their Scryfall art (which come over
            // HTTP and not through the asset server) rendered perfectly. It
            // is set for every platform and not behind a `cfg`, because
            // `Never` is what this repo means everywhere and a browser is
            // only where it was noticed.
            meta_check: bevy::asset::AssetMetaCheck::Never,
            ..default()
        });
    // Card art over `http` and `https` (#250): bevy's own reader caches in
    // the working directory, and a desktop app started from Finder runs in
    // `/`. Before `AssetPlugin`, which builds its sources from what has been
    // registered by then. A browser build keeps bevy's reader.
    #[cfg(not(target_arch = "wasm32"))]
    let plugins = if training {
        plugins
    } else {
        plugins.add_before::<bevy::asset::AssetPlugin>(crate::artreader::ArtReaderPlugin::default())
    };
    // What this build refuses to let a driver do. Empty everywhere but on a
    // phone, where one feature bit keeps bevy off a compute shader PowerVR's
    // compiler aborts on; `crate::gpu::disabled_features` has the whole
    // chain. And what a software rasteriser is asked for: WebGPU's features
    // and limits, where bevy would ask for every one it lists and lavapipe
    // lists one wgpu cannot turn on (`crate::gpu::render_settings`). On a
    // desktop with a GPU this builds exactly the `RenderPlugin` bevy would
    // have, after one look at the adapter.
    let (render, probe) = crate::gpu::render_settings();
    let plugins = plugins.set(bevy::render::RenderPlugin {
        render_creation: render.into(),
        ..default()
    });

    // A driven run is silent unless asked (`devctl::silent`).
    #[cfg(feature = "dev-control")]
    let plugins = if crate::devctl::silent() {
        plugins.disable::<bevy::audio::AudioPlugin>()
    } else {
        plugins
    };

    let mut app = App::new();
    baylee_client_table::early::install(&mut app);
    errors::install(&mut app);
    #[cfg(baylee_mobile_pgo)]
    if training {
        mobile_pgo::art::install(&mut app);
    }
    app.insert_resource(ClearColor(Color::srgb(0.009, 0.013, 0.029)));
    app.add_plugins(plugins).add_plugins(DuelPlugin {
        config: DuelConfig::default(),
    });
    // What the renderer's settings were decided from, said once the logger
    // exists (`/health` names the adapter bevy then got).
    if let Some(probe) = probe {
        app.insert_resource(probe);
    }
    app.add_systems(Startup, crate::gpu::say_what_was_probed);
    // The music and the arrival's cover, at a table seated straight into
    // its game as behind the lobby: they follow the lobby's screens too, so
    // they stand above the duel and are not its to install.
    crate::music::install(&mut app);
    // Let the embedded training table play while its synthetic textures
    // upload, without waiting at the cover's image-readiness gate.
    if !training {
        crate::arrival::install(&mut app);
    }
    // How often a frame is drawn, and the device's other graphics and sound
    // knobs (`crate::quality`). After the plugins: it writes `WinitSettings`,
    // which `WinitPlugin` installs.
    app.add_plugins(crate::quality::QualityPlugin);
    app.add_plugins(baylee_client_table::softshadow::SoftShadowPlugin);
    crate::pixels::install(&mut app);
    crate::pipelines::install(&mut app);
    // Bevy's light work for a client with no light in it (`crate::unlit`).
    crate::unlit::install(&mut app);
    // A controller, wherever one can be read (`crate::pad`).
    crate::pad::install(&mut app);
    // A mouse switch that bounces clicks twice (`crate::chatter`).
    crate::chatter::install(&mut app);
    #[cfg(target_os = "macos")]
    app.add_systems(Startup, super::app_icon::install);
    if HIDDEN_UNTIL_DRAWN {
        opening::install(&mut app);
    }
    #[cfg(windows)]
    app.add_systems(Update, crate::keyboard_focus::keep_the_keyboard);
    #[cfg(feature = "dev-control")]
    app.add_systems(Startup, crate::devctl::configure_monitor);
    #[cfg(any(windows, target_os = "linux"))]
    app.add_systems(
        Update,
        crate::window_icon::install.run_if(not(resource_exists::<crate::window_icon::IconSet>)),
    );
    crate::arrival::start_login(&mut app);
    // PLATFORM(browser): the page's own waiting picture goes when the client
    // says so, and the page's clock moves the game on while nobody sees it.
    #[cfg(target_arch = "wasm32")]
    page::plugin(&mut app);
    // After the plugins, because `LogPlugin` is what installs the logger.
    // The one line that tells a packaged build reading its own fonts from a
    // build reading the build machine's: both start, and look, the same.
    info!("assets from {assets}");
    // A phone's run loop is not a desktop's. `WinitSettings::default()` is
    // `game()`, which asks for `UpdateMode::Continuous` — and on iOS winit
    // hands the thread to `UIApplicationMain`, where nothing then wakes the
    // run loop: the table draws one frame and the process sits in
    // `CFRunLoopRun` at 3% CPU, alive and never asked for another. `mobile()`
    // asks for a frame on a 1/60 s timer instead, which is a `WaitUntil` the
    // run loop honours by itself, and which bevy's own `winit_config.rs`
    // names "default settings for mobile".
    // PLATFORM(mobile): as said.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    app.insert_resource(bevy::winit::WinitSettings::mobile());
    app
}

/// The game's one window, as `run` opens it.
fn primary_window() -> Window {
    let mut window = Window {
        // "Baylee 0.1.0-beta.6" on every system's title bar and task
        // switcher (owner, 09.10.2026); the build number stays in the
        // front door's version line.
        title: format!("Baylee {}", crate::staging::VERSION),
        // Wayland's `app_id` and X11's `WM_CLASS`: the desktop
        // entry a Linux dock takes the icon from.
        name: Some(
            if option_env!("BAYLEE_STAGING_VERSION").is_some() {
                "baylee-staging"
            } else {
                crate::window_icon::APP_ID
            }
            .to_string(),
        ),
        // A regular decorated window: the system close /
        // minimize buttons stay available.
        fit_canvas_to_parent: true,
        ..default()
    };
    // Starts maximized (decorations kept). A phone has no
    // window manager to ask, and ignores it.
    // PLATFORM(ios): the window takes the display it is given, below.
    #[cfg(not(target_os = "ios"))]
    window.set_maximized(true);
    // On iOS a windowed request creates a 1280 × 720 point Metal layer
    // clipped by the phone. Let UIKit choose the landscape display bounds.
    #[cfg(target_os = "ios")]
    {
        window.mode =
            bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary);
    }
    // Hidden during monitor placement and initial setup (`opening`):
    // bevy shows a window at its default size and maximizes it
    // on the first frame, so a slow first frame stood as a white,
    // small window on Windows (3.7 s, `docs/client/perf-client.md`
    // §"Windows"). A browser's canvas and a phone's surface are
    // the page's and the system's to show.
    window.visible = !HIDDEN_UNTIL_DRAWN;
    #[cfg(feature = "dev-control")]
    if let Ok(Some(_)) = crate::devctl::monitor_selection() {
        // Startup centres it after winit has populated its monitor inventory,
        // then maximizes it on that display before making it visible.
        window.set_maximized(false);
    }
    // Reproducible viewport captures without desktop automation.
    // Only a dev-control build reads this test-only override.
    // The scale first: the size is logical, and is turned into
    // physical pixels at whatever factor stands when it is set.
    #[cfg(feature = "dev-control")]
    if let Some(scale) = crate::devctl::window_scale() {
        window.resolution.set_scale_factor_override(Some(scale));
    }
    #[cfg(feature = "dev-control")]
    if let Some((width, height)) = crate::devctl::window_size() {
        window.set_maximized(false);
        window.resolution.set(width, height);
    }
    // A watched agent run (`BAYLEE_DEV_PASSIVE=1`): opens
    // without the focus, see `primary_cursor_options` below. Since
    // bevy 0.20 an unfocused window no longer activates the app, so it
    // opens *behind* whatever the owner is using, and it stays there:
    // it no longer sits above every other window (owner, 29.10.2026).
    // wgpu acquires no drawable for a window macOS reports occluded
    // (`wgpu-hal` `metal::surface`), so a covered window draws nothing
    // and a `/screenshot` of it would come back black; the harness
    // lifts it above the others only while it captures
    // (`devctl::window::lift_while_capturing`).
    #[cfg(feature = "dev-control")]
    if crate::devctl::passive() {
        window.focused = false;
    }
    window
}

/// The host for a launch that was handed a seat, if it was handed one.
///
/// A ticket that is present but unusable is a hard stop rather than a quiet
/// fall back to the lobby: somebody is waiting at that table, and offering to
/// sign in somewhere else would be the worst possible answer to "the network
/// is down".
fn seated_host() -> Result<Option<Box<dyn DuelHost>>, BevyError> {
    #[cfg(feature = "dev-control")]
    if let Some(host) = crate::host::plane_table().context("Dealing a local plane table")? {
        return Ok(Some(host));
    }
    #[cfg(feature = "dev-control")]
    if let Some(host) =
        crate::host::snapshot::from_env().context("Loading a local test snapshot")?
    {
        return Ok(Some(host));
    }
    // A record or tape file a developer opens by hand (`BAYLEE_REPLAY`,
    // `docs/client/replay.md` §"Replays"): a report's record, every
    // perspective.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if let Some(path) = std::env::var_os("BAYLEE_REPLAY").filter(|p| !p.is_empty()) {
        let path = std::path::PathBuf::from(path);
        let (source, offers) = crate::replay::local::open_file(&path)
            .context("Opening the local replay selected by BAYLEE_REPLAY")?;
        let host = crate::replay::ReplayHost::new(
            source,
            baylee_client_core::replay::Perspective::Seat(baylee_core::ids::PlayerId::new(0)),
            baylee_client_core::replay::Verify::Note,
            offers,
            crate::replay::Origin {
                place: path
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
                started: None,
                viewer: baylee_core::ids::PlayerId::new(0),
                unshared: Vec::new(),
                ai_seats: Vec::new(),
            },
        );
        return Ok(Some(Box::new(host)));
    }
    let Some(ticket) = SeatTicket::discover() else {
        return Ok(None);
    };
    // Never the URL: it carries the seat token.
    let host = NetworkHost::connect(ticket)
        .map_err(|_| BevyError::error("Table connection unavailable"))
        .context("Connecting the assigned seat")?;
    Ok(Some(Box::new(host)))
}

fn open_duel(mut commands: MessageWriter<DuelCommand>) {
    commands.write(DuelCommand::Open);
}

/// Only the desktop owns its window. See [`opening`] for first presentation.
const HIDDEN_UNTIL_DRAWN: bool = crate::quality::DESKTOP_WINDOW;

/// Where the asset server looks.
///
/// On a desktop, the `assets` directory **beside the executable** when there
/// is one, which is where a packaged build ships it (#216); otherwise the
/// crate's own assets dir, baked in as an absolute path at build time, which
/// is what `cargo run` from anywhere needs. The order matters and was the
/// other way once: with only the baked path, a release binary built on CI
/// looked for its fonts under the runner's checkout, and on the owner's Mac a
/// packaged `.app` started identically with and without its bundled assets,
/// because both runs read the source tree. `target/debug/` has no `assets`,
/// so a development build still takes the baked path, and `dev-reload`'s own
/// `BEVY_ASSET_ROOT` check below is untouched by either.
///
/// Trunk copies the same dir to `dist/assets`, the browser's asset root. The
/// two mobile arms are the same silent failure the browser one is: a root
/// that is one level off loads no font, draws no glyph, and reports nothing.
fn asset_root() -> String {
    // PLATFORM(browser, android, ios): each packs the assets its own way.
    if cfg!(target_arch = "wasm32") {
        "assets".to_string()
        // PLATFORM(android): as said below.
    } else if cfg!(target_os = "android") {
        // Android hands out no path at all. Bevy reads through the APK's
        // `AssetManager`, whose root *is* the `assets/` directory the package
        // packed, so the base has to be empty rather than "assets" — which
        // would look inside `assets/assets`.
        String::new()
        // PLATFORM(ios): as said below.
    } else if cfg!(target_os = "ios") {
        // Beside the executable, inside the `.app` bundle: that is bevy's
        // own fallback when neither `BEVY_ASSET_ROOT` nor
        // `CARGO_MANIFEST_DIR` is set, and on a phone neither ever is.
        "assets".to_string()
    } else {
        std::env::current_exe()
            .ok()
            .and_then(|exe| Some(exe.parent()?.join("assets")))
            .filter(|beside| beside.is_dir())
            .map_or_else(
                || concat!(env!("CARGO_MANIFEST_DIR"), "/assets").to_string(),
                |beside| beside.to_string_lossy().into_owned(),
            )
    }
}

/// Refuses to start when `BEVY_ASSET_ROOT` is not the workspace root.
///
/// `embedded_asset!` files a shader under the path `file!()` gives it, and
/// cargo writes that relative to the **workspace** root; bevy's watcher
/// strips its own base path off every changed file before looking it up, and
/// that base is `CARGO_MANIFEST_DIR` — this package, two directories deeper —
/// unless `BEVY_ASSET_ROOT` says otherwise. If the two are not the same
/// directory then every lookup misses: no error, no warning, and a client
/// that looks like it is watching. A hard stop is the only honest answer,
/// because the reload is the entire point of the feature.
#[cfg(all(feature = "dev-reload", not(target_arch = "wasm32")))]
fn watching_from_the_workspace_root() -> Result<(), String> {
    use std::path::Path;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("this crate sits two directories under the workspace root");
    let asked = std::env::var("BEVY_ASSET_ROOT").unwrap_or_default();
    // Through `canonicalize`, so a trailing slash or a symlinked checkout is
    // not read as a different directory.
    let same = match (std::fs::canonicalize(&asked), std::fs::canonicalize(root)) {
        (Ok(set), Ok(here)) => set == here,
        _ => false,
    };
    if same {
        return Ok(());
    }
    Err(format!(
        "dev-reload needs BEVY_ASSET_ROOT={} (it is {:?}); with any other root the \
         shader watcher looks every changed file up in the wrong place and reloads nothing",
        root.display(),
        asked
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simulate a renderer which allows drawing into an invisible window.
    /// The first frame can arrive well after the third app update.
    #[test]
    fn the_window_is_shown_once_a_frame_is_drawn() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(
            bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16)),
        );
        opening::install(&mut app);
        app.world_mut().spawn((
            Window {
                visible: false,
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        let visible = |app: &mut App| {
            app.world_mut()
                .query::<&Window>()
                .single(app.world())
                .expect("one window")
                .visible
        };
        for _ in 0..12 {
            app.update();
            assert!(!visible(&mut app), "shown before a frame was drawn");
        }
        app.world().resource::<opening::FirstPaint>().complete();
        app.update();
        assert!(visible(&mut app), "never shown");
        assert!(app.world().contains_resource::<opening::FirstPaint>());
        app.update();
        assert!(!app.world().contains_resource::<opening::FirstPaint>());
    }

    /// The first few cold updates can each cost seconds under load. The
    /// mapped window gets its own chance to acquire a Metal drawable, even
    /// if the entire mapping deadline elapsed inside one startup update.
    #[test]
    fn a_slow_first_update_cannot_release_the_orchestra() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(
            bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs(4)),
        );
        opening::install(&mut app);
        let window = app
            .world_mut()
            .spawn((
                Window {
                    visible: false,
                    ..default()
                },
                bevy::window::PrimaryWindow,
            ))
            .id();
        app.update();
        app.update();
        assert!(app.world().get::<Window>(window).unwrap().visible);
        app.update();
        let paint = app.world().resource::<opening::FirstPaint>();
        paint.complete();
        app.update();
        assert!(!app.world().contains_resource::<opening::FirstPaint>());
    }

    /// The join with the pacer (`quality::QualityPlugin`): the window waiting
    /// for its frames is never paced as hidden. Windows sends a hidden window
    /// no event at all, not even the redraw winit asks for, so once the pacer
    /// paused it at 0 fps the loop could sleep before the first paint
    /// arrived. 0.2.3-beta.o1 on Windows played its music in a
    /// process with no window on screen and none in the taskbar (28.11.2026;
    /// the pause came with 84b743bca, 15.11.2026). The loop below is winit's
    /// as it stood there: the app updates again only while its own wait can
    /// run out.
    #[test]
    fn the_pacer_never_parks_the_window_before_it_is_shown() {
        use bevy::winit::{UpdateMode, WinitSettings};
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_message::<bevy::window::CursorMoved>()
            .add_message::<bevy::window::WindowOccluded>()
            .insert_resource(WinitSettings::game())
            .insert_resource(crate::settings::ClientSettings::default())
            .add_plugins(crate::quality::QualityPlugin)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(100),
            ));
        opening::install(&mut app);
        app.world_mut().spawn((
            Window {
                visible: false,
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        let visible = |app: &mut App| {
            app.world_mut()
                .query::<&Window>()
                .single(app.world())
                .expect("one window")
                .visible
        };
        // `Duration::MAX` is the wait winit cannot add to an instant, so it
        // waits for an event instead (`bevy_winit`'s `redraw_requested`).
        let sleeps_for_good = |mode: UpdateMode| matches!(mode, UpdateMode::Reactive { wait, .. } if wait == Duration::MAX);
        let mut updates = 0;
        while !visible(&mut app) {
            let settings = app.world().resource::<WinitSettings>();
            assert!(
                !sleeps_for_good(settings.focused_mode)
                    && !sleeps_for_good(settings.unfocused_mode),
                "paced to sleep after {updates} updates with the window still hidden: \
                 nothing would ever wake it"
            );
            assert!(
                updates < 40,
                "a missing GPU signal must not hide the client forever"
            );
            app.update();
            updates += 1;
        }
        app.update();
        assert!(app.world().contains_resource::<opening::FirstPaint>());
        for _ in 0..85 {
            app.update();
        }
        assert!(!app.world().contains_resource::<opening::FirstPaint>());
    }
}
