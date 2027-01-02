//! The dev-control harness: drive and read this client without its window.
//!
//! A loopback HTTP server that presses keys, moves the pointer, dumps what
//! the client believes about the game, and saves a screenshot — so a duel can
//! be played, inspected and photographed while the window sits behind
//! everything else on the desktop. It exists because the alternative is
//! bringing a window to the front, pressing a key by hand and looking at it,
//! which is neither repeatable nor available to anything automated.
//!
//! Three decisions are load-bearing:
//!
//! **It is a compile-time feature (`dev-control`), not a runtime switch.** A
//! remote-control socket inside a game binary is a cheat vector, and the only
//! guarantee worth having is that the code is absent from the shipped build.
//! Binding to loopback is the second lock, never the first.
//!
//! **Keys are written into bevy's [`ButtonInput<KeyCode>`], not synthesised as
//! OS events.** That is both simpler and *more* faithful: `crate::keys` reads
//! exactly that resource, so an injected press goes through the account's
//! `Keymap` like any other — the keymap being the part most worth exercising.
//! It also means focus is irrelevant, which is the whole point.
//!
//! **The state dump is structured, not pixels.** [`crate::Duel`] already holds
//! the view, the board model, the interaction state and the last error, so
//! `/state` answers questions a screenshot cannot ("which targets is it
//! offering?") and can be asserted against. Screenshots answer the questions
//! it cannot: layout, colour, whether anything is drawn at all.
//!
//! The one thing it also has to answer is **where** — `cards` gives every
//! drawn card's box in the logical pixels `/pointer` takes, because the
//! alternative is finding a card by eye on a downscaled screenshot and doing
//! it again every time a lane repacks. See [`state::cards_json`].
//!
//! # Protocol
//!
//! ```text
//! GET  /health                     → {"ok":true,"frame":1234,"width":…,"adapter":{"device_type":"Cpu",…}}
//! GET  /monitors                   → native monitor indices and physical rectangles
//! GET  /state                      → the dump below
//! POST /key      {"name":"Space","shift":false,"hold":false,"release":false}
//! POST /text     {"text":"dev@baylee.local"}
//! POST /pointer  {"x":100,"y":200,"button":"left","press":true,"hold":false,"release":false}
//! POST /pointer/native {}          (after release: return to physical mouse movement)
//! POST /pointer/glide  {"x":100,"y":200,"ms":900}   (travels there, answers on arrival)
//! POST /pointer/draw   {"on":true}                   (draws it, for a film or somebody watching)
//! POST /touch    {"id":1,"phase":"start","x":100,"y":200} (start, move, end or cancel)
//! POST /scroll   {"y":-3}   (wheel lines, over wherever the pointer is; "x" turns it sideways)
//! POST /screenshot {"path":"/tmp/table.png"}   (replies once written)
//! POST /recording/start {"duration_ms":3000,"fps":15}
//! GET  /recording/status
//! POST /recording/stop {"cancel":false}       (poll until drained)
//! POST /timescale {"speed":0.1}   (the whole picture, a tenth as fast)
//! POST /pause    {"paused":false}   (absent or true stops the clock)
//! POST /step     {"frames":6}   (replies once they have run)
//! POST /music    {"scene":"Lobby"} (`music::Scene` by name; {"auto":true} gives it back;
//!                {"scene":"Table","stinger":"epic"} or "call" fires a stinger)
//! POST /season   {"at":"2026-12-31T23:59:50"} (the lobby's clock, as if started then;
//!                "watched":true sets it in front of the player; {} gives the wall's back)
//! POST /sky      {"hour":19.75}   (the table's sky at that hour, at once; "ease":true lets
//!                it get there as a change of setting does; {} gives the player's clock back)
//! POST /perf     {"reset":true}   (frame time, entities, systems, allocations, and with
//!                `BAYLEE_DEV_GPU=1` each render pass's GPU time; `perf`)
//! POST /hide     {"what":"felt","hidden":true}   (one material's entities away)
//! POST /msaa     {"samples":1,"fxaa":false}   (every camera's multisampling, and FXAA)
//! POST /scene    {"own":true,"scale":0.6}   (the table's scene in one pass or Bevy's two, and its
//!                size as a part of the window's; `scenepass`)
//! POST /layers   {"x":500,"y":300}   (how often the interface paints each pixel, and what lies
//!                over that point; `layers`)
//! POST /executor {"single":true}   (every schedule on one thread, or back;
//!                "render":true: those of the render world instead)
//! POST /allocs   {"every":31}   (keep every 31st allocation's stack; `{}` stops and reports)
//! POST /changed  {"frames":60}   (count what is marked changed over 60 frames; `{}` reports)
//! POST /reveal   {"count":3}   (another seat reveals this seat's first 3 hand cards: the sheet only)
//! ```
//!
//! The last eight measure rather than drive: `docs/client/perf-client.md`
//! has what they found and how a measurement is taken with them.
//!
//! The last three are one tool. Almost everything worth photographing here is
//! over before a screenshot can be asked for — a card's exit lives 0.55 s —
//! so pause the clock, step it a handful of frames at a time and photograph
//! each one, or slow the whole picture to a tenth and watch it at leisure.
//! Both work on `Time<Virtual>`, which is what `table::glide`, `table::retire`,
//! the sheen clock and every shader's `globals.time` read through, so the
//! parts of one movement stay together. `pump` counts frames rather than
//! seconds, which is what keeps the harness answering while the clock is
//! stopped.
//!
//! Run it with `BAYLEE_DEV_CONTROL=28770 cargo run -p baylee-client
//! --features dev-control`, then `curl -s localhost:28770/state`.

mod archetypes;
mod changed;
mod chat_film;
mod contacts;
mod filming;
mod hand;
mod heap;
mod images;
mod layers;
mod music;
mod pad;
mod perf;
mod recording;
mod reveal;
mod seed;
mod state;
mod touch;
mod window;

pub(crate) use window::{configure_monitor, monitor_selection};

use state::{Believed, quoted, state_dump};

pub use perf::CountingAlloc;

use crate::Duel;
use crate::settings::ClientSettings;
use baylee_client_core::Interaction;
use baylee_client_core::i18n::{Lang, Phrase, Refusal};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKeyCode};
use bevy::input::mouse::MouseButtonInput;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent};
use std::io::{BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

/// How long a request waits for the app to answer before giving up.
///
/// Generous on purpose: a frame is 16 ms, but a cold asset load or a blocked
/// main thread can stall one for a while, and a spurious timeout in a test
/// harness is worse than a slow one.
const REPLY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// Optional logical viewport for repeatable phone/tablet/desktop captures.
/// Invalid or excessive sizes leave the normal maximized window untouched.
pub(crate) fn window_size() -> Option<(f32, f32)> {
    let value = std::env::var("BAYLEE_DEV_WINDOW").ok()?;
    let (width, height) = value.split_once('x')?;
    let width: u16 = width.parse().ok()?;
    let height: u16 = height.parse().ok()?;
    ((320..=7680).contains(&width) && (320..=4320).contains(&height))
        .then_some((f32::from(width), f32::from(height)))
}

/// `/advent {"action":"calendar"}` (`"lobby"` seeds the same calendar closed, its plaque in
/// the lobby), or `{"action":"launch","door":1}` (or `"hint"`, `"restart"`,
/// `"leave"`, `"victory"`, `"resend"`): drives the offline Advent calendar dialog, 3D table, and HUD
/// during `dev-control` verification. `"victory"` takes an optional `"submission"`
/// (`"official_only"` by default, `"unavailable"`, `"closed"`, `"rejected"`, `"pending"`) so each
/// answer of the gateway can be drawn without a server. "appearance" opens
/// an offline, read-only deck with eight example designs. A passive desktop
/// with `BAYLEE_E2E_COSMETICS` can use `local_appearance` instead, then
/// `local_table` after launching its local puzzle. `example_gallery` and
/// `example_table` show the designs of the directory `BAYLEE_DEV_LOOKS`
/// (`data/looks/examples`) instead: an offline deck's picker
/// (`"deck"`, `"sleeve"`, `"playmat"`), and the seats of the running offline
/// table (`"wear":[{"seat":0,"sleeve":"night-watch","playmat":"moonlit-falls"}]`).
#[allow(clippy::too_many_arguments)] // The fixture uses optional resources from separate plugins.
fn stage_advent(
    mut appearance: Option<ResMut<crate::lobby::deck_appearance::Page>>,
    mut control: ResMut<DevControl>,
    mut out: Option<MessageWriter<crate::advent_duel::AdventCommand>>,
    mut advent: Option<ResMut<crate::advent_duel::AdventDuel>>,
    mut book: Option<ResMut<crate::lobby::advent::Book>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut next: Option<ResMut<NextState<crate::DuelPhase>>>,
    mut lobby: Option<ResMut<crate::lobby::LobbyState>>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))] duel: Option<Res<Duel>>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))] mut looks: Option<
        ResMut<crate::event_cosmetics::MatchLooks>,
    >,
) {
    if control.advent_jobs.is_empty() {
        return;
    }
    for job in std::mem::take(&mut control.advent_jobs) {
        // Direct snapshots and replay files open a table without LobbyPlugin.
        // Complete the request even when this application has no calendar.
        let Some(out) = out.as_mut() else {
            let _ = job
                .reply
                .send(r#"{"error":"advent unavailable"}"#.to_owned());
            continue;
        };
        let answer = match serde_json::from_str::<AdventAsk>(&job.body) {
            Ok(ask) => match ask.action.as_str() {
                "appearance" | "local_appearance" => stage_gallery(
                    book.as_deref_mut(),
                    images.as_deref_mut(),
                    appearance.as_deref_mut(),
                    lobby.as_deref_mut(),
                    ask.action == "local_appearance",
                ),
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                "local_table" | "local_frames" => inspect_local_gallery(
                    ask.action.as_str(),
                    book.as_mut(),
                    images.as_deref(),
                    lobby.as_deref(),
                    advent.as_deref(),
                    duel.as_deref(),
                    looks.as_mut(),
                ),
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                "example_gallery" => example_gallery(
                    book.as_deref_mut(),
                    images.as_deref_mut(),
                    appearance.as_deref_mut(),
                    lobby.as_deref_mut(),
                    ask.deck.as_deref().unwrap_or("Deck"),
                    [ask.sleeve.as_deref(), ask.playmat.as_deref()],
                ),
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                "example_table" => example_table(
                    book.as_deref_mut(),
                    images.as_deref_mut(),
                    lobby.as_deref(),
                    duel.as_deref(),
                    looks.as_deref_mut(),
                    &ask.wear,
                ),
                "calendar" | "lobby" | "gifts" => stage_calendar(
                    book.as_deref_mut(),
                    images.as_deref_mut(),
                    lobby.as_deref_mut(),
                    &ask.action,
                ),
                "launch" => {
                    out.write(crate::advent_duel::AdventCommand::Launch {
                        year: ask.year,
                        door: ask.door,
                        already_claimed: false,
                    });
                    format!("{{\"ok\":true,\"door\":{}}}", ask.door)
                }
                "hint" | "restart" | "leave" | "resend" => {
                    use crate::advent_duel::{AdventCommand, ReturnTarget};
                    out.write(match ask.action.as_str() {
                        "hint" => AdventCommand::ToggleHint,
                        "restart" => AdventCommand::Restart,
                        "leave" => AdventCommand::Leave(ReturnTarget::Calendar),
                        _ => AdventCommand::Resubmit,
                    });
                    "{\"ok\":true}".to_string()
                }
                "victory" => stage_advent_victory(
                    ask.submission.as_deref(),
                    book.as_deref(),
                    advent.as_deref_mut(),
                    next.as_deref_mut(),
                ),
                other => format!("{{\"error\":\"unknown action {other}\"}}"),
            },
            Err(why) => format!("{{\"error\":\"{why}\"}}"),
        };
        let _ = job.reply.send(answer);
    }
}

/// What one `/advent` request says.
#[derive(serde::Deserialize)]
struct AdventAsk {
    action: String,
    #[serde(default = "first_door")]
    door: u8,
    #[serde(default = "this_year")]
    year: u16,
    #[serde(default)]
    submission: Option<String>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[serde(default)]
    deck: Option<String>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[serde(default)]
    sleeve: Option<String>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[serde(default)]
    playmat: Option<String>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[serde(default)]
    wear: Vec<crate::lobby::advent::examples::Outfit>,
}

const fn first_door() -> u8 {
    1
}

const fn this_year() -> u16 {
    2026
}

/// The calendar, the lobby with the calendar's entry, or two unseen personal
/// gifts, without an account.
fn stage_calendar(
    book: Option<&mut crate::lobby::advent::Book>,
    images: Option<&mut Assets<Image>>,
    lobby: Option<&mut crate::lobby::LobbyState>,
    screen: &str,
) -> String {
    let (Some(book), Some(images)) = (book, images) else {
        return r#"{"error":"advent book unavailable"}"#.to_owned();
    };
    if screen == "calendar" {
        book.seed_dev_calendar(images);
    } else if screen == "gifts" {
        book.seed_gifts(images);
    } else {
        book.seed_dev_lobby(images);
        if let Some(lobby) = lobby {
            lobby.seeded_activities = true;
        }
    }
    serde_json::json!({"ok": true, "screen": screen}).to_string()
}

/// A separate preview inventory without an account or persistence.
fn stage_gallery(
    book: Option<&mut crate::lobby::advent::Book>,
    images: Option<&mut Assets<Image>>,
    page: Option<&mut crate::lobby::deck_appearance::Page>,
    lobby: Option<&mut crate::lobby::LobbyState>,
    local: bool,
) -> String {
    if let (Some(book), Some(images), Some(page), Some(lobby)) = (book, images, page, lobby)
        && lobby.central_handle().is_none()
    {
        if local {
            #[cfg(any(target_os = "android", target_os = "ios"))]
            return r#"{"error":"desktop only"}"#.to_string();
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                if !passive() {
                    return r#"{"error":"passive client required"}"#.to_string();
                }
                if let Err(message) = book.seed_local_gallery(images) {
                    return serde_json::json!({"error":message}).to_string();
                }
            }
        } else {
            book.seed_gallery(images);
        }
        lobby.seeded_activities = true;
        page.dev_gallery();
        r#"{"ok":true,"screen":"appearance"}"#.to_string()
    } else {
        r#"{"error":"offline lobby required"}"#.to_string()
    }
}

/// An offline deck's picker filled with the directory's example designs.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn example_gallery(
    book: Option<&mut crate::lobby::advent::Book>,
    images: Option<&mut Assets<Image>>,
    page: Option<&mut crate::lobby::deck_appearance::Page>,
    lobby: Option<&mut crate::lobby::LobbyState>,
    deck: &str,
    [sleeve, playmat]: [Option<&str>; 2],
) -> String {
    let (Some(book), Some(images), Some(page), Some(lobby)) = (book, images, page, lobby) else {
        return r#"{"error":"no lobby"}"#.to_owned();
    };
    if !passive() || lobby.central_handle().is_some() {
        return r#"{"error":"passive offline client required"}"#.to_owned();
    }
    match book.seed_examples(images, sleeve, playmat) {
        Ok(look) => {
            lobby.seeded_activities = true;
            page.dev_gallery_of(deck, look);
            r#"{"ok":true,"screen":"appearance"}"#.to_owned()
        }
        Err(why) => serde_json::json!({ "error": why }).to_string(),
    }
}

/// The seats of the running offline table in the directory's example designs.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn example_table(
    book: Option<&mut crate::lobby::advent::Book>,
    images: Option<&mut Assets<Image>>,
    lobby: Option<&crate::lobby::LobbyState>,
    duel: Option<&Duel>,
    looks: Option<&mut crate::event_cosmetics::MatchLooks>,
    wear: &[crate::lobby::advent::examples::Outfit],
) -> String {
    let (Some(book), Some(images), Some(looks)) = (book, images, looks) else {
        return r#"{"error":"no table"}"#.to_owned();
    };
    if !passive()
        || lobby.is_none_or(|lobby| lobby.central_handle().is_some())
        || duel.is_none_or(|duel| duel.view.is_none() || duel.watching || duel.replay.is_some())
    {
        return r#"{"error":"a passive client at an offline table required"}"#.to_owned();
    }
    match book
        .seed_examples(images, None, None)
        .and_then(|_| book.example_looks(wear))
    {
        Ok(dressed) => {
            *looks = dressed;
            r#"{"ok":true}"#.to_owned()
        }
        Err(why) => serde_json::json!({ "error": why }).to_string(),
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn inspect_local_gallery(
    action: &str,
    book: Option<&mut ResMut<crate::lobby::advent::Book>>,
    images: Option<&Assets<Image>>,
    lobby: Option<&crate::lobby::LobbyState>,
    advent: Option<&crate::advent_duel::AdventDuel>,
    duel: Option<&Duel>,
    looks: Option<&mut ResMut<crate::event_cosmetics::MatchLooks>>,
) -> String {
    if !passive() || lobby.is_none_or(|lobby| lobby.central_handle().is_some()) {
        return r#"{"error":"passive offline client required"}"#.to_string();
    }
    if action == "local_frames" {
        return if let Some(frames) = book.and_then(|book| book.local_frames(images?)) {
            serde_json::json!({"ok":true, "frames":frames}).to_string()
        } else {
            r#"{"error":"local gallery required"}"#.to_string()
        };
    }
    if advent.is_some_and(crate::advent_duel::AdventDuel::is_active)
        && let Some(view) = duel
            .filter(|d| !d.watching && d.replay.is_none())
            .and_then(|d| d.view.as_ref())
        && let Some(other) = view.seats.iter().find(|s| s.player != view.seat)
        && let Some(looks) = looks.filter(|looks| looks.table().is_none())
        && let Some(local) =
            book.and_then(|book| book.local_puzzle_looks(view.seat.get(), other.player.get()))
    {
        **looks = local;
        r#"{"ok":true}"#.to_string()
    } else {
        r#"{"error":"offline puzzle and local gallery required"}"#.to_string()
    }
}

/// `/advent {"action":"victory"}`: the running puzzle is won and the
/// gateway's `submission` answer is drawn on the finish screen.
fn stage_advent_victory(
    submission: Option<&str>,
    book: Option<&crate::lobby::advent::Book>,
    advent: Option<&mut crate::advent_duel::AdventDuel>,
    next: Option<&mut NextState<crate::DuelPhase>>,
) -> String {
    use crate::advent_duel::SubmissionState;
    let Some(adv) = advent else {
        return "{\"error\":\"no active advent puzzle\"}".to_string();
    };
    let Some(active) = adv.active.as_mut() else {
        return "{\"error\":\"no active advent puzzle\"}".to_string();
    };
    let submission = match submission {
        Some("unlocked") => {
            let Some(reward) = book.and_then(|b| b.dev_prize(active.door)) else {
                return r#"{"error":"seed a local prize for this door first"}"#.into();
            };
            SubmissionState::Unlocked {
                door_state: Some(baylee_account::advent::DoorState::Claimed),
                reward: Some(Box::new(reward)),
            }
        }
        None | Some("official_only") => SubmissionState::OfficialOnly,
        Some("unavailable") => SubmissionState::Unavailable,
        Some("closed") => SubmissionState::Closed,
        Some("rejected") => SubmissionState::Rejected,
        Some("pending") => SubmissionState::Pending,
        Some(_) => return "{\"error\":\"unknown submission\"}".to_string(),
    };
    active.outcome = Some(crate::advent_duel::PuzzleOutcome::Victory);
    active.submission = submission;
    adv.touch();
    if let Some(next) = next {
        next.set(crate::DuelPhase::Finished);
    }
    "{\"ok\":true}".to_string()
}

/// `/reveal {"count":3}`: a reveal by another seat of this seat's first
/// hand cards, stood up as a host's line would (`reveal.rs`).
fn stage_reveals(mut control: ResMut<DevControl>, duel: Option<ResMut<Duel>>) {
    if control.reveal_jobs.is_empty() {
        return;
    }
    let mut duel = duel;
    for job in std::mem::take(&mut control.reveal_jobs) {
        let answer = match duel.as_mut() {
            Some(duel) => reveal::stage(&job.body, duel),
            None => "{\"error\":\"no duel\"}".to_string(),
        };
        let _ = job.reply.send(answer);
    }
}

/// `/seed`: large data for a fixed scenario (`seed.rs`); `/images`: what the
/// image assets hold (`images.rs`).
#[allow(clippy::too_many_arguments)]
fn seed_the_scenario(
    mut commands: Commands,
    mut film: ResMut<chat_film::Film>,
    mut control: ResMut<DevControl>,
    host: Option<ResMut<crate::social::SocialHost>>,
    lobby: Option<ResMut<crate::lobby::LobbyState>>,
    duel: Option<ResMut<Duel>>,
    (images, device): (
        Res<Assets<Image>>,
        Option<Res<bevy::render::renderer::RenderDevice>>,
    ),
    assets: Res<AssetServer>,
    mut textures: Option<ResMut<crate::textures::CardTextures>>,
    mut rows: Option<ResMut<crate::lobby::thumbnails::Cache>>,
    mut previews: Option<ResMut<crate::cardmat::UiCardMaterials>>,
    mut pictures: Option<ResMut<seed::Pictures>>,
    mut theme: Option<ResMut<crate::feltmat::ActiveTableTheme>>,
    mut journey: Option<ResMut<crate::arrival::Journey>>,
    mut manage: Option<ResMut<crate::lobby::manage::Page>>,
    mut dev_preview: Option<ResMut<crate::arrival::DevPreview>>,
) {
    if control.seed_jobs.is_empty() {
        return;
    }
    let (mut host, mut lobby, mut duel) = (host, lobby, duel);
    for job in std::mem::take(&mut control.seed_jobs) {
        let answer = if let Some(reply) = film.request(&job.body, host.as_deref_mut()) {
            reply
        } else if job.path == "/images" {
            if job.body.contains("start_over") {
                images::start_over(
                    textures.as_deref_mut(),
                    rows.as_deref_mut(),
                    previews.as_deref_mut(),
                )
            } else if job.body.contains("pictures") {
                images::pictures(&images, &assets, textures.as_deref(), rows.as_deref())
            } else if job.body.contains("allocator") {
                images::allocator(device.as_deref())
            } else {
                images::answer(&images, &assets)
            }
        } else {
            crate::lobby::ranked_profile::table::sample::seed(&job.body, &mut commands);
            if let Some(home) = seed::lay_the_home(&job.body) {
                commands.insert_resource(home);
            }
            if let Some(book) = seed::lay_the_book(&job.body) {
                seed::open_the_book(book, &mut commands);
            }
            seed::apply_visual_overrides(
                &job.body,
                theme.as_deref_mut(),
                journey.as_deref_mut(),
                dev_preview.as_deref_mut(),
            );
            let lang = lobby.as_deref().map_or_default(|state| state.lobby.lang());
            crate::lobby::manage::seed::administer(&job.body, manage.as_deref_mut(), lang);
            crate::social::attach::scene::stage(&job.body, &mut commands);
            crate::social::media::scene::stage(&job.body, &mut commands);
            seed::answer(
                &job.body,
                host.as_deref_mut(),
                lobby.as_deref_mut(),
                duel.as_deref_mut(),
                pictures.as_deref_mut(),
            )
        };
        let _ = job.reply.send(answer);
    }
}

/// The text step `/shell` names: `xs s m l xl`.
fn text_step(name: &str) -> Option<crate::shellkit::TextSize> {
    Some(match name {
        "xs" => crate::shellkit::TextSize::Xs,
        "s" => crate::shellkit::TextSize::S,
        "m" => crate::shellkit::TextSize::M,
        "l" => crate::shellkit::TextSize::L,
        "xl" => crate::shellkit::TextSize::Xl,
        _ => return None,
    })
}

/// The stage of signing in `/shell` names; any other word ends the show.
fn auth_stage(name: &str) -> Option<crate::lobby::front::progress::AuthDemo> {
    use crate::lobby::front::progress::AuthDemo;
    Some(match name {
        "connecting" => AuthDemo::Connecting,
        "authenticating" => AuthDemo::Authenticating,
        "queued" => AuthDemo::Queued {
            position: Some(3),
            estimated_seconds: Some(12),
        },
        "opening" => AuthDemo::OpeningSession,
        _ => return None,
    })
}

/// Holds the layout to a finger's or a mouse's, or lets it follow the hand.
fn input_knob(commands: &mut Commands, body: &str) -> Option<String> {
    use crate::shellkit::{InputClass, size::PinnedInput};
    let input = field(body, "input")?;
    match input {
        "touch" => commands.insert_resource(PinnedInput(InputClass::Touch)),
        "pointer" => commands.insert_resource(PinnedInput(InputClass::Pointer)),
        "auto" => commands.remove_resource::<PinnedInput>(),
        _ => return None,
    }
    Some(format!("\"input\":{}", quoted(input)))
}

/// A phone's keyboard over the window's foot, so many points high.
fn keyboard_knob(
    body: &str,
    soft: Option<&mut crate::softkeys::SoftKeyboard>,
    window: Option<&Window>,
) -> Option<String> {
    let points = field(body, "keyboard")?.parse::<f32>().ok()?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a height
    soft?.pretend((points.max(0.0) * window?.scale_factor()) as u32);
    Some(format!("\"keyboard\":{points}"))
}

/// `/shell {"text_size":"xl","lang":"de","input":"touch","gallery":"true","update_ready":"9.9.9"}`:
/// the shell's knobs, for its checks (every field optional).
///
/// `text_size` is the device's step (`xs s m l xl`); `lang` the interface's
/// language (a code in `Lang::ALL`), in both settings and lobby; `input` pins the
/// input class (`touch pointer`, `auto` unpins it); `gallery` opens or
/// closes the kit's gallery; `update` (an object) feeds the update card a
/// state (`update::native::dev`); `filming` takes the tools out of the
/// table's picture (`filming.rs`). In the isolated ranked lobby, `card_fill`
/// selects a cache reading (`downloading`, `budget` or `off`). `assistant`
/// makes up an account for the zone dialog's assistant, or answers what it
/// asked (`zone_assistant::fixture`). Nothing is written to the settings
/// file.
#[allow(clippy::too_many_arguments)] // One optional resource per knob, each of its own plugin.
fn shell_knobs(
    mut commands: Commands,
    mut control: ResMut<DevControl>,
    settings: Option<ResMut<ClientSettings>>,
    gallery: Option<ResMut<crate::shellkit::gallery::Gallery>>,
    lobby: Option<ResMut<crate::lobby::LobbyState>>,
    auth_progress: Option<ResMut<crate::lobby::front::progress::AuthProgressMemory>>,
    notice: Option<ResMut<crate::update::UpdateNotice>>,
    mut filming: Option<ResMut<filming::Filming>>,
    (mut soft, windows): (
        Option<ResMut<crate::softkeys::SoftKeyboard>>,
        Query<&Window>,
    ),
) {
    if control.shell_jobs.is_empty() {
        return;
    }
    let (mut settings, mut gallery, mut lobby, mut auth_progress, mut notice) =
        (settings, gallery, lobby, auth_progress, notice);
    for job in std::mem::take(&mut control.shell_jobs) {
        let body = job.body.as_str();
        // Empty or unavailable knobs still yield a valid JSON response.
        let mut said = vec![r#""ok":true"#.to_string()];
        if let (Some(step), Some(settings)) = (
            field(body, "text_size").and_then(text_step),
            settings.as_mut(),
        ) {
            settings.text_size = step;
            said.push(format!("\"text_size\":{}", step.step()));
        }
        if let Some(code) = field(body, "lang")
            && let Some(lang) = Lang::ALL.into_iter().find(|lang| lang.code() == code)
        {
            if let Some(settings) = settings.as_mut() {
                settings.lang = code.to_string();
            }
            if let Some(lobby) = lobby.as_mut() {
                lobby.lobby.set_lang(lang);
            }
            said.push(format!("\"lang\":{}", quoted(code)));
        }
        said.extend(input_knob(&mut commands, body));
        said.extend(keyboard_knob(
            body,
            soft.as_deref_mut(),
            windows.iter().next(),
        ));
        if let Some(filming) = filming.as_deref_mut() {
            said.extend(filming.told(field(body, "filming")));
        }
        if let (Some(open), Some(gallery)) = (field(body, "gallery"), gallery.as_mut()) {
            gallery.open = open == "true";
            said.push(format!("\"gallery\":{}", gallery.open));
        }
        if let (Some(page), Some(lobby)) = (field(body, "lan"), lobby.as_mut()) {
            said.push(format!("\"lan\":{}", crate::lobby::lan::stage(lobby, page)));
        }
        if let (Some(scene), Some(lobby)) = (field(body, "draft"), lobby.as_mut()) {
            let shown = crate::lobby::ranked::visual_fixture::fixture_session(lobby)
                && crate::lobby::drafting::fixture::stage(lobby, scene);
            said.push(format!("\"draft\":{shown}"));
        }
        if let Some(lobby) = lobby.as_mut() {
            said.extend(lobby_fixtures(&mut commands, lobby, body));
        }
        if let (Some(stage), Some(mem)) = (field(body, "auth_demo"), auth_progress.as_mut()) {
            mem.demo = auth_stage(stage);
            said.push(format!("\"auth_demo\":{}", quoted(stage)));
        }
        // A ready update, faked for the restart's live check: the notice
        // offers "Restart now" as a verified, staged release would. A
        // development build installs nothing on the way out, so the restart
        // starts this same build again.
        if let (Some(version), Some(notice)) = (field(body, "update_ready"), notice.as_mut()) {
            notice.shown = Some(crate::update::Shown::Ready {
                version: version.to_string(),
                page: "http://127.0.0.1/".to_string(),
            });
            notice.hidden = false;
            said.push(format!("\"update_ready\":{}", quoted(version)));
        }
        // Every state of the update card, fed as the updater's thread
        // reports it (`update::native::dev`): `{"update":{"stage":…}}`.
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Some(fed) = crate::update::native::dev_feed(body) {
            said.push(fed);
        }
        let _ = job.reply.send(format!("{{{}}}", said.join(",")));
    }
}

/// The lobby's made-up scenes for a picture: a signed-in account, the ranked
/// page, a card fill's stage, a sample deck, a hosted room and the ban lists.
fn lobby_fixtures(
    commands: &mut Commands,
    lobby: &mut crate::lobby::LobbyState,
    body: &str,
) -> Vec<String> {
    use crate::lobby::ranked::visual_fixture;

    let mut said = Vec::new();
    // `central_lobby` signs a made-up account in at Baylee Central,
    // `account_page` says what its account page read.
    let sign_in = field(body, "central_lobby") == Some("true");
    let page = field(body, "account_page");
    said.extend(crate::account::show_sample(lobby, sign_in, page));
    if let Some(scene) = field(body, "quick_sign_in") {
        let phone = field(body, "phone") == Some("true");
        let shown = crate::lobby::central::program::device_scene(lobby, scene, phone);
        said.push(format!("\"quick_sign_in\":{shown}"));
    }
    if field(body, "ranked_lobby") == Some("true") {
        let populated = visual_fixture::populate(lobby);
        said.push(format!("\"ranked_lobby\":{populated}"));
    }
    if let Some(what) = field(body, "assistant") {
        let staged = crate::zone_assistant::fixture::stage(lobby, what);
        said.push(format!("\"assistant\":{staged}"));
    }
    if let Some(stage) = field(body, "card_fill")
        && crate::lobby::card_fill::fixture::Preview::set(commands, lobby, stage)
    {
        said.push(format!("\"card_fill\":{}", quoted(stage)));
    }
    if let Some(sample) = field(body, "deck_sample") {
        let shown = visual_fixture::deck_sample(lobby, sample);
        said.push(format!("\"deck_sample\":{shown}"));
    }
    if let Some(
        scene @ ("true" | "two" | "eight" | "eight_teams" | "swap" | "incoming" | "guest"
        | "deck_warnings" | "modes" | "filling"),
    ) = field(body, "hosted_room")
    {
        let hosted = visual_fixture::host_room(lobby, scene);
        said.push(format!("\"hosted_room\":{hosted}"));
    }
    // A waiting table of every type and with every mode, as the list marks
    // them.
    if field(body, "typed_tables") == Some("true") {
        let listed = visual_fixture::typed_tables(lobby);
        said.push(format!("\"typed_tables\":{listed}"));
    }
    // `table_modes` ("planechase,five_lands,same_deck") is what a gateway names in
    // `GET /info`; it opens every type this build hosts.
    if let Some(modes) = field(body, "table_modes") {
        use baylee_core::preset::{TableMode, TableModes};
        let mut named = TableModes::default();
        named.switch(TableMode::Planechase, modes.contains("planechase"));
        named.switch(TableMode::FiveLands, modes.contains("five_lands"));
        named.switch(TableMode::SameDeck, modes.contains("same_deck"));
        let hosts = baylee_client_core::lobby::gateway_info::Hosts::with_modes(named);
        lobby.say_it_hosts(&hosts);
        lobby.lobby.set_hosts(hosts);
        said.push(format!("\"table_modes\":{}", quoted(modes)));
    }
    // Every type's tile, those this gateway does not name too. No build a
    // player has knows this switch.
    if let Some(every) = field(body, "every_kind") {
        lobby.play.every_kind = every == "true";
        said.push(format!("\"every_kind\":{}", lobby.play.every_kind));
    }
    if field(body, "ban_lists") == Some("true") {
        let read = visual_fixture::ban_lists(lobby);
        said.push(format!("\"ban_lists\":{read}"));
    }
    said
}

/// `/window {"width":844,"height":390,"x":100,"y":100}`: sets the window's
/// logical size and, optionally, its physical screen position (`x`, `y`).
///
/// The shell is checked at seven sizes (the shell design, §2.7), and a
/// relaunch per size costs a sign-in each — which at a phone's height the
/// front door of today cannot even offer, its guest button being clipped.
/// The OS may refuse a size larger than the screen; the answer is the size
/// asked for, and `/health` is the one granted, a frame later.
fn resize(body: &str, win: &mut Window) -> String {
    let size = |key| {
        field(body, key)
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| (320.0..=7680.0).contains(v))
    };
    let coord = |key| {
        field(body, key)
            .and_then(|v| v.parse::<i32>().ok())
            .filter(|v| (-32768..=32767).contains(v))
    };
    match (size("width"), size("height")) {
        (Some(width), Some(height)) => {
            win.set_maximized(false);
            win.resolution.set(width, height);
            if let (Some(x), Some(y)) = (coord("x"), coord("y")) {
                win.position = bevy::window::WindowPosition::At(IVec2::new(x, y));
                format!("{{\"ok\":true,\"width\":{width},\"height\":{height},\"x\":{x},\"y\":{y}}}")
            } else {
                format!("{{\"ok\":true,\"width\":{width},\"height\":{height}}}")
            }
        }
        _ => "{\"error\":\"width and height, 320 to 7680\"}".to_string(),
    }
}

pub(crate) use crate::harness::passive;

/// How long a passive client waits for its next request before it closes
/// itself: `BAYLEE_DEV_IDLE_EXIT` in seconds, ten minutes when unset, never
/// for `0`. Agents are to close a client after each test (owner, 19.10.2026)
/// and left them open between iterations all the same (29.10.2026), so a
/// forgotten one now goes by itself. A client a person drives is not
/// passive and never closes itself.
fn idle_exit() -> Option<std::time::Duration> {
    if !passive() {
        return None;
    }
    let seconds = std::env::var("BAYLEE_DEV_IDLE_EXIT")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(600);
    (seconds > 0).then(|| std::time::Duration::from_secs(seconds))
}

/// Whether the client has been idle past `limit`, and the request count and
/// moment the idle time is counted from.
fn idle_over(
    served: u64,
    seen: (u64, std::time::Duration),
    now: std::time::Duration,
    limit: std::time::Duration,
) -> (bool, (u64, std::time::Duration)) {
    if served != seen.0 {
        return (false, (served, now));
    }
    (now.saturating_sub(seen.1) >= limit, seen)
}

/// Closes a passive client nobody has asked anything of for `idle_exit()`.
fn exit_when_idle(
    control: Res<DevControl>,
    time: Res<Time<Real>>,
    mut seen: Local<(u64, std::time::Duration)>,
    mut exits: MessageWriter<AppExit>,
) {
    let Some(limit) = control.idle_exit else {
        return;
    };
    let (over, counted) = idle_over(control.served, *seen, time.elapsed(), limit);
    *seen = counted;
    if over {
        info!(
            "dev-control: no request for {} s, closing (BAYLEE_DEV_IDLE_EXIT)",
            limit.as_secs()
        );
        exits.write(AppExit::Success);
    }
}

/// Keeps a passive window's process out of macOS App Nap.
///
/// Since bevy 0.20 an app whose windows all open unfocused is not activated
/// at startup (`bevy_winit` asks for activation only when one is focused).
/// A passive client is therefore never the active app, and behind other
/// windows macOS naps it: measured on the M1 Max, scheduling priority 4
/// against 47 for a 0.19 client started the same way, under a frame a
/// second, and once a hang of minutes with the dev-control socket timing
/// out, after "Play the house". A process activity for the run takes it out
/// of App Nap without activating anything: no focus is taken and no window
/// comes forward, which is what passive promises. The system may still
/// sleep (`…AllowingIdleSystemSleep`).
#[cfg(target_os = "macos")]
pub(crate) fn keep_a_passive_window_awake() {
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, ns_string};
    if !passive() {
        return;
    }
    let activity = NSProcessInfo::processInfo().beginActivityWithOptions_reason(
        NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
        ns_string!("a dev-control client watched from behind (BAYLEE_DEV_PASSIVE)"),
    );
    // The activity lasts as long as its token; this one lasts the process.
    std::mem::forget(activity);
}

/// Whether a driven run stays silent: with `BAYLEE_DEV_CONTROL` set, the
/// client installs no audio output unless `BAYLEE_DEV_SOUND=1` asks for it
/// (owner, 13.10.2026: agents test the client without a sound). The score
/// and the cues already run without an `AudioPlugin` (`music::install`,
/// `sound::voice_the_cues`), so nothing else changes.
pub(crate) fn silent() -> bool {
    std::env::var_os("BAYLEE_DEV_CONTROL").is_some()
        && !std::env::var("BAYLEE_DEV_SOUND").is_ok_and(|v| v == "1")
}

/// Optional scale-factor override (`BAYLEE_DEV_SCALE=1`) for captures at a
/// logical size the display could not otherwise hold: a 2560 × 1440 window
/// at the Retina factor 2 is wider than the screen and the OS shrinks it,
/// so the layout under test was never the one asked for. At 1 a logical
/// pixel is a physical one and every listed size fits. Layout reads logical
/// pixels only, so nothing under test changes but the sharpness.
pub(crate) fn window_scale() -> Option<f32> {
    let scale: f32 = std::env::var("BAYLEE_DEV_SCALE").ok()?.parse().ok()?;
    (0.5..=4.0).contains(&scale).then_some(scale)
}

/// One request from the socket thread, with the channel its answer goes back
/// on. Answering can outlive the frame that received it (a screenshot is not
/// ready until the render world has read the surface), which is why the
/// sender travels with the job instead of being a return value.
struct Job {
    path: String,
    body: String,
    reply: Sender<String>,
}

/// The plugin. Add it after [`crate::DuelPlugin`].
pub struct DevControlPlugin {
    /// TCP port on `127.0.0.1`.
    pub port: u16,
}

impl DevControlPlugin {
    /// The port from `BAYLEE_DEV_CONTROL`, or `None` when it is unset.
    ///
    /// Unset means "not today": the harness is compiled in but silent, so a
    /// dev build behaves exactly like a normal one until asked.
    ///
    /// On a phone there is no environment to be unset *in* — see
    /// [`baked_port`].
    #[must_use]
    pub fn from_env() -> Option<Self> {
        let raw = std::env::var("BAYLEE_DEV_CONTROL")
            .ok()
            .or_else(|| baked_port().map(str::to_string))?;
        match raw.parse::<u16>() {
            Ok(port) if port > 0 => Some(Self { port }),
            _ => {
                baylee_client_core::say_err!(
                    "BAYLEE_DEV_CONTROL={raw} is not a port; dev control is off"
                );
                None
            }
        }
    }
}

/// The port compiled into a phone build, if one was.
///
/// Android starts an app with an empty environment, so `BAYLEE_DEV_CONTROL`
/// has nowhere to be read from there and the harness would be compiled in and
/// permanently silent — which is exactly the build a phone needs it in. The
/// value is taken at compile time instead (`BAYLEE_DEV_CONTROL=28770 cargo
/// apk build`), and `build.rs` asks cargo to rebuild when it changes.
///
/// Deliberately **only** on the two phone targets. A desktop binary that
/// opened a control socket because a variable happened to be exported while
/// it was built is precisely the surprise a harness like this must never
/// spring; there, an unset variable still means "not today". The socket is
/// still bound on loopback, which is what makes `adb forward` the only way in
/// from another machine.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn baked_port() -> Option<&'static str> {
    option_env!("BAYLEE_DEV_CONTROL")
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn baked_port() -> Option<&'static str> {
    None
}

impl Plugin for DevControlPlugin {
    fn build(&self, app: &mut App) {
        let Some(jobs) = serve(self.port) else {
            return;
        };
        // PLATFORM(mobile): the Adventure's input; only a desktop has the Adventure.
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if passive() {
            app.insert_resource(baylee_client_world::PassiveInput);
        }
        app.insert_resource(DevControl {
            jobs: Mutex::new(jobs),
            held: Vec::new(),
            clicking: Vec::new(),
            stepping: None,
            shell_jobs: Vec::new(),
            reveal_jobs: Vec::new(),
            seed_jobs: Vec::new(),
            advent_jobs: Vec::new(),
            held_shots: Vec::new(),
            frame: 0,
            virtual_cursor: None,
            served: 0,
            idle_exit: idle_exit(),
        })
        // After `InputSystem`: bevy has already cleared last frame's
        // `just_pressed` by then, so a key pressed here is `just_pressed`
        // for exactly the frame that follows, the way a real one is.
        .add_systems(
            PreUpdate,
            (
                pump,
                shell_knobs,
                stage_reveals,
                seed_the_scenario,
                stage_advent,
            )
                .chain()
                .before(crate::lobby::scenery::SceneryInput)
                .after(bevy::input::InputSystems),
        );
        app.add_systems(Update, exit_when_idle);
        window::install(app);
        pad::install(app);
        touch::install(app);
        perf::install(app);
        recording::install(app);
        filming::install(app);
        app.init_resource::<chat_film::Film>()
            .add_systems(Last, (chat_film::record, chat_film::sample).chain());
        hand::install(app);
        app.init_resource::<changed::Tally>()
            .add_systems(Last, changed::watch);
        contacts::install(app);
    }
}

/// The receiving half of the socket thread, plus what has to be undone next
/// frame.
#[derive(Resource)]
struct DevControl {
    /// A `Receiver` is `Send` but not `Sync`, and a bevy resource has to be
    /// both. The lock is never contended (one system drains it), so it costs
    /// nothing beyond saying so to the type system.
    jobs: Mutex<Receiver<Job>>,
    /// Keys pressed last frame, released at the start of this one.
    held: Vec<KeyCode>,
    /// Clicks in flight, one stage per frame.
    clicking: Vec<Click>,
    /// A `/step` running: the clock has been let go until it counts out.
    stepping: Option<Stepping>,
    /// `/shell` requests, answered by `shell_knobs` after `pump` (they write
    /// the settings `pump` only reads).
    shell_jobs: Vec<Job>,
    /// `/reveal` requests, answered by `stage_reveals` (they write the duel).
    reveal_jobs: Vec<Job>,
    /// `/seed` requests, answered by `seed_the_scenario` (they write the social
    /// machine and the duel).
    seed_jobs: Vec<Job>,
    /// `/advent` requests, answered by `stage_advent` (drives local Advent table tests).
    advent_jobs: Vec<Job>,
    /// `/screenshot` requests of a passive window standing at the normal
    /// level, answered by `window::release_held_shots` once it has stood
    /// above the others long enough to be drawn: covered, the first frame
    /// after the lift came back black.
    held_shots: Vec<Job>,
    frame: u64,
    /// Client-only pointer, hidden from winit before its window synchronisation.
    virtual_cursor: Option<Vec2>,
    /// Requests received so far; `exit_when_idle` watches it move.
    served: u64,
    /// How long a passive client waits for a request before it closes.
    idle_exit: Option<std::time::Duration>,
}

impl DevControl {
    /// Queues a request whose answer writes what `pump` only reads, for the
    /// system after it that owns that: `/shell` for `shell_knobs`,
    /// `/reveal` for `stage_reveals`.
    fn answer_later(&mut self, job: Job) {
        if job.path == "/reveal" {
            self.reveal_jobs.push(job);
        } else if job.path == "/seed" || job.path == "/images" {
            self.seed_jobs.push(job);
        } else if job.path == "/advent" {
            self.advent_jobs.push(job);
        } else {
            self.shell_jobs.push(job);
        }
    }
}

/// A run of frames the clock was let go for.
///
/// Counted in frames rather than in seconds, because the request after a step
/// is always a screenshot and a screenshot is a frame. Asking for a tenth of
/// a second would leave the caller to work out how many frames that was, and
/// get a different answer on a different machine.
struct Stepping {
    /// What was asked for, kept so the answer can say it back.
    frames: u32,
    /// How many are left.
    left: u32,
    /// Held until the last of them has run, so a caller that got its answer
    /// knows the frames have happened rather than merely been scheduled.
    reply: Sender<String>,
}

/// A pointer deed being played out one stage per frame.
///
/// It cannot be done in one. Bevy's picking backend does not read
/// [`ButtonInput`] at all — it reads [`WindowEvent`] messages, keeps the last
/// cursor location in a `Local`, and only turns a press into a `PointerClick`
/// once a press and a release have landed on the same hovered entity. So the
/// move has to be seen, hovered against the UI tree, and only then pressed,
/// in that order, exactly as a real mouse produces them. Doing it in one
/// frame is what made an earlier version answer `{"ok":true}` while nothing
/// whatsoever was clicked.
///
/// Two stages were added to the three once the remaining trouble was taken
/// apart with a click helper, and each answers one half of it.
///
/// [`ClickStage::Aim`] writes the cursor move a **second** time, a whole
/// frame after the request wrote it. A move is sometimes simply lost: the
/// pointer was put on a card and `hovered` read fifteen times running as
/// `None`, and sending the *same* move again named the object on the first
/// read. Repeated reading never repaired it and repeated sending always did,
/// which is the shape of an event that did not arrive rather than a state
/// that had not settled — so the harness sends it twice and stops guessing.
///
/// [`ClickStage::Settle`] writes nothing at all and exists to hold the
/// answer back one more frame. The reply used to go out on the frame the
/// release was *written*, which is the frame before anything reads it: a
/// caller that clicked and then asked for `/state` saw the board from before
/// its own click (`armed: None`, and armed a moment later without a second
/// click). A harness that answers before the deed has been read is a harness
/// whose every measurement is off by one.
struct Click {
    at: Vec2,
    /// `None` for a bare move, which now rides the same machine so that it
    /// is sent twice and answered late like everything else here.
    button: Option<MouseButton>,
    stage: ClickStage,
    /// The stage [`ClickStage::Aim`] hands over to — a press for a click or
    /// a hold, the release for a call that only lets go.
    then: ClickStage,
    /// Whether the button stays down once it has been pressed.
    ///
    /// A press and its release are one call by default, which is right for a
    /// tap and no use at all for the things that exist only *while* the
    /// button is down: a drag, and a card giving way under the finger. Both
    /// are drawn by code of the kind that has shipped unwired here before,
    /// and neither could be photographed. Named after [`press_key`]'s pair,
    /// because it is the same pair.
    hold: bool,
    /// What goes back to the caller once the last stage has been read.
    answer: String,
    /// Held until then, so a caller that got its answer knows the deed is
    /// finished rather than merely begun.
    reply: Sender<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClickStage {
    Aim,
    Press,
    Release,
    Settle,
}

/// Starts the listener thread, or returns `None` if the port is taken.
///
/// A bind failure is a warning rather than a panic: the client is still a
/// perfectly good client without a harness attached to it.
fn serve(port: u16) -> Option<Receiver<Job>> {
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(listener) => listener,
        Err(err) => {
            baylee_client_core::say_err!("dev control: cannot listen on 127.0.0.1:{port}: {err}");
            return None;
        }
    };
    baylee_client_core::say_err!("dev control: listening on http://127.0.0.1:{port}");
    answer_on(listener)
}

/// Answers every connection to `listener` on a thread of its own, one at a
/// time, and hands each request to the app.
///
/// Every connection is ended for whoever else holds its socket. A process
/// the client starts may inherit the socket of a request still waiting for
/// its answer: Windows makes an accepted socket inheritable, and the house
/// game's engine, started while a test waited on `/state`, kept that
/// connection open for as long as the game ran, so the reply arrived whole
/// and its caller waited for the close until it gave up (03.12.2026).
fn answer_on(listener: TcpListener) -> Option<Receiver<Job>> {
    let (tx, rx) = channel();
    std::thread::Builder::new()
        .name("baylee-dev-control".to_string())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Err(err) = keep_from_children(&stream) {
                    baylee_client_core::say_err!("dev control: {err}");
                }
                if let Err(err) = handle(&stream, &tx) {
                    baylee_client_core::say_err!("dev control: {err}");
                }
                // Closing only drops this process's handle; a child that
                // inherited one more would hold the connection open.
                let _ = stream.shutdown(std::net::Shutdown::Write);
            }
        })
        .ok()?;
    Some(rx)
}

/// Keeps an accepted connection out of every process the client starts from
/// now on (std creates its own sockets so, but not the ones `accept` makes).
#[cfg(windows)]
fn keep_from_children(stream: &TcpStream) -> Result<(), String> {
    use std::os::windows::io::AsRawSocket;
    use windows_sys::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation};
    // SAFETY: the socket is open and owned by `stream`, which outlives the
    // call; a SOCKET is a kernel handle, as std's own `set_no_inherit` reads
    // it. The call changes only its inherit flag.
    let done =
        unsafe { SetHandleInformation(stream.as_raw_socket() as HANDLE, HANDLE_FLAG_INHERIT, 0) };
    if done == 0 {
        return Err(format!(
            "a connection stays inheritable: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

/// Sockets are close-on-exec here already.
#[cfg(not(windows))]
#[allow(clippy::unnecessary_wraps)]
fn keep_from_children(_: &TcpStream) -> Result<(), String> {
    Ok(())
}

/// Reads one request, hands it to the app, writes the answer back.
fn handle(stream: &TcpStream, tx: &Sender<Job>) -> Result<(), String> {
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(REPLY_TIMEOUT))
        .map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut head_remaining = 8192;
    let request_line = recording::header_line(&mut reader, &mut head_remaining)?;
    let mut words = request_line.split_whitespace();
    let method = words.next().unwrap_or("");
    let path = words.next().unwrap_or("/").to_string();
    let mut headers = Vec::new();
    let mut length = None;
    loop {
        let line = recording::header_line(&mut reader, &mut head_remaining)?;
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        let Some((key, value)) = line.split_once(':') else {
            return respond(stream, r#"{"error":"malformed HTTP header"}"#);
        };
        let key = key.to_ascii_lowercase();
        let value = value.trim().to_string();
        if key == "transfer-encoding" {
            return respond(stream, r#"{"error":"chunked bodies are unsupported"}"#);
        }
        if key == "content-length" {
            let Ok(size) = value.parse::<usize>() else {
                return respond(stream, r#"{"error":"invalid Content-Length"}"#);
            };
            if length.is_some() || size > 16_384 {
                return respond(
                    stream,
                    r#"{"error":"duplicate length or body exceeds 16 KiB"}"#,
                );
            }
            length = Some(size);
        }
        headers.push((key, value));
    }
    if let Err(error) = recording::validate_http(method, &path, &headers) {
        return respond(stream, &serde_json::json!({"error": error}).to_string());
    }
    let length = length.unwrap_or(0);
    if path.starts_with("/recording/") && length > 1024 {
        return respond(stream, r#"{"error":"recording body exceeds 1 KiB"}"#);
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    let (reply_tx, reply_rx) = channel();
    tx.send(Job {
        path: path.clone(),
        body: String::from_utf8_lossy(&body).into_owned(),
        reply: reply_tx,
    })
    .map_err(|_| "the app is gone".to_string())?;
    // A request that never comes back is worse than one that fails: the
    // caller would hang for as long as the client runs.
    let answer = reply_rx.recv_timeout(REPLY_TIMEOUT).unwrap_or_else(|_| {
        format!(
            "{{\"error\":\"no answer within {}s\"}}",
            REPLY_TIMEOUT.as_secs()
        )
    });
    respond(stream, &answer)
}

/// Writes a JSON body as a minimal HTTP/1.1 response.
fn respond(mut stream: &TcpStream, body: &str) -> Result<(), String> {
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(response.as_bytes())
        .map_err(|e| e.to_string())
}

/// A minimal `"key": value` reader over the request body.
///
/// A whole serde derive per endpoint would be four structs to keep in step
/// with four one-line request shapes; these bodies are written by hand at a
/// terminal, so the parser only has to be honest about what it did not find.
fn field<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    let at = body.find(&format!("\"{key}\""))? + key.len() + 2;
    let rest = body[at..].trim_start().strip_prefix(':')?.trim_start();
    if let Some(quoted) = rest.strip_prefix('"') {
        Some(&quoted[..quoted.find('"')?])
    } else {
        let end = rest.find([',', '}']).unwrap_or(rest.len());
        Some(rest[..end].trim())
    }
}

/// `POST /replay {"command":"seek","step":42}`: what a replay is asked,
/// as the bar and the keys ask it. `command` is one of `toggle`, `play`,
/// `pause`, `step` (`by`), `turn` (`by`), `next_phase`, `prev_phase`,
/// `seek` (`step`), `start`, `end`, `faster`, `slower`, `perspective`
/// (`to`: `seat`, `public`, `all_hands`; none: the next), `play_on`,
/// `cancel`; and the bar's own `hand` (fold or unfold) and `picker`.
fn replay_ask(body: &str) -> Result<crate::hud::replay_bar::BarAsk, String> {
    use crate::hud::replay_bar::BarAsk;
    use crate::replay::ReplayAsk;
    use baylee_client_core::replay::{Command, Perspective};
    // Read as JSON, not by the hand scanner: `"seat"` is both a key and a
    // value here (`{"to":"seat","seat":1}`).
    let parsed: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    let number = |key: &str| parsed.get(key).and_then(serde_json::Value::as_i64);
    let by = || number("by").map_or(1, |n| n.clamp(-100, 100) as i8);
    let command = field(body, "command").ok_or("no command")?;
    let ask = match command {
        "hand" => return Ok(BarAsk::ToggleHand),
        "picker" => return Ok(BarAsk::TogglePicker),
        "toggle" => ReplayAsk::Transport(Command::Toggle),
        "play" => ReplayAsk::Transport(Command::Play),
        "pause" => ReplayAsk::Transport(Command::Pause),
        "step" => ReplayAsk::Transport(Command::Step(by())),
        "turn" => ReplayAsk::Transport(Command::Turn(by())),
        "next_phase" => ReplayAsk::Transport(Command::NextPhase),
        "prev_phase" => ReplayAsk::Transport(Command::PrevPhase),
        "seek" => ReplayAsk::Transport(Command::Seek(
            number("step").ok_or("seek needs a step")?.max(0) as usize,
        )),
        "start" => ReplayAsk::Transport(Command::Start),
        "end" => ReplayAsk::Transport(Command::End),
        "faster" => ReplayAsk::Transport(Command::Faster),
        "slower" => ReplayAsk::Transport(Command::Slower),
        "perspective" => {
            let seat = baylee_core::ids::PlayerId::new(number("seat").map_or(0, |n| n as u8));
            match parsed.get("to").and_then(serde_json::Value::as_str) {
                Some("seat") => ReplayAsk::Perspective(Perspective::Seat(seat)),
                Some("public") => ReplayAsk::Perspective(Perspective::Public),
                Some("all_hands") => ReplayAsk::Perspective(Perspective::AllHands(seat)),
                _ => ReplayAsk::NextPerspective,
            }
        }
        "play_on" => ReplayAsk::PlayOn,
        "cancel" => ReplayAsk::Cancel,
        other => return Err(format!("no replay command {other}")),
    };
    Ok(BarAsk::Host(ask))
}

/// Whether a boolean field is present and true.
fn flag(body: &str, key: &str) -> bool {
    field(body, key) == Some("true")
}

/// Everything the socket thread has queued since the last frame.
///
/// Collected rather than iterated in place: the loop that answers these needs
/// the resource back for `/step`, and a poisoned lock is an empty frame
/// rather than a panic — a harness that took the client down when its own
/// mutex went wrong would be the worst possible failure mode for a debugging
/// tool.
fn waiting(control: &mut DevControl) -> Vec<Job> {
    control
        .jobs
        .get_mut()
        .map_or_default(|rx| rx.try_iter().collect())
}

/// What `/health` says, given the frame count, the window's `(width, height,
/// scale)` and the clock.
///
/// The window's size comes with it because `/pointer` speaks logical pixels
/// while a screenshot is physical: without the scale factor a caller has to
/// guess the ratio between the two, and on a Retina display the guess is
/// wrong by a factor of two. The clock is there for the same kind of reason —
/// a harness that had slowed or stopped the picture and then reconnected
/// would otherwise have no way to ask what it had left running.
///
/// The adapter comes with it for a harness whose limits depend on the
/// renderer (`cargo tools pgo`'s scenes on a software rasteriser): its name,
/// backend and device type, `null` before the renderer exists.
fn health(
    frame: u64,
    window: Option<&Window>,
    clock: &Time<Virtual>,
    adapter: Option<&bevy::render::renderer::RenderAdapterInfo>,
) -> String {
    let (w, h, scale) = window.map_or((0.0, 0.0, 0.0), |window| {
        (
            window.width(),
            window.height(),
            window.resolution.scale_factor(),
        )
    });
    // Whether the window stands above the others now: a passive one only
    // while it captures (`window::lift_while_capturing`).
    let on_top =
        window.is_some_and(|window| window.window_level == bevy::window::WindowLevel::AlwaysOnTop);
    let position = match window.map(|w| w.position) {
        Some(bevy::window::WindowPosition::At(at)) => format!("[{},{}]", at.x, at.y),
        _ => "null".to_owned(),
    };
    let adapter = adapter.map_or(serde_json::Value::Null, |info| {
        serde_json::json!({
            "name": info.name,
            "backend": format!("{:?}", info.backend),
            "device_type": format!("{:?}", info.device_type),
            "software": crate::gpu::is_software(info.device_type),
        })
    });
    format!(
        "{{\"ok\":true,\"frame\":{frame},\"width\":{w},\"height\":{h},\"scale\":{scale},\"position\":{position},\
         \"speed\":{},\"paused\":{},\"on_top\":{on_top},\"adapter\":{adapter}}}",
        clock.relative_speed(),
        clock.is_paused(),
    )
}

/// Lets the clock go for `frames` frames, and takes the caller's reply
/// channel with it.
///
/// It answers rather than returning an answer, for the reason `/screenshot`
/// does the same: the reply belongs after the frames have run, and a
/// function that returned a string here would have said they had.
fn start_step(
    body: &str,
    control: &mut DevControl,
    clock: &mut Time<Virtual>,
    reply: Sender<String>,
) {
    let frames = field(body, "frames")
        .and_then(|f| f.parse::<u32>().ok())
        .unwrap_or(1);
    if frames == 0 {
        let _ = reply.send("{\"error\":\"a step of no frames is not a step\"}".to_string());
        return;
    }
    if control.stepping.is_some() {
        let _ = reply.send("{\"error\":\"a step is already running\"}".to_string());
        return;
    }
    clock.unpause();
    control.stepping = Some(Stepping {
        frames,
        left: frames,
        reply,
    });
}

/// Counts a running `/step` down by a frame and stops the clock at the end
/// of it.
///
/// The countdown runs at the top of `PreUpdate`, before the jobs are drained,
/// so the frame that started the step is the first of the frames it asked
/// for and `frames: 1` advances the picture exactly once.
fn catch_the_clock(control: &mut DevControl, clock: &mut Time<Virtual>) {
    let counted_out = control.stepping.as_mut().is_some_and(|step| {
        step.left = step.left.saturating_sub(1);
        step.left == 0
    });
    if !counted_out {
        return;
    }
    clock.pause();
    if let Some(step) = control.stepping.take() {
        let _ = step
            .reply
            .send(format!("{{\"ok\":true,\"frames\":{}}}", step.frames));
    }
}

/// The two clock routes that answer at once, and the reason all three exist:
/// almost everything this client does that is worth photographing is over
/// before a screenshot can be asked for. A card's exit lives 0.55 s, a sheen
/// sweep less, and a `/screenshot` round trip is a frame plus a file write —
/// so the harness could prove an animation had *finished* and never that it
/// had happened.
///
/// `Time<Virtual>` is the right lever because everything the table draws with
/// reads through it: `table::glide`, `table::retire`, the sheen clock and
/// every shader's `globals.time` all take `Res<Time>`, which bevy sets from
/// the virtual clock each frame. A tenth speed therefore slows the whole
/// picture together and keeps it consistent, where a per-system knob would
/// have pulled the parts of one movement apart.
fn set_clock(path: &str, body: &str, clock: &mut Time<Virtual>) -> String {
    if path == "/pause" {
        if field(body, "paused").is_some_and(|v| v == "false" || v == "0") {
            clock.unpause();
        } else {
            clock.pause();
        }
        return clock_answer(clock);
    }
    match field(body, "speed").and_then(|s| s.parse::<f32>().ok()) {
        Some(speed) if speed > 0.0 && speed.is_finite() => {
            clock.set_relative_speed(speed);
            clock_answer(clock)
        }
        // Zero is refused rather than taken as a pause: they are different
        // states, and a caller who could stop the clock two ways would have
        // to remember which one to undo.
        _ => "{\"error\":\"speed must be a finite number above zero\"}".to_string(),
    }
}

/// The clock as the harness reports it, which is two numbers because either
/// one alone is a lie: a speed of 0.1 on a paused clock is still stopped, and
/// a running clock says nothing about how fast.
fn clock_answer(clock: &Time<Virtual>) -> String {
    format!(
        "{{\"ok\":true,\"speed\":{},\"paused\":{}}}",
        clock.relative_speed(),
        clock.is_paused()
    )
}

/// What `/perf`, `/hide` and `/msaa` read and switch (`perf`), and the
/// adapter `/health` names.
#[derive(bevy::ecs::system::SystemParam)]
struct Measured<'w, 's> {
    adapter: Option<Res<'w, bevy::render::renderer::RenderAdapterInfo>>,
    probe: ResMut<'w, perf::Probe>,
    changed: ResMut<'w, changed::Tally>,
    hidden: ResMut<'w, perf::Hidden>,
    entities: &'w bevy::ecs::entity::Entities,
    cameras:
        Query<'w, 's, (Entity, &'static mut bevy::render::view::Msaa, Has<Camera3d>), With<Camera>>,
    commands: Commands<'w, 's>,
    gpu: Option<Res<'w, bevy::diagnostic::DiagnosticsStore>>,
    schedules: ResMut<'w, Schedules>,
    scene: Option<ResMut<'w, baylee_client_table::scenepass::ScenePass>>,
    layers: layers::Layers<'w, 's>,
}

/// `/perf`, `/hide`, `/msaa` and `/executor` (`perf`), and the answer to a
/// path that is none of the routes.
fn measure(path: &str, body: &str, measured: &mut Measured) -> String {
    match path {
        "/perf" => perf::answer(
            &mut measured.probe,
            measured.entities,
            measured.gpu.as_deref(),
            flag(body, "reset"),
        ),
        "/hide" => match field(body, "what") {
            Some(what) => perf::set_hidden(
                &mut measured.hidden,
                what,
                field(body, "hidden") != Some("false"),
            ),
            None => r#"{"error":"no what"}"#.to_string(),
        },
        "/executor" if flag(body, "render") => {
            let single = flag(body, "single");
            measured
                .commands
                .insert_resource(perf::RenderExecutor(single));
            format!("{{\"ok\":true,\"single\":{single},\"render\":true}}")
        }
        "/executor" => perf::set_executor(&mut measured.schedules, flag(body, "single")),
        "/changed" => changed::answer(
            &mut measured.changed,
            field(body, "frames").and_then(|n| n.parse().ok()),
        ),
        "/allocs" if body.contains("live") => {
            if let Some(bytes) = field(body, "from").and_then(|n| n.parse().ok()) {
                heap::from(bytes);
            }
            heap::answer()
        }
        "/allocs" => perf::allocs(field(body, "every").and_then(|n| n.parse().ok())),
        "/msaa" => perf::set_msaa(
            &mut measured.commands,
            &mut measured.cameras,
            field(body, "samples")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            field(body, "fxaa").and_then(|on| on.parse().ok()),
        ),
        "/scene" => perf::set_scene(
            measured.scene.as_deref_mut(),
            field(body, "own").map(|own| own.parse().ok()),
            field(body, "scale").and_then(|s| s.parse().ok()),
        ),
        other => format!("{{\"error\":\"no such endpoint: {other}\"}}"),
    }
}

/// `/sky`: the hour the table's sky stands at, for a picture of an evening
/// nobody has to wait for. It moves the ambient hour alone: a sky the player
/// pinned and a game's own day and night keep their say over it.
fn pin_the_hour(body: &str, commands: &mut Commands) -> String {
    let hour = field(body, "hour").and_then(|h| h.parse::<f32>().ok());
    let pinned = crate::sky::PinnedHour {
        hour: hour.filter(|h| h.is_finite()),
        ease: flag(body, "ease"),
        pace: field(body, "pace")
            .and_then(|p| p.parse::<f32>().ok())
            .filter(|p| p.is_finite())
            .unwrap_or(0.0),
    };
    let said = pinned
        .hour
        .map_or_else(|| "null".to_string(), |h| format!("{h}"));
    commands.insert_resource(pinned);
    format!("{{\"ok\":true,\"hour\":{said}}}")
}

/// `/replay`: reads the ask and queues it for the replay bar, which reads
/// [`crate::hud::replay_bar::ReplayAsks`] in its own system.
fn queue_replay_ask(body: &str, commands: &mut Commands) -> String {
    match replay_ask(body) {
        Ok(ask) => {
            commands.queue(move |world: &mut World| {
                if let Some(mut asks) =
                    world.get_resource_mut::<crate::hud::replay_bar::ReplayAsks>()
                {
                    asks.0.push(ask);
                }
            });
            "{\"ok\":true}".to_string()
        }
        Err(err) => format!("{{\"error\":\"{err}\"}}"),
    }
}

/// Drains the request queue once per frame and answers it.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one arm per route
fn pump(
    mut commands: Commands,
    mut control: ResMut<DevControl>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    mut clicks: MessageWriter<MouseButtonInput>,
    mut window_events: MessageWriter<WindowEvent>,
    mut moves: MessageWriter<CursorMoved>,
    mut typing: MessageWriter<KeyboardInput>,
    mut wheels: MessageWriter<bevy::input::mouse::MouseWheel>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    believed: Believed,
    mut clock: ResMut<Time<Virtual>>,
    mut measured: Measured,
    monitors: Option<Res<bevy::winit::WinitMonitors>>,
    mut chatter: Option<ResMut<crate::chatter::Debounce>>,
) {
    control.frame += 1;
    catch_the_clock(&mut control, &mut clock);
    // Undo last frame's injection first: a key held forever would look like a
    // stuck keyboard, and every consumer reads `just_pressed`.
    for key in control.held.drain(..) {
        keys.release(key);
    }
    let window = windows.single_mut().ok().map(|(entity, _)| entity);
    if let Ok((entity, mut win)) = windows.single_mut() {
        trust_harness_presses(&control, chatter.as_deref_mut());
        advance_clicks(
            &mut control,
            entity,
            &mut win,
            &mut buttons,
            &mut clicks,
            &mut moves,
            &mut window_events,
        );
    }

    for job in waiting(&mut control) {
        control.served += 1;
        let answer = match job.path.as_str() {
            "/monitors" => window::monitors_json(monitors.as_deref()),
            "/pointer/native" => window::native_pointer(&mut control, &buttons, &mut windows),
            "/health" => health(
                control.frame,
                windows.single().ok().map(|(_, w)| w),
                &clock,
                measured.adapter.as_deref(),
            ),
            "/music" => music::preview(&job.body, &mut commands),
            "/season" => crate::lobby::season::dev::set(&job.body, &mut commands),
            "/sky" => pin_the_hour(&job.body, &mut commands),
            "/state" => {
                let size = windows
                    .single()
                    .map_or(Vec2::ZERO, |(_, w)| Vec2::new(w.width(), w.height()));
                state_dump(&believed, size)
            }
            "/key" => match press_chord(&job.body, &mut keys, &mut typing, window) {
                Ok(down) => {
                    control.held.extend_from_slice(&down);
                    format!("{{\"ok\":true,\"pressed\":{}}}", down.len())
                }
                Err(err) => format!("{{\"error\":\"{err}\"}}"),
            },
            "/text" => match window {
                Some(entity) => {
                    let typed = type_text(&job.body, entity, &mut typing);
                    format!("{{\"ok\":true,\"typed\":{typed}}}")
                }
                None => "{\"error\":\"no primary window\"}".to_string(),
            },
            "/pointer" => {
                let size = windows
                    .single()
                    .map_or(Vec2::ZERO, |(_, w)| Vec2::new(w.width(), w.height()));
                let card = field(&job.body, "object").map(|object| {
                    let object = object.parse().map_err(|_| "object is not a number")?;
                    state::card_point(&believed, size, object)
                });
                match card.transpose().map_err(str::to_owned).and_then(|card| {
                    move_pointer(
                        &job.body,
                        card,
                        &mut windows,
                        &mut moves,
                        &mut window_events,
                    )
                }) {
                    Err(err) => format!("{{\"error\":\"{err}\"}}"),
                    // Both shapes go on the queue, and a bare move with them:
                    // it is the move that goes missing, so the aim-again
                    // frame is worth exactly as much to a call that only
                    // aims. The answer is owed after the last stage in
                    // either case, not now.
                    Ok((at, deed)) => {
                        control.virtual_cursor = Some(at);
                        let answer = match &deed {
                            Some(deed) => format!(
                                "{{\"ok\":true,\"{}\":true,\"x\":{},\"y\":{}}}",
                                deed.word, at.x, at.y
                            ),
                            None => "{\"ok\":true,\"clicked\":false}".to_string(),
                        };
                        control.clicking.push(Click {
                            at,
                            button: deed.as_ref().map(|d| d.button),
                            stage: ClickStage::Aim,
                            then: deed.as_ref().map_or(ClickStage::Settle, |d| d.stage),
                            hold: deed.as_ref().is_some_and(|d| d.hold),
                            answer,
                            reply: job.reply,
                        });
                        continue;
                    }
                }
            }
            "/pointer/glide" | "/pointer/draw" => {
                hand::enqueue(&mut commands, job);
                continue;
            }
            "/archetypes" => {
                archetypes::enqueue(&mut commands, job);
                continue;
            }
            "/pad" => {
                pad::enqueue(&mut commands, job);
                continue;
            }
            "/touch" => {
                touch::enqueue(&mut commands, job);
                continue;
            }
            "/scroll" => match window {
                Some(entity) => turn_the_wheel(&job.body, entity, &mut wheels, &mut window_events),
                None => "{\"error\":\"no primary window\"}".to_string(),
            },
            "/drop" => drop_a_file(&job.body, window, &mut commands),
            "/recording/start" | "/recording/status" | "/recording/stop" => {
                recording::enqueue(&mut commands, job);
                continue;
            }
            "/screenshot" => {
                if windows
                    .single()
                    .is_ok_and(|(_, window)| window::lift_first(window))
                {
                    control.held_shots.push(job);
                } else {
                    queue_screenshot(&mut commands, job);
                }
                continue;
            }
            "/timescale" | "/pause" => set_clock(&job.path, &job.body, &mut clock),
            "/replay" => queue_replay_ask(&job.body, &mut commands),
            "/shell" | "/reveal" | "/seed" | "/images" | "/advent" => {
                control.answer_later(job);
                continue;
            }
            "/window" => match windows.single_mut() {
                Ok((_, mut win)) => resize(&job.body, &mut win),
                Err(_) => "{\"error\":\"no primary window\"}".to_string(),
            },
            "/step" => {
                start_step(&job.body, &mut control, &mut clock, job.reply);
                continue;
            }
            "/layers" => {
                let at = |key| field(&job.body, key).and_then(|n| n.parse().ok());
                match windows.single() {
                    Ok((_, window)) => layers::answer(&measured.layers, window, at("x"), at("y")),
                    Err(_) => r#"{"error":"no window"}"#.to_string(),
                }
            }
            other => measure(other, &job.body, &mut measured),
        };
        let _ = job.reply.send(answer);
    }
}

/// Spins the wheel where the pointer is.
///
/// Anything below the fold is otherwise unreachable: a control the harness
/// cannot scroll to is a control it cannot press. The wheel lands wherever the
/// pointer was last put, which is how a real one picks the list it scrolls.
///
/// It is written twice for the same reason a click is: the picking backend
/// reads [`WindowEvent`], and it is picking that turns a wheel into the
/// `PointerScroll` a list listens for, while the plain message is what
/// everything else reads.
fn turn_the_wheel(
    body: &str,
    window: Entity,
    wheels: &mut MessageWriter<bevy::input::mouse::MouseWheel>,
    window_events: &mut MessageWriter<WindowEvent>,
) -> String {
    // Sideways too, which is what scrolls a battlefield row under a card
    // without scrolling the card's preview (#298). Without `x` the wheel is
    // the plain one it always was, three lines down.
    let across: Option<f32> = field(body, "x").and_then(|v| v.parse().ok());
    let lines: f32 = field(body, "y")
        .and_then(|v| v.parse().ok())
        .unwrap_or(if across.is_some() { 0.0 } else { -3.0 });
    let across = across.unwrap_or(0.0);
    let wheel = bevy::input::mouse::MouseWheel {
        unit: bevy::input::mouse::MouseScrollUnit::Line,
        x: across,
        y: lines,
        window,
        // What a mouse always sends; a finger is the other gesture entirely
        // and the lobby reads it as a drag.
        phase: bevy::input::touch::TouchPhase::Moved,
    };
    wheels.write(wheel);
    window_events.write(WindowEvent::MouseWheel(wheel));
    format!("{{\"ok\":true,\"lines\":{lines},\"x\":{across}}}")
}

/// Drops the file at `path` on the window, as a hand from the system's file
/// manager does: the one gesture no pointer route can make.
fn drop_a_file(body: &str, window: Option<Entity>, commands: &mut Commands) -> String {
    let path = field(body, "path").map(std::path::PathBuf::from);
    match (window, path.filter(|path| path.is_file())) {
        (Some(window), Some(path_buf)) => {
            commands.write_message(bevy::window::FileDragAndDrop::DroppedFile { window, path_buf });
            "{\"ok\":true}".to_string()
        }
        (None, _) => "{\"error\":\"no primary window\"}".to_string(),
        (_, None) => "{\"error\":\"path names no file\"}".to_string(),
    }
}

/// Types a line of text as keyboard events.
///
/// Separate from `/key` because the two are read in different places, and
/// only one of them can type. `/key` writes [`ButtonInput`], which is what
/// the *duel's* shortcuts read through the account's keymap; every text field
/// in the client reads [`KeyboardInput`] messages instead, because a
/// character is a logical key and a keymap has nothing to say about it. A
/// harness that could only press keys could sign nobody in.
fn type_text(body: &str, window: Entity, keys: &mut MessageWriter<KeyboardInput>) -> usize {
    let Some(text) = field(body, "text") else {
        return 0;
    };
    let mut typed = 0;
    for character in text.chars() {
        // The physical key is a best guess and mostly unread: a text field
        // takes the logical key. Where nothing sensible maps, the character
        // still arrives.
        let key_code = crate::keys::key_code(&character.to_uppercase().to_string())
            .unwrap_or(KeyCode::Unidentified(NativeKeyCode::Unidentified));
        let logical_key = match character {
            ' ' => Key::Space,
            '\n' => Key::Enter,
            other => Key::Character(other.to_string().into()),
        };
        for state in [ButtonState::Pressed, ButtonState::Released] {
            keys.write(KeyboardInput {
                key_code,
                logical_key: logical_key.clone(),
                state,
                text: Some(character.to_string().into()),
                repeat: false,
                window,
            });
        }
        typed += 1;
    }
    typed
}

/// A modifier by name.
///
/// `crate::keys` deliberately does not list these: in a keymap a modifier is a
/// *flag* on a chord, never a binding of its own, so its table has no entry
/// for one. The harness still has to be able to hold shift, because part of
/// the client is about shift being down — a double-faced card turns over for
/// as long as it is.
fn modifier_code(name: &str) -> Option<KeyCode> {
    Some(match name {
        "ShiftLeft" | "Shift" => KeyCode::ShiftLeft,
        "ShiftRight" => KeyCode::ShiftRight,
        "ControlLeft" | "Control" | "Ctrl" => KeyCode::ControlLeft,
        "ControlRight" => KeyCode::ControlRight,
        "AltLeft" | "Alt" => KeyCode::AltLeft,
        "AltRight" => KeyCode::AltRight,
        "SuperLeft" | "Super" | "Meta" => KeyCode::SuperLeft,
        "SuperRight" => KeyCode::SuperRight,
        _ => return None,
    })
}

/// `Y` for `KeyY`, `1` for `Digit1`.
///
/// The keymap's own table spells a letter `KeyY`, because that is the name a
/// stored keymap has to survive being read by; a caller writing a script by
/// hand reaches for the letter. A refused key answers `200` with an error in
/// it, so `{"name":"Y"}` looked exactly like a key that reached the client and
/// did nothing — which is how `docs/dev/observed-faults.md` came to carry an
/// entry claiming a yes/no question has no keyboard answer at all, since
/// withdrawn. The alias fixes the trap rather than that one morning: a harness
/// that refuses the obvious spelling of a key will be handed it again.
fn harness_alias(name: &str) -> Option<KeyCode> {
    let mut chars = name.chars();
    let only = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    let spelled = if only.is_ascii_alphabetic() {
        format!("Key{}", only.to_ascii_uppercase())
    } else if only.is_ascii_digit() {
        format!("Digit{only}")
    } else {
        return None;
    };
    crate::keys::key_code(&spelled)
}

/// The logical key a named physical key produces.
///
/// A real keyboard reports both, and the client reads both: shortcuts go
/// through [`ButtonInput`] and the account's keymap, while text fields read
/// the logical key out of a [`KeyboardInput`] message. `Tab` was the case
/// that proved it — pressed through the resource alone it moved no focus at
/// all, because the form's tab handling is on the message.
fn logical_key(name: &str) -> Key {
    match name {
        "Tab" => Key::Tab,
        "Enter" | "Return" => Key::Enter,
        "Escape" => Key::Escape,
        "Backspace" => Key::Backspace,
        "Delete" => Key::Delete,
        "Space" => Key::Space,
        "ArrowUp" => Key::ArrowUp,
        "ArrowDown" => Key::ArrowDown,
        "ArrowLeft" => Key::ArrowLeft,
        "ArrowRight" => Key::ArrowRight,
        "Home" => Key::Home,
        "End" => Key::End,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        "F2" => Key::F2,
        "F10" => Key::F10,
        "ContextMenu" => Key::ContextMenu,
        // The punctuation a US layout prints on these keys: a real `/`
        // carries its character, and a chord captured from it is the
        // character's (`ShellChord::ch("/")`, Search), not the bare code.
        "Slash" => Key::Character("/".into()),
        "Comma" => Key::Character(",".into()),
        "Period" => Key::Character(".".into()),
        "Minus" => Key::Character("-".into()),
        "Equal" => Key::Character("=".into()),
        "Semicolon" => Key::Character(";".into()),
        "Quote" => Key::Character("'".into()),
        "Backslash" => Key::Character("\\".into()),
        "Backquote" => Key::Character("`".into()),
        "BracketLeft" => Key::Character("[".into()),
        "BracketRight" => Key::Character("]".into()),
        // The canonical spellings, which `harness_alias` lets a caller write
        // either way round. `Digit2` pressed the physical key and reported no
        // logical one at all, so the ability sheet — which reads its digits
        // as characters, the way the subtype filter does — saw nothing;
        // `2` worked and `Digit2` did not, which is the harness disagreeing
        // with itself about one key.
        _ if name.len() == 6 && name.starts_with("Digit") => Key::Character(name[5..].into()),
        _ if name.len() == 4 && name.starts_with("Key") => {
            Key::Character(name[3..].to_lowercase().into())
        }
        other => match other.chars().next() {
            Some(first) if other.chars().count() == 1 => {
                Key::Character(first.to_lowercase().to_string().into())
            }
            // A key with no logical meaning of its own (`F5`, a modifier).
            // The physical code carries it; consumers that read text ignore
            // this one, which is exactly right.
            _ => Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
        },
    }
}

/// Presses the keys of one chord, returning what was pressed so it can be
/// released next frame.
fn press_chord(
    body: &str,
    keys: &mut ButtonInput<KeyCode>,
    typing: &mut MessageWriter<KeyboardInput>,
    window: Option<Entity>,
) -> Result<Vec<KeyCode>, String> {
    let name = field(body, "name").ok_or("no key name")?;
    let key = crate::keys::key_code(name)
        .or_else(|| modifier_code(name))
        .or_else(|| harness_alias(name))
        .ok_or_else(|| format!("unknown key: {name}"))?;
    // `hold` keeps the key down until a matching `release`, because some of
    // the client is about a key *being* held rather than pressed: shift turns
    // a double-faced card over for as long as it is down. A harness that
    // could only tap could not reach that at all.
    let hold = flag(body, "hold");
    let release = flag(body, "release");
    // `"char"` names the character the key produces, so a script can play
    // a layout: `{"name":"Digit7","char":"/"}` with Shift held is the German
    // `/` (`docs/dev/e2e.md`). Without it the name's own character.
    let produced = field(body, "char").map(str::to_string);
    let logical = produced
        .as_ref()
        .map_or_else(|| logical_key(name), |c| Key::Character(c.as_str().into()));
    if let Some(window) = window {
        // Both channels, because a real key reaches both.
        let states: &[ButtonState] = if hold {
            &[ButtonState::Pressed]
        } else if release {
            &[ButtonState::Released]
        } else {
            &[ButtonState::Pressed, ButtonState::Released]
        };
        for state in states {
            typing.write(KeyboardInput {
                key_code: key,
                logical_key: logical.clone(),
                state: *state,
                text: produced.as_deref().map(Into::into),
                repeat: false,
                window,
            });
        }
    }
    if release {
        keys.release(key);
        return Ok(Vec::new());
    }
    let mut down = Vec::new();
    for (present, modifier) in [
        (flag(body, "shift"), KeyCode::ShiftLeft),
        (flag(body, "ctrl"), KeyCode::ControlLeft),
        (flag(body, "alt"), KeyCode::AltLeft),
        (flag(body, "super"), KeyCode::SuperLeft),
    ] {
        if present {
            keys.press(modifier);
            down.push(modifier);
        }
    }
    keys.press(key);
    down.push(key);
    // A held key is not returned: what is returned is released next frame,
    // and this one stays down until it is asked for by name.
    Ok(if hold { Vec::new() } else { down })
}

/// Moves the cursor, and says which button (if any) is to be clicked there.
///
/// Coordinates are *logical* pixels — what a bevy UI node's `Node` measures
/// in — so a Retina display needs no doubling on the caller's side. `card` is
/// where the card the body names is now, and goes before the body's own.
///
/// Two things are updated, not one, because two different consumers read two
/// different places: [`Window::cursor_position`] is what this client's own hit
/// tests and `set_cursor_position` round-trips read, and a [`CursorMoved`]
/// message (mirrored into [`WindowEvent`], exactly as `bevy_winit` does) is
/// what the picking backend reads. Writing only the first is what left an
/// earlier version clicking at whatever position the pointer had never left.
fn move_pointer(
    body: &str,
    card: Option<Vec2>,
    windows: &mut Query<(Entity, &mut Window), With<PrimaryWindow>>,
    moves: &mut MessageWriter<CursorMoved>,
    window_events: &mut MessageWriter<WindowEvent>,
) -> Result<(Vec2, Option<ButtonDeed>), String> {
    let (entity, mut window) = windows.single_mut().map_err(|_| "no primary window")?;
    let given = match (card, field(body, "x"), field(body, "y")) {
        (Some(card), ..) => Some(card),
        (None, Some(x), Some(y)) => {
            let x: f32 = x.parse().map_err(|_| "x is not a number")?;
            let y: f32 = y.parse().map_err(|_| "y is not a number")?;
            Some(Vec2::new(x, y))
        }
        _ => None,
    };
    let at = if let Some(at) = given {
        aim_cursor(at, entity, &mut window, moves, window_events);
        at
    } else {
        window.cursor_position().ok_or("no x/y and no cursor")?
    };
    Ok((at, button_deed(body)?))
}

/// Puts the cursor at `at` and tells everything that watches it.
///
/// Its own function because [`ClickStage::Aim`] writes the very same move a
/// frame later, and a second spelling of it is a second thing to keep in
/// step: the whole point of the repeat is that the two are identical.
///
/// The delta is computed against where the cursor was, so a repeat writes a
/// zero delta — which is what a real mouse held still reports, and what the
/// picking backend expects of one.
fn aim_cursor(
    at: Vec2,
    entity: Entity,
    window: &mut Mut<Window>,
    moves: &mut MessageWriter<CursorMoved>,
    window_events: &mut MessageWriter<WindowEvent>,
) {
    let previous = window.cursor_position();
    // Avoid marking the window changed. The schedule boundary in `window`
    // also hides this position from winit when unrelated window fields change.
    window
        .bypass_change_detection()
        .set_cursor_position(Some(at));
    let moved = CursorMoved {
        window: entity,
        position: at,
        delta: previous.map(|from| at - from),
    };
    moves.write(moved.clone());
    window_events.write(WindowEvent::CursorMoved(moved));
}

/// What a `/pointer` body asks the button to do, or `None` for a bare move.
///
/// Its own function because it is the half a test can reach: `move_pointer`
/// needs a window and two message writers, so the decision inside it had no
/// way of being asserted except by driving a whole app.
///
/// `hold` and `release` each imply the press they are a stage of, and that is
/// the fix for a trap rather than a convenience. `{"hold":true}` alone used
/// to fall through to the bare-move return and answer `{"ok":true,
/// "clicked":false}` — a `200` that reads like a press that happened, on a
/// route whose whole purpose is photographing what lives between a press and
/// a release. It cost a live proof of `docs/dev/observed-faults.md` 51 one
/// whole gesture, which is the second time this harness has answered a
/// caller's obvious spelling with something that looks like the client doing
/// nothing; `harness_alias` is the first.
fn button_deed(body: &str) -> Result<Option<ButtonDeed>, String> {
    let hold = flag(body, "hold");
    let let_go = flag(body, "release");
    if !flag(body, "press") && !let_go && !hold {
        return Ok(None);
    }
    let button = match field(body, "button").unwrap_or("left") {
        "left" => MouseButton::Left,
        "right" => MouseButton::Right,
        "middle" => MouseButton::Middle,
        other => return Err(format!("unknown button: {other}")),
    };
    // `release` wins over `press`, so a caller that sends both gets the
    // half it can only have meant: you cannot let go of a button on the
    // same call that presses it and still have held it.
    let (stage, hold, word) = if let_go {
        (ClickStage::Release, false, "released")
    } else if hold {
        (ClickStage::Press, true, "held")
    } else {
        (ClickStage::Press, false, "clicked")
    };
    Ok(Some(ButtonDeed {
        button,
        stage,
        hold,
        word,
    }))
}

/// What a `/pointer` call does with the button once the cursor has moved.
struct ButtonDeed {
    button: MouseButton,
    /// The stage to start at: a press for a click or a hold, the release for
    /// a call that only lets go.
    stage: ClickStage,
    /// Whether the press is the end of it.
    hold: bool,
    /// What the answer calls it.
    word: &'static str,
}

/// Marks every press [`advance_clicks`] writes this frame as meant: the
/// harness's presses come frames apart and are not a bouncing switch
/// (`crate::chatter`), however fast the frames run.
fn trust_harness_presses(control: &DevControl, guard: Option<&mut crate::chatter::Debounce>) {
    let Some(guard) = guard else { return };
    for click in &control.clicking {
        if click.stage == ClickStage::Press
            && let Some(button) = click.button.and_then(crate::chatter::pointer_button)
        {
            guard.trust(button);
        }
    }
}

/// Plays the next stage of every pointer deed in flight, one stage per frame.
///
/// The press carries no position of its own — bevy's backend pairs it with the
/// last cursor location it saw, which is the move written the frame before,
/// and written again by [`ClickStage::Aim`] the frame before that.
fn advance_clicks(
    control: &mut DevControl,
    window: Entity,
    win: &mut Mut<Window>,
    buttons: &mut ButtonInput<MouseButton>,
    clicks: &mut MessageWriter<MouseButtonInput>,
    moves: &mut MessageWriter<CursorMoved>,
    window_events: &mut MessageWriter<WindowEvent>,
) {
    for click in std::mem::take(&mut control.clicking) {
        let next = match click.stage {
            // The move, a second time and a whole frame later. A bare move
            // has nothing to press afterwards and goes straight to settling.
            ClickStage::Aim => {
                aim_cursor(click.at, window, win, moves, window_events);
                Some(if click.button.is_some() {
                    click.then
                } else {
                    ClickStage::Settle
                })
            }
            // A held press has no release of its own: the button stays down
            // until a `{"release":true}` comes to lift it.
            ClickStage::Press | ClickStage::Release => {
                let state = if click.stage == ClickStage::Press {
                    ButtonState::Pressed
                } else {
                    ButtonState::Released
                };
                if let Some(button) = click.button {
                    match state {
                        ButtonState::Pressed => buttons.press(button),
                        ButtonState::Released => buttons.release(button),
                    }
                    let input = MouseButtonInput {
                        button,
                        state,
                        window,
                    };
                    clicks.write(input);
                    window_events.write(WindowEvent::MouseButtonInput(input));
                }
                Some(if click.stage == ClickStage::Press && !click.hold {
                    ClickStage::Release
                } else {
                    ClickStage::Settle
                })
            }
            // A frame in which the harness writes nothing, so that the
            // answer leaves after the systems that read the last stage have
            // run rather than before them.
            ClickStage::Settle => None,
        };
        match next {
            Some(stage) => control.clicking.push(Click { stage, ..click }),
            None => {
                let _ = click.reply.send(click.answer);
            }
        }
    }
}

/// Hand one screenshot request to the render-world observer.
fn queue_screenshot(commands: &mut Commands, job: Job) {
    let Some(path) = field(&job.body, "path").map(str::to_string) else {
        let _ = job.reply.send("{\"error\":\"no path\"}".to_string());
        return;
    };
    // The answer waits for the render world, so the sender travels with the
    // observer: replying now would claim that a file already exists.
    commands
        .spawn(Screenshot::primary_window())
        .observe(write_screenshot(path, job.reply));
}

/// Saves the captured frame and only then answers the waiting request.
///
/// One observer does both so the ordering is not a guess: two observers on
/// the same entity have no defined order between them, and a reply that
/// arrives before the file does is a race the caller cannot see.
fn write_screenshot(
    path: String,
    reply: Sender<String>,
) -> impl FnMut(bevy::ecs::observer::On<ScreenshotCaptured>) {
    move |captured| {
        let answer = match captured.image.clone().try_into_dynamic() {
            Ok(image) => {
                let frame = image.to_rgb8();
                let mut dark = 0_usize;
                let mut light = 0_usize;
                for pixel in frame.pixels().step_by(283) {
                    let sum: u16 = pixel.0.into_iter().map(u16::from).sum();
                    dark += usize::from(sum < 220);
                    light += usize::from(sum > 440);
                    if dark >= 32 && light >= 32 {
                        break;
                    }
                }
                match frame.save(&path) {
                    Ok(()) => {
                        serde_json::json!({"ok":true,"path":path,"contrast":dark>=32 && light>=32})
                            .to_string()
                    }
                    Err(err) => format!("{{\"error\":\"cannot write {path}: {err}\"}}"),
                }
            }
            Err(err) => format!("{{\"error\":\"unreadable frame: {err}\"}}"),
        };
        let _ = reply.send(answer);
    }
}

#[cfg(test)]
mod tests;
