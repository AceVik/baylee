//! Client-side settings, remembered across launches.
//!
//! Natively they persist as a small JSON file in the platform config dir
//! (`~/.config/baylee/`, `%APPDATA%\Baylee` on Windows; the choice is
//! `baylee_client_core::userdirs`); in a browser the same JSON lives in `localStorage`,
//! scoped to the origin the client is served from. Both back ends are
//! best-effort by design: a corrupt, missing or unreadable store must never
//! stop the game from starting.

use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether this process may read and write the player's own files.
///
/// **Shut until [`open_store`] opens it, and only [`crate::standalone::run`]
/// does.** A unit test, an integration test under `tests/` and a bench never
/// go through `run`, so every one of them reads nothing and writes nothing,
/// whoever's machine it runs on. Both back ends ask here, below every caller.
///
/// It was `cfg!(test)` at two of the five callers before, and that missed
/// in both directions. `cfg(test)` is set only while this library is
/// compiled for its *own* unit tests, not as the dependency of one in
/// `tests/`. And `Prefs::local` had no guard at all: a settings test passed
/// on the owner's machine, whose `preferences.json` said
/// `skip_empty_blocks: false`, and failed on CI, where no file meant the
/// default. The same unguarded function also *saved*, so a test could have
/// overwritten the owner's preferences, and `offline-decks.json` holds decks
/// built by hand. One door at the store rather than a guard per caller,
/// because the next caller would not have brought one.
static OPEN: AtomicBool = AtomicBool::new(false);

/// Lets this process read and write the player's settings, decks and card
/// text cache. Called once, first thing, by [`crate::standalone::run`].
pub fn open_store() {
    OPEN.store(true, Ordering::Release);
}

/// Whether [`open_store`] has been called in this process.
#[must_use]
pub fn store_is_open() -> bool {
    OPEN.load(Ordering::Acquire)
}

/// The lobby chat window's size in unscaled interface pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatWindowSize {
    /// Horizontal size.
    pub width: f32,
    /// Vertical size.
    pub height: f32,
}

/// Where the lobby chat window stands: its lower-left corner, in the same
/// unscaled interface pixels as its size (`social::window::place`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatWindowPlace {
    /// From the window's left edge.
    pub left: f32,
    /// From the window's foot; 0 is docked on it.
    pub bottom: f32,
}

/// How much room the chat gives a message, its head and its rail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatLayout {
    /// Portraits beside bubbles, with air between them.
    #[default]
    Roomy,
    /// The same shapes, smaller and closer.
    Compact,
    /// One line for each message, without portraits or bubbles.
    Dense,
}

impl ChatLayout {
    /// Every layout, from the most room to the least.
    pub const ALL: [Self; 3] = [Self::Roomy, Self::Compact, Self::Dense];
}

/// Where the player put the stack panel at a table on this device: its
/// top-left corner, in the HUD's logical pixels (`hud::stack` drag). Read
/// through a clamp into whatever window the table has now, and never
/// written back for a smaller window.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StackPanelPlace {
    /// From the window's left edge.
    pub left: f32,
    /// From the window's top edge.
    pub top: f32,
}

/// Device-local Adventure presentation. Lens levels scale each region's
/// authored intensity, so the vault keeps its distinct lighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdventureSettings {
    /// Voice level in percent, independent of interface sounds.
    pub dialogue: u8,
    /// Diffusion of bright highlights, in percent.
    pub bloom: u8,
    /// Darkening around the edges of the camera, in percent.
    pub vignette: u8,
    /// Sun and skylight shadow maps.
    pub shadows: bool,
}

impl Default for AdventureSettings {
    fn default() -> Self {
        Self {
            dialogue: 100,
            bloom: 100,
            vignette: 100,
            shadows: true,
        }
    }
}

/// Everything the client remembers.
#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)] // Independent choices saved on this device.
pub struct ClientSettings {
    /// Scale factor for the card preview tooltip.
    pub preview_scale: f32,
    /// Language card text is requested in (`"en"`, `"de"`, …).
    ///
    /// The gateway falls back to English field by field, so an unavailable
    /// translation costs nothing but English text.
    pub lang: String,
    /// Show the constructed card face instead of the printed image.
    ///
    /// The modifier key (Cmd or Alt) toggles the face for as long as it is
    /// held; this is for players who want to read text all the time.
    pub prefer_text_view: bool,
    /// Last view of the deck editor on this device.
    pub deck_board: bool,
    /// Where the zone browser was left standing, and how big.
    ///
    /// Here and not in `Preferences`, which travels with the account over
    /// `/settings`: a sheet parked clear of the mat on a 1728-wide screen is
    /// a fact about *this screen*, and following the player onto a phone
    /// would be following them with the wrong answer. `None` means it has
    /// never been moved, which is not the same as the default rectangle —
    /// the default depends on the window, and this store does not know one.
    #[serde(default)]
    pub zone_browser: Option<baylee_client_core::browser::Placement>,
    /// Which shape the zone browser draws its list in.
    ///
    /// Beside the rectangle above rather than in `Preferences`, but for the
    /// opposite reason: the rectangle is a fact about *this screen*, and this
    /// is taste that simply has nowhere better to live — a view mode is not
    /// worth a round trip to the gateway and is wanted by a player who has
    /// never signed in. Its own `#[serde(default)]` is the one that matters if
    /// this enum ever grows or loses a variant: an unknown name would
    /// otherwise refuse the whole file and take the player's sheet, their
    /// language and their address with it.
    #[serde(default)]
    pub zone_view: baylee_client_core::browser::ViewMode,
    /// How the dialog of each kind of question was arranged: its place, the
    /// edge it stands against, the shape and the order of its list. On this
    /// device, for [`Self::zone_browser`]'s reason.
    #[serde(
        default,
        deserialize_with = "baylee_client_core::browser::habit::lenient",
        skip_serializing_if = "std::collections::BTreeMap::is_empty"
    )]
    pub zone_habits: baylee_client_core::browser::habit::Habits,
    /// How to show another seat's public reveals on this device.
    #[serde(default)]
    pub reveals: baylee_client_core::reveals::Preferences,
    /// The lobby chat window's size on this device; `None` keeps its responsive default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_window: Option<ChatWindowSize>,
    /// Where the lobby chat window was put on this device; `None` keeps it
    /// docked on the window's foot, where it always stood.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_window_at: Option<ChatWindowPlace>,
    /// The chat window's size at a table; `None` takes the lobby's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_table: Option<ChatWindowSize>,
    /// Where the chat was put at a table; `None` keeps it beside the stack
    /// and above the hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_table_at: Option<ChatWindowPlace>,
    /// How closely the chat is set.
    #[serde(default)]
    pub chat_layout: ChatLayout,
    /// What the chat's files may take up on this device, in megabytes
    /// ([`baylee_client_core::social::media::ROOMS`]); `None` is what a device
    /// of this kind starts with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_files: Option<u32>,
    /// Where the stack panel was dragged to on this device (the owner,
    /// 16.12.2026); `None` keeps it in its column under the report button,
    /// where it always stood. Here and not in `Preferences` for
    /// [`Self::zone_browser`]'s reason: a place is a fact about this screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack_panel_at: Option<StackPanelPlace>,
    /// The address that last signed in here, to fill the sign-in box with.
    ///
    /// Here for the reason the zone browser above is, said from the other
    /// side: it has to be readable *before* anybody has signed in, so it
    /// cannot travel with the account over `/settings`.
    ///
    /// Written on a sign-in that worked and never on one that was refused —
    /// that is the one moment the client knows the name is a real one, and
    /// a remembered typo would be handed back on every launch. The password
    /// is not kept beside it and will not be: that belongs in the platform's
    /// keychain, not in a JSON file in a config directory.
    ///
    /// A file from before usernames (#269) holds an address under
    /// `last_email`, which is read here and still signs in until the end of
    /// 2026; the first sign-in writes the username over it.
    #[serde(default, alias = "last_email")]
    pub last_username: String,
    /// Locally saved gateway addresses; selection is explicit on every launch.
    pub gateways: Vec<String>,
    /// How often each saved gateway was signed in to here, which orders the
    /// list. This device's and nobody else's, like the address above: it is
    /// never sent anywhere. A file from before it counts every gateway as
    /// unused.
    #[serde(default)]
    pub gateway_uses: baylee_client_core::lobby::gateway_use::GatewayUses,
    /// The gateway this player put first in the list ("Make default"), by
    /// address. This device's alone; nothing goes there by itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_gateway: Option<String>,
    /// The guest this device holds at each gateway, by address (#269).
    ///
    /// A guest has no name and no password to sign in with: its session is
    /// the whole of it, so this is the one bearer credential the file holds,
    /// and the reason the file is written readable by its owner alone
    /// ([`store::write_named`]). Removed when the guest signs out or the
    /// gateway says it has ended; left when the gateway is removed from the
    /// list, as the rest of what this device knows of an account is.
    #[serde(default)]
    pub guests: std::collections::BTreeMap<String, baylee_client_core::lobby::KeptGuest>,
    /// How loud the front door's music plays, and whether it is muted (#296).
    ///
    /// This device's, like the address above, and for the same reason: the
    /// music plays on the faces before anybody has signed in, where no
    /// account's settings can be read. A file from before the music opens
    /// with it playing, at the default level.
    #[serde(default)]
    pub music: baylee_client_core::music::MusicLevel,
    /// This device's graphics knobs (`baylee_client_core::graphics`,
    /// applied by `crate::quality`). `None` until the player picks anything:
    /// the GPU then picks the preset on every start, so a device that never
    /// chose follows a better default a later build brings.
    #[serde(
        default,
        deserialize_with = "baylee_client_core::graphics::lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub graphics: Option<baylee_client_core::graphics::Graphics>,
    /// This device's volumes (`baylee_client_core::audiomix`), beside the
    /// music's own level above.
    #[serde(default, deserialize_with = "baylee_client_core::graphics::lenient")]
    pub audio: baylee_client_core::audiomix::AudioMix,
    /// Adventure-only camera and voice preferences.
    #[serde(default, deserialize_with = "baylee_client_core::graphics::lenient")]
    pub adventure: AdventureSettings,
    /// How this device frames the table: the ring's lean (D20) and where
    /// a visit stands (D21), DESIGN-v7. Per device, beside the graphics
    /// knobs: a shot is a fact about the screen it is taken for
    /// (`baylee_client_core::tableview` says why). A file from before it
    /// reads the recommended defaults.
    #[serde(default, deserialize_with = "baylee_client_core::graphics::lenient")]
    pub table: baylee_client_core::tableview::TableView,
    /// The shell's text step, this device's (the shell design, §8): five
    /// steps around the default `M`, `Ctrl/Cmd + = − 0` and Settings ›
    /// Display & Interface. The table's faces do not follow it. Stored as
    /// the step's number; a file from before the rename of 09.10.2026 named
    /// the step and is read one name down, keeping its size
    /// (`TextSize::from_stored`). A file from before it, or one naming a
    /// step this build does not know, reads `M`.
    #[serde(default, deserialize_with = "baylee_client_core::graphics::lenient")]
    pub text_size: crate::shellkit::TextSize,
    /// What this device lets a report carry, and whether it sends crash
    /// reports (#309, #310). Per device, like the music: the form is open
    /// before anybody signs in, and a crash happens whoever is signed in.
    /// A file from before it allows nothing and has not been asked.
    #[serde(default)]
    pub reports: baylee_client_core::bugreport::Consent,
    /// The feedback service, over the one this build was given
    /// (`BAYLEE_FEEDBACK_PUBLIC_URL`): the offline count goes there, and a
    /// report signed in nowhere too when no report address is known;
    /// `""` turns both off. `bugreport::feedback_service` says which
    /// addresses count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback_url: Option<String>,
    /// Where a report goes straight when the client is signed in nowhere,
    /// over the address this build was given (`BAYLEE_REPORT_PUBLIC_URL`);
    /// without either, the feedback service's; `""` turns direct reports
    /// off, and so does `feedback_url = ""` while this is unset, as it did
    /// before this was here (`bugreport::report_address`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_url: Option<String>,
    /// The random id this device sends direct reports under, made with the
    /// first one (`bugreport::kept_device_id`). Never sent to a gateway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_device: Option<String>,
    /// The terms version this device last accepted at each gateway, by
    /// address (WG-1, `DESIGN-v5` §11). A copy, with one job: a guest coming
    /// back with its kept session signs in to nothing, so no `terms_stale`
    /// says whether to ask; this does, against `/info.terms`. The account's
    /// own record is the gateway's. Named in `docs/privacy.md`.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub terms: std::collections::BTreeMap<String, String>,
    /// The report form's Attachments disclosure was closed (remembered per
    /// device, §12; open until it is).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub report_attachments_closed: bool,
    /// Whether this device sends the anonymous offline count while a game
    /// it hosts itself runs (`client_core::usage`). On unless switched
    /// off; a file from before it reads on.
    #[serde(default = "yes")]
    pub usage_count: bool,
    /// The card cache's background fill: on or off, its pace, what it keeps
    /// and how far it may grow (`client_core::cachefill`, `crate::cachefill`).
    /// This device's, since it is this device's disk and connection. A file
    /// from before it reads the defaults.
    #[serde(default, deserialize_with = "baylee_client_core::graphics::lenient")]
    pub card_fill: baylee_client_core::cachefill::FillChoices,
    /// Whom each Central account signed in here lets fill its ranked
    /// search (`client_core::aiplayers`): people only, the local AIs, or
    /// every AI. By account, since consent is the person's; never asked
    /// is no entry, and the first search asks with nothing preselected.
    /// Named in `docs/privacy.md`.
    #[serde(
        default,
        deserialize_with = "baylee_client_core::graphics::lenient",
        skip_serializing_if = "baylee_client_core::aiplayers::Remembered::is_empty"
    )]
    pub ranked_opponents: baylee_client_core::aiplayers::Remembered,
    /// Each Central account's ranked record against AI players, as this
    /// device saw its games settle: wins, losses and draws by kind, the AIs
    /// it beat and the game each was first beaten in
    /// (`client_core::aiplayers::Records`; the own profile's "Against AIs").
    /// Central sends no such history, so it is this device's count.
    #[serde(
        default,
        deserialize_with = "baylee_client_core::graphics::lenient",
        skip_serializing_if = "baylee_client_core::aiplayers::Records::is_empty"
    )]
    pub ranked_against_ai: baylee_client_core::aiplayers::Records,
    /// Version-dependent Gateway AGB acceptances remembered per Central account
    /// and canonical gateway origin (`"version:hex_digest"`), so Ranked skips
    /// re-prompting when the player has already accepted that gateway's current
    /// terms version.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub ranked_gateway_terms:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    /// Last ranked format played or viewed on this device, keyed by Central
    /// account (or `"_"` when signed out).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub ranked_last_format: std::collections::BTreeMap<String, String>,
    /// When whoever administers a gateway looked at its page last on this
    /// device, by the gateway's address: the page tells what happened since.
    /// Sent to that gateway as a moment and to nobody else.
    #[serde(
        default,
        deserialize_with = "baylee_client_core::graphics::lenient",
        skip_serializing_if = "std::collections::BTreeMap::is_empty"
    )]
    pub manage_visits: std::collections::BTreeMap<String, baylee_client_core::manage::today::Visit>,
    /// The provider whose name the assistant's privacy sentence was said
    /// for on this device (`lobby::assistant`): it stands above the first
    /// request, and again when Central names another provider. Empty: never.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub assistant_told: String,
    /// The table this device opened last, for "same as last time" on the
    /// Create-table page: its rules, without its name or its password.
    #[serde(
        default,
        deserialize_with = "baylee_client_core::graphics::lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub last_table: Option<baylee_client_core::lobby::play::LastTable>,
    /// The day this device last wished somebody a happy new year
    /// (`client_core::season::greeting`), so that it does so once a day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_year_greeted: Option<i32>,
    /// Who proposes the lands a spell taps: the Mana AI (the default) or the
    /// heuristic. This device's; an unknown or missing value reads as the net.
    #[serde(
        default,
        deserialize_with = "baylee_client_core::graphics::lenient",
        skip_serializing_if = "is_default_payment"
    )]
    pub mana_payment: baylee_client_core::tableview::ManaPayment,
    /// How this device is operated: the layout for a finger or a pointer, and
    /// a controller's pictures and its button that confirms
    /// (`baylee_client_core::controls`). This device's, since the controller
    /// lies beside it. A file from before it follows the input used last.
    #[serde(
        default,
        deserialize_with = "baylee_client_core::graphics::lenient",
        skip_serializing_if = "baylee_client_core::controls::Controls::is_default"
    )]
    pub controls: baylee_client_core::controls::Controls,
}

/// Whether the payment is the default, which a saved file leaves out.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "The signature serde asks of `skip_serializing_if`"
)]
fn is_default_payment(p: &baylee_client_core::tableview::ManaPayment) -> bool {
    *p == baylee_client_core::tableview::ManaPayment::default()
}

fn yes() -> bool {
    true
}

impl ClientSettings {
    /// What the chat's files may take up here, in megabytes.
    #[must_use]
    pub fn chat_files_mb(&self) -> u32 {
        baylee_client_core::social::media::room(self.chat_files, crate::quality::MOBILE)
    }

    /// The same in bytes, counted as a file manager counts them.
    #[must_use]
    pub fn chat_files(&self) -> u64 {
        u64::from(self.chat_files_mb()) * 1_000_000
    }
}

impl Default for ClientSettings {
    fn default() -> Self {
        Self {
            preview_scale: 1.0,
            lang: "en".to_string(),
            prefer_text_view: false,
            deck_board: false,
            zone_browser: None,
            zone_view: baylee_client_core::browser::ViewMode::default(),
            zone_habits: baylee_client_core::browser::habit::Habits::default(),
            reveals: baylee_client_core::reveals::Preferences::default(),
            chat_window: None,
            chat_window_at: None,
            chat_table: None,
            chat_table_at: None,
            chat_layout: ChatLayout::default(),
            chat_files: None,
            stack_panel_at: None,
            last_username: String::new(),
            gateways: Vec::new(),
            gateway_uses: baylee_client_core::lobby::gateway_use::GatewayUses::default(),
            default_gateway: None,
            guests: std::collections::BTreeMap::new(),
            music: baylee_client_core::music::MusicLevel::default(),
            graphics: None,
            audio: baylee_client_core::audiomix::AudioMix::default(),
            adventure: AdventureSettings::default(),
            table: baylee_client_core::tableview::TableView::default(),
            text_size: crate::shellkit::TextSize::default(),
            reports: baylee_client_core::bugreport::Consent::default(),
            feedback_url: None,
            report_url: None,
            report_device: None,
            terms: std::collections::BTreeMap::new(),
            report_attachments_closed: false,
            usage_count: true,
            card_fill: baylee_client_core::cachefill::FillChoices::default(),
            ranked_opponents: baylee_client_core::aiplayers::Remembered::default(),
            ranked_against_ai: baylee_client_core::aiplayers::Records::default(),
            ranked_gateway_terms: std::collections::BTreeMap::new(),
            ranked_last_format: std::collections::BTreeMap::new(),
            manage_visits: std::collections::BTreeMap::new(),
            assistant_told: String::new(),
            last_table: None,
            new_year_greeted: None,
            mana_payment: baylee_client_core::tableview::ManaPayment::default(),
            controls: baylee_client_core::controls::Controls::default(),
        }
    }
}

/// Where the client looks for the gateway.
///
/// The gateway is where the client signs in, plays, and fetches card text, so
/// the address has to be configurable without a rebuild. Natively:
/// `BAYLEE_GATEWAY` in the environment, then a `.env` file in the working
/// directory, then the development default.
///
/// In a browser there is neither. The page belongs to the gateway that served
/// it, so its origin is the answer. A page off this machine is a developer's
/// (`trunk serve` comes off `:8080` and the gateway is somewhere else) and may
/// name one with `?gateway=…`; a served page obeys nothing in its address
/// (`baylee_client_core::webpage`).
#[must_use]
pub fn gateway_url() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // Nothing configured: a release plays at the live gateway, a debug
        // build at the developer's own.
        let otherwise = if cfg!(debug_assertions) {
            "http://127.0.0.1:28766"
        } else {
            baylee_client_core::lobby::gateway_list::PINNED
        };
        baylee_client_core::lobby::gateway_list::first(
            baylee_client_core::deployment::current(),
            configured_gateway(),
            otherwise,
        )
    }
    #[cfg(target_arch = "wasm32")]
    {
        let query = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        let origin = page_origin();
        // What an earlier build remembered of such an address, which a link
        // could have planted.
        store::remove_key("baylee:gateway");
        // `web drive --own` (baylee-tools) tells its page where Central is.
        let told = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|page| page.query_selector("[data-account*='?central=']").ok()?)
            .is_some();
        trim_url(&baylee_client_core::webpage::first_gateway(
            origin.as_deref(),
            &query,
            baylee_client_core::webpage::own_page(origin.as_deref(), told),
        ))
    }
}

/// The address the environment, a `.env` file or the build names, if any.
#[cfg(not(target_arch = "wasm32"))]
fn configured_gateway() -> Option<String> {
    if let Ok(url) = std::env::var("BAYLEE_GATEWAY")
        && !url.is_empty()
    {
        return Some(trim_url(&url));
    }
    if let Some(url) = dotenv_value("BAYLEE_GATEWAY") {
        return Some(trim_url(&url));
    }
    // A phone has neither. An app started by a tap on an icon inherits no
    // environment, and there is no working directory to put a `.env` in,
    // so on those two targets the address is baked in when the client is
    // compiled — `BAYLEE_GATEWAY=http://192.168.…:28766 cargo dev android`.
    // It sits *after* both runtime lookups on purpose: the iOS simulator
    // does pass an environment through (`SIMCTL_CHILD_BAYLEE_GATEWAY`),
    // and what was passed today must beat what was compiled last week.
    // `build.rs` is the other half — without it cargo would not rebuild
    // when the address changes, and the phone would keep dialling the old
    // one with nothing anywhere saying so.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    if let Some(url) = option_env!("BAYLEE_GATEWAY").filter(|url| !url.is_empty()) {
        return Some(trim_url(url));
    }
    None
}

/// A gateway base URL without its trailing slash — `{base}/decks`, never
/// `{base}//decks`, which is a 404 with no explanation.
fn trim_url(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

/// The page's origin (`window.location.origin`) in a browser; `None`
/// natively, where no page served the client. What it means is decided in
/// `baylee_client_core::lobby::gateway_list::page_gateway`, where it is tested.
#[must_use]
pub fn page_origin() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.location().origin().ok())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Reads one key out of a `.env` file in the working directory.
///
/// Deliberately tiny rather than a dependency: the file holds a handful of
/// deployment knobs, and the format that matters is `KEY=value` with `#`
/// comments. Quotes are stripped because writing `KEY="value"` is the first
/// thing everyone tries.
#[cfg(not(target_arch = "wasm32"))]
pub fn dotenv_value(key: &str) -> Option<String> {
    let text = std::fs::read_to_string(".env").ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != key {
            continue;
        }
        let value = value.trim().trim_matches(['"', '\'']).to_string();
        if !value.is_empty() {
            return Some(value);
        }
    }
    None
}

impl ClientSettings {
    /// Loads the settings (defaults on any problem — a corrupt or missing
    /// store must never stop the game from starting).
    ///
    /// Defaults in a test, because a test never opens the store
    /// ([`store_is_open`]). That mattered here first: the developer set their
    /// own client to German to photograph it, and three lobby tests failed on
    /// the spot, because `LobbyState::new` reads this and they assert on the
    /// words on the screen. A test that passes or fails on whose machine it
    /// runs is worse than no test.
    #[must_use]
    pub fn load() -> Self {
        store::read()
            .and_then(|text| serde_json::from_str::<Self>(&text).ok())
            .map_or_else(Self::first, Self::moved)
    }

    /// The settings of a client that has none yet. A browser tells its page
    /// which language it speaks, and `web/boot.js` has matched that to ours
    /// for its own words; everywhere else the player chooses.
    fn first() -> Self {
        #[allow(unused_mut)] // only a page changes them
        let mut first = Self::default();
        #[cfg(target_arch = "wasm32")]
        if let Some(said) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element())
            .and_then(|page| page.get_attribute("lang"))
        {
            baylee_client_core::Lang::of(&said)
                .code()
                .clone_into(&mut first.lang);
        }
        first
    }

    /// The settings with what a client from before the live gateway's move
    /// (30.10.2026) kept under its former address kept under the new one
    /// (`gateway_list::moved`): the list, the uses, the guest and the
    /// accepted terms. The next [`save`](Self::save) writes it so; running
    /// it again changes nothing. A guest kept under both addresses keeps
    /// both entries: neither token is overwritten.
    #[must_use]
    pub fn moved(mut self) -> Self {
        use baylee_client_core::lobby::gateway_list;
        self.gateways = gateway_list::renamed(std::mem::take(&mut self.gateways));
        self.gateway_uses.moved();
        self.default_gateway = self
            .default_gateway
            .map(|url| gateway_list::moved(&url).to_owned());
        gateway_list::rekeyed(&mut self.guests);
        gateway_list::rekeyed(&mut self.terms);
        gateway_list::rekeyed(&mut self.manage_visits);
        self
    }

    /// Persists the settings (best-effort; neither a read-only home dir nor a
    /// browser with site data blocked is worth a crash).
    ///
    /// Nothing in a test, because a test never opens the store
    /// ([`store_is_open`]). This writes to the player's real config
    /// directory, and the zone browser's drag test, the first time it
    /// released the pointer, moved the sheet in the developer's own client by
    /// the delta the test had invented. The in-memory half is what a test has
    /// business asserting; `settings_round_trip_through_json` proves the
    /// encoding without a file.
    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            store::write(&text);
        }
    }
}

/// Why the client's store kept nothing of what it was handed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The system's own words: a full disk, a folder nobody may write.
    Said(String),
    /// The browser gives this page no store at all.
    Shut,
    /// The browser's store holds as much as a page may keep.
    Full,
}

impl Refused {
    /// The reason in the player's language, as it follows
    /// [`Phrase::SeatNotSaved`].
    #[must_use]
    pub fn words(&self, lang: Lang) -> String {
        match self {
            Self::Said(why) => why.clone(),
            Self::Shut => Phrase::StoreShut.text(lang).to_string(),
            Self::Full => Phrase::StoreFull.text(lang).to_string(),
        }
    }
}

/// A local document may be replaced only after it has been read or
/// rescued. Keep the original in place when the rescue itself fails.
///
/// # Errors
/// The store cannot tell whether it is safe to write.
pub fn document<T: serde::de::DeserializeOwned>(name: &str) -> Result<Option<T>, Refused> {
    let Some(text) = store::document_text(name)? else {
        return Ok(None);
    };
    if let Ok(value) = serde_json::from_str(&text) {
        return Ok(Some(value));
    }
    store::set_aside(name);
    if store::document_text(name)?.is_some() {
        return Err(Refused::Shut);
    }
    Ok(None)
}

/// The native back end: JSON files in the platform config dir.
#[cfg(not(target_arch = "wasm32"))]
pub mod store {
    use super::Refused;

    /// The file the client's own settings live in.
    const SETTINGS: &str = "client-settings.json";

    /// A page's alone.
    pub fn load_the_page_again() {}

    /// Reads the settings JSON, or `None` if there is nothing to read.
    pub fn read() -> Option<String> {
        read_named(SETTINGS)
    }

    /// Writes the settings JSON, creating the config dir if needed.
    pub fn write(text: &str) {
        write_named(SETTINGS, text);
    }

    /// Reads one named document out of the config dir.
    pub fn read_named(name: &str) -> Option<String> {
        std::fs::read_to_string(path(name)?).ok()
    }

    pub(super) fn document_text(name: &str) -> Result<Option<String>, Refused> {
        let Some(file) = path(name) else {
            return Ok(None);
        };
        match std::fs::read_to_string(&file) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {
                set_aside_at(&file);
                if file.try_exists().unwrap_or(true) {
                    Err(Refused::Shut)
                } else {
                    Ok(None)
                }
            }
            Err(error) => Err(Refused::Said(error.to_string())),
        }
    }

    /// Writes one named document, creating the config dir if needed.
    ///
    /// Into a temporary beside it and then renamed, which is what the
    /// gateway's own store already does and for the same reason:
    /// `fs::write` truncates first, so a crash between the truncate and the
    /// last byte leaves a file that parses as nothing. For the settings that
    /// costs a player their window placement; for `offline-decks.json` it
    /// costs them decks they built by hand and cannot regenerate, and that
    /// document goes through this same function.
    pub fn write_named(name: &str, text: &str) {
        if let Some(path) = path(name) {
            write_at(&path, text);
        }
    }

    /// [`write_named`], saying why it did not: for what a player is told is
    /// saved. A process that has not opened the store writes nothing, and
    /// nothing is what it was asked to keep.
    ///
    /// # Errors
    ///
    /// The system's words for a disk that is full or may not be written.
    pub fn keep_named(name: &str, text: &str) -> Result<(), Refused> {
        path(name).map_or(Ok(()), |path| {
            write_at_checked(&path, text).map_err(|e| Refused::Said(e.to_string()))
        })
    }

    /// Reads one named document that is not text: `None` when there is none.
    ///
    /// # Errors
    ///
    /// One that is there and cannot be read, or is larger than `most`.
    pub fn read_bytes(name: &str, most: usize) -> Result<Option<Vec<u8>>, Refused> {
        use std::io::Read as _;
        let said = |error: std::io::Error| Refused::Said(error.to_string());
        let Some(path) = path(name) else {
            return Ok(None);
        };
        let file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(said(error)),
        };
        let mut bytes = Vec::new();
        file.take(most as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(said)?;
        if bytes.len() > most {
            return Err(Refused::Full);
        }
        Ok(Some(bytes))
    }

    /// Writes one named document that is not text.
    ///
    /// # Errors
    ///
    /// The system's words for a disk that is full or may not be written, and
    /// a process that has not opened the store.
    pub fn keep_bytes(name: &str, bytes: &[u8]) -> Result<(), Refused> {
        let path = path(name).ok_or(Refused::Shut)?;
        write_at_checked(&path, bytes).map_err(|e| Refused::Said(e.to_string()))
    }

    /// [`write_named`] at a path, door or no door, for the test that reads
    /// the file's mode back.
    ///
    /// Readable and writable by its owner alone on unix (`0600`): the
    /// settings hold a guest's session (#269), which is the guest, and the
    /// decks are nobody else's either. The temporary is made so, and made so
    /// again when one was left behind, since opening an existing file keeps
    /// its mode; the rename carries it over whatever mode the old file had.
    pub fn write_at(path: &std::path::Path, text: impl AsRef<[u8]>) {
        let _ = write_at_checked(path, text);
    }

    /// Persist before a network operation that depends on recovering this record.
    ///
    /// # Errors
    ///
    /// Errs when the directory cannot be made or the file cannot be written, synced or renamed into place.
    pub fn write_at_checked(path: &std::path::Path, text: impl AsRef<[u8]>) -> std::io::Result<()> {
        use std::io::Write as _;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let temporary = path.with_extension("tmp");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&temporary)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        file.write_all(text.as_ref())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temporary, path)
    }

    /// Removes one named document, if it is there.
    pub fn remove_named(name: &str) {
        if let Some(path) = path(name) {
            let _ = std::fs::remove_file(path);
        }
    }

    /// Puts a document that could not be read under a free name.
    ///
    /// The moment a player's work is actually lost is not the crash — it is
    /// the *next save*, which overwrites a file nobody could parse with a
    /// fresh default. Every reader here answers a parse failure with
    /// defaults, so without this the unreadable bytes are gone within
    /// seconds, and with them any chance of getting the decks back by hand.
    pub fn set_aside(name: &str) {
        let Some(path) = path(name) else {
            return;
        };
        set_aside_at(&path);
    }

    fn set_aside_at(path: &std::path::Path) {
        set_aside_by(path, |from, to| std::fs::hard_link(from, to));
    }

    fn set_aside_by(
        path: &std::path::Path,
        link: impl Fn(&std::path::Path, &std::path::Path) -> std::io::Result<()>,
    ) {
        // A rename can replace an earlier rescue. A hard link claims
        // the name and keeps the original bytes in one operation.
        for n in 0_u64.. {
            let broken = path.with_extension(if n == 0 {
                "broken".into()
            } else {
                format!("broken.{n}")
            });
            match link(path, &broken) {
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Ok(()) => {
                    let _ = std::fs::remove_file(path);
                    return;
                }
                // Android and exFAT refuse hard links. There a look comes
                // before the rename.
                Err(_) => match broken.try_exists() {
                    Ok(true) => {}
                    Ok(false) => {
                        let _ = std::fs::rename(path, &broken);
                        return;
                    }
                    Err(_) => return,
                },
            }
        }
    }

    /// A folder in the config dir (the kept game records, `crate::records`),
    /// and `None` in a process that has not opened the store, as [`path`].
    pub fn folder(name: &str) -> Option<std::path::PathBuf> {
        path(name)
    }

    /// A config-dir file location, and `None` in a process that has not
    /// opened the store ([`super::store_is_open`]): every function here goes
    /// through this one.
    pub fn path(name: &str) -> Option<std::path::PathBuf> {
        if !super::store_is_open() {
            return None;
        }
        resolve(name)
    }

    /// Resolve only after the store gate. `NativeActivity` supplies the
    /// app-private directory even when neither HOME nor XDG exists.
    fn resolve(name: &str) -> Option<std::path::PathBuf> {
        use baylee_client_core::userdirs::{Kind, Os, real_env, user_dir};
        let base = user_dir(Kind::Config, Os::current(), &real_env);
        #[cfg(target_os = "android")]
        let base = android_config(
            base,
            bevy::android::ANDROID_APP
                .get()?
                .internal_data_path()?
                .as_path(),
        );
        Some(base?.join(name))
    }

    /// `NativeActivity` gives us the application's internal `files` directory.
    /// As for the sibling art cache, never infer a package or Android user ID.
    /// Session-bearing documents belong under the private no-backup directory.
    #[cfg(any(target_os = "android", test))]
    fn android_config(
        previous: Option<std::path::PathBuf>,
        files: &std::path::Path,
    ) -> Option<std::path::PathBuf> {
        use std::path::Component;
        if !files.is_absolute() || !files.ends_with("files") {
            return None;
        }
        let app = files.parent().filter(|dir| dir.parent().is_some())?;
        // Keep a previously configured app-private location, but ignore
        // Android's placeholder HOME=/ and any path escaping the sandbox.
        if let Some(dir) = previous
            && dir.starts_with(app)
            && !dir.components().any(|c| c == Component::ParentDir)
        {
            return Some(dir);
        }
        Some(app.join("no_backup").join("baylee"))
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn every_unreadable_document_gets_its_own_name() {
            every_rescue_is_kept(super::set_aside_at);
        }

        #[test]
        fn a_rescue_needs_no_hard_links() {
            every_rescue_is_kept(|path| {
                super::set_aside_by(
                    path,
                    |_, _| Err(std::io::ErrorKind::PermissionDenied.into()),
                );
            });
        }

        fn every_rescue_is_kept(aside: impl Fn(&std::path::Path)) {
            let dir = std::env::temp_dir().join(uuid::Uuid::now_v7().to_string());
            std::fs::create_dir(&dir).unwrap();
            for name in ["ai-decks", "draft-seen", "draft-deck", "builder-drafts"] {
                let path = dir.join(format!("{name}.json"));
                for bytes in [b"first".as_slice(), b"second", &[0xff]] {
                    std::fs::write(&path, bytes).unwrap();
                    aside(&path);
                    assert!(!path.exists());
                }
                assert_eq!(
                    std::fs::read(path.with_extension("broken")).unwrap(),
                    b"first"
                );
                assert_eq!(
                    std::fs::read(path.with_extension("broken.1")).unwrap(),
                    b"second"
                );
                assert_eq!(
                    std::fs::read(path.with_extension("broken.2")).unwrap(),
                    [0xff]
                );
            }
            std::fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn android_settings_stay_private_across_missing_or_placeholder_home() {
            let app = std::env::temp_dir().join("user-12").join("example.app");
            let files = app.join("files");
            let expected = app.join("no_backup").join("baylee");
            for previous in [
                None,
                Some("/.config/baylee".into()),
                Some(app.join("../outside/baylee")),
                Some(app.with_file_name("example.app.other").join("baylee")),
            ] {
                assert_eq!(
                    super::android_config(previous, &files).as_ref(),
                    Some(&expected)
                );
            }
            let existing = files.join(".config/baylee");
            assert_eq!(
                super::android_config(Some(existing.clone()), &files),
                Some(existing)
            );
            assert_eq!(super::android_config(None, &app.join("cache")), None);
            assert_eq!(
                super::android_config(None, std::path::Path::new("files")),
                None
            );
        }

        /// A test process reads and writes none of the player's files.
        ///
        /// `resolve` answers first, so the `None`s below are the door's and
        /// not a missing `HOME`. And the probe is written *before* it is read:
        /// with the door broken, the read would find the write.
        #[test]
        fn a_process_that_never_opened_the_store_reads_and_writes_nothing() {
            const PROBE: &str = "hermetic-probe.json";
            assert!(!super::super::store_is_open(), "nothing in a test opens it");
            let real = super::resolve(PROBE).expect("this machine has a config dir");

            super::write_named(PROBE, "{}");
            assert_eq!(super::read_named(PROBE), None);
            assert!(!real.exists(), "{} was written", real.display());
            assert_eq!(super::path(PROBE), None);
        }

        /// The file holds a guest's session (#269), so only its owner reads
        /// it: a new file, one that was readable by everybody before, and one
        /// written over a temporary a crash left behind.
        #[cfg(unix)]
        #[test]
        fn the_settings_file_is_its_owners_alone() {
            use std::os::unix::fs::PermissionsExt as _;
            let dir = std::env::temp_dir().join(format!(
                "baylee-settings-mode-{}-{}",
                std::process::id(),
                line!()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            let file = dir.join("client-settings.json");
            let mode = |path: &std::path::Path| {
                std::fs::metadata(path)
                    .expect("written")
                    .permissions()
                    .mode()
                    & 0o777
            };

            super::write_at(&file, "{}");
            assert_eq!(mode(&file), 0o600, "a new file");

            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
            std::fs::write(file.with_extension("tmp"), "left over").unwrap();
            std::fs::set_permissions(
                file.with_extension("tmp"),
                std::fs::Permissions::from_mode(0o644),
            )
            .unwrap();
            super::write_at(&file, "{\"lang\":\"de\"}");
            assert_eq!(mode(&file), 0o600, "over a file anybody could read");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "{\"lang\":\"de\"}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// The browser back end: `localStorage`, which survives a reload and is scoped
/// to the origin the client is served from.
#[cfg(target_arch = "wasm32")]
pub mod store {
    use super::Refused;

    /// The `localStorage` key holding the settings JSON. Namespaced because a
    /// browser origin is shared with whatever else is served from it.
    const KEY: &str = "baylee:client-settings";

    /// Loads the page again, which is a browser client's update.
    pub fn load_the_page_again() {
        if let Some(window) = web_sys::window() {
            let _ = window.location().reload();
        }
    }

    /// Reads the settings JSON, or `None` if there is nothing to read.
    pub fn read() -> Option<String> {
        storage()?.get_item(KEY).ok().flatten()
    }

    /// Writes the settings JSON; a full or disabled store is silently ignored.
    pub fn write(text: &str) {
        if let Some(storage) = storage() {
            let _ = storage.set_item(KEY, text);
        }
    }

    /// Reads one named document, under the same namespace.
    pub fn read_named(name: &str) -> Option<String> {
        read_key(&format!("baylee:{name}"))
    }

    pub(super) fn document_text(name: &str) -> Result<Option<String>, Refused> {
        storage()
            .ok_or(Refused::Shut)?
            .get_item(&format!("baylee:{name}"))
            .map_err(|_| Refused::Shut)
    }

    /// Writes one named document, under the same namespace.
    pub fn write_named(name: &str, text: &str) {
        write_key(&format!("baylee:{name}"), text);
    }

    /// [`write_named`], saying when the browser's store refused it.
    ///
    /// # Errors
    ///
    /// A store that is full or switched off.
    pub fn keep_named(name: &str, text: &str) -> Result<(), Refused> {
        storage()
            .ok_or(Refused::Shut)?
            .set_item(&format!("baylee:{name}"), text)
            .map_err(|_| Refused::Full)
    }

    /// Reads one named document that is not text: `None` when there is none.
    ///
    /// # Errors
    ///
    /// One that is there and cannot be read, or is larger than `most`.
    pub fn read_bytes(name: &str, most: usize) -> Result<Option<Vec<u8>>, Refused> {
        use base64::Engine as _;
        let Some(text) = read_named(name) else {
            return Ok(None);
        };
        if text.len() / 4 * 3 > most.saturating_add(2) {
            return Err(Refused::Full);
        }
        base64::engine::general_purpose::STANDARD
            .decode(text)
            .map(Some)
            .map_err(|error| Refused::Said(error.to_string()))
    }

    /// Writes one named document that is not text. The store takes text
    /// alone, and little of it: whole files go on a `files::Shelf`.
    ///
    /// # Errors
    ///
    /// A store that is full or switched off.
    pub fn keep_bytes(name: &str, bytes: &[u8]) -> Result<(), Refused> {
        use base64::Engine as _;
        keep_named(
            name,
            &base64::engine::general_purpose::STANDARD.encode(bytes),
        )
    }

    /// Removes one named document, under the same namespace.
    pub fn remove_named(name: &str) {
        remove_key(&format!("baylee:{name}"));
    }

    /// Puts a document that could not be read under a free name.
    ///
    /// The native back end's note explains why this exists. There is no
    /// half-written value to rescue here — `set_item` is atomic — but the
    /// *other* half of the hazard is the same in a browser as on a disk: a
    /// reader answers a parse failure with defaults and the next save
    /// overwrites the bytes nobody could read. So the key is moved rather
    /// than left to be replaced.
    pub fn set_aside(name: &str) {
        let key = format!("baylee:{name}");
        let Some(store) = storage() else { return };
        let Ok(Some(text)) = store.get_item(&key) else {
            return;
        };
        for n in 0_u64.. {
            let broken = if n == 0 {
                format!("{key}.broken")
            } else {
                format!("{key}.broken.{n}")
            };
            match store.get_item(&broken) {
                Ok(Some(_)) => {}
                Err(_) => return,
                Ok(None) => {
                    if store.set_item(&broken, &text).is_ok() {
                        remove_key(&key);
                    }
                    return;
                }
            }
        }
    }

    /// Reads one namespaced key.
    pub fn read_key(key: &str) -> Option<String> {
        storage()?.get_item(key).ok().flatten()
    }

    /// Writes one namespaced key; a full or disabled store is ignored.
    pub fn write_key(key: &str, value: &str) {
        if let Some(storage) = storage() {
            let _ = storage.set_item(key, value);
        }
    }

    /// Forgets one namespaced key.
    pub fn remove_key(key: &str) {
        if let Some(storage) = storage() {
            let _ = storage.remove_item(key);
        }
    }

    /// The folder `name` beside the settings: a page has none.
    // PLATFORM-TODO(browser): a store for whole files would let a page keep its records.
    #[must_use]
    pub const fn folder(_name: &str) -> Option<std::path::PathBuf> {
        None
    }

    /// Writes a file in such a folder, so never here.
    pub fn write_at(_path: &std::path::Path, _bytes: impl AsRef<[u8]>) {}

    /// The origin's `localStorage`, or `None` when it is unavailable.
    ///
    /// Every step here is genuinely fallible: there is no window off the main
    /// thread, and a browser configured to block site data throws on the
    /// `local_storage` accessor itself rather than returning an empty store.
    ///
    /// And `None` in a process that has not opened the store
    /// ([`super::store_is_open`]): every function here goes through this one.
    fn storage() -> Option<web_sys::Storage> {
        if !super::store_is_open() {
            return None;
        }
        web_sys::window()?.local_storage().ok().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::ClientSettings;

    /// Both back ends hand `load` whatever a previous version wrote, so the
    /// decode has to survive a store that predates a field. `#[serde(default)]`
    /// is what buys that, and it is easy to drop by accident.
    #[test]
    fn a_store_missing_fields_decodes_to_defaults() {
        let settings: ClientSettings = serde_json::from_str("{}").expect("empty object decodes");
        assert!(
            (settings.preview_scale - ClientSettings::default().preview_scale).abs() < f32::EPSILON
        );
        assert_eq!(
            settings.music,
            baylee_client_core::music::MusicLevel::default(),
            "a store from before the music opens with it playing"
        );
        // Legacy files that still carry retired fields (such as `tours`) keep
        // decoding without error.
        let legacy: ClientSettings =
            serde_json::from_str(r#"{"lang":"de","tours":{"lobby":false,"seen":["lobby/door"]}}"#)
                .expect("legacy tours field ignored cleanly");
        assert_eq!(legacy.lang, "de");
    }

    /// A settings file as a client from before the live gateway's move
    /// (30.10.2026) wrote it: everything it kept under the former address
    /// is kept under the new one after [`ClientSettings::load`]'s
    /// [`ClientSettings::moved`] (the guest's token above all, its only
    /// credential), the other gateway's entries stay, and a second pass
    /// changes nothing.
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn a_file_from_before_the_move_keeps_everything_under_the_new_address() {
        use baylee_client_core::lobby::gateway_list::{KEYED, PINNED};
        let old = KEYED;
        let own = "http://10.0.0.2:28766";
        let text = format!(
            r#"{{"gateways":["{own}","{old}"],
                "gateway_uses":{{"{old}":{{"count":5,"last":7}},"{own}":{{"count":1,"last":2}}}},
                "guests":{{"{old}":{{"token":"guest-token","handle":"Guest#1a2b"}}}},
                "terms":{{"{old}":"2026-10-01"}}}}"#
        );
        let read = serde_json::from_str::<ClientSettings>(&text)
            .expect("an old file decodes")
            .moved();
        assert_eq!(read.gateways, vec![own.to_string(), PINNED.to_string()]);
        assert_eq!(read.gateway_uses.of(PINNED).count, 5);
        assert_eq!(read.gateway_uses.of(PINNED).last, 7);
        assert_eq!(read.gateway_uses.of(own).count, 1);
        assert!(!read.gateway_uses.0.contains_key(old));
        let guest = read.guests.get(PINNED).expect("the guest came over");
        assert_eq!(guest.token, "guest-token");
        assert_eq!(guest.handle, "Guest#1a2b");
        assert!(!read.guests.contains_key(old));
        assert_eq!(
            read.terms.get(PINNED).map(String::as_str),
            Some("2026-10-01")
        );
        assert!(!read.terms.contains_key(old));
        let text = serde_json::to_string(&read).expect("encodes");
        assert!(
            !text.contains(old),
            "nothing is written under the old address"
        );
        let again = serde_json::from_str::<ClientSettings>(&text)
            .expect("decodes")
            .moved();
        assert_eq!(again.gateways, read.gateways);
        assert_eq!(again.gateway_uses, read.gateway_uses);
        assert_eq!(again.guests, read.guests);
        assert_eq!(again.terms, read.terms);
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one literal naming every field, then one read of each
    fn settings_round_trip_through_json() {
        let written = ClientSettings {
            adventure: super::AdventureSettings {
                dialogue: 73,
                bloom: 50,
                vignette: 35,
                shadows: false,
            },
            terms: std::iter::once(("https://example.test".to_string(), "v1".to_string()))
                .collect(),
            gateways: vec!["https://example.test".into()],
            preview_scale: 1.75,
            lang: "de".to_string(),
            prefer_text_view: true,
            deck_board: true,
            zone_browser: Some(baylee_client_core::browser::Placement {
                left: 40.0,
                top: 24.0,
                width: 520.0,
                height: 380.0,
            }),
            zone_view: baylee_client_core::browser::ViewMode::Grid,
            zone_habits: baylee_client_core::browser::habit::Habits::default(),
            reveals: baylee_client_core::reveals::Preferences {
                others: baylee_client_core::reveals::Display::Small,
                teammates: baylee_client_core::reveals::Display::Book,
            },
            chat_window: Some(super::ChatWindowSize {
                width: 640.0,
                height: 420.0,
            }),
            chat_window_at: Some(super::ChatWindowPlace {
                left: 220.0,
                bottom: 96.0,
            }),
            chat_table: Some(super::ChatWindowSize {
                width: 420.0,
                height: 300.0,
            }),
            chat_table_at: Some(super::ChatWindowPlace {
                left: 40.0,
                bottom: 260.0,
            }),
            chat_layout: super::ChatLayout::Dense,
            chat_files: Some(5_000),
            stack_panel_at: Some(super::StackPanelPlace {
                left: 64.0,
                top: 300.0,
            }),
            last_username: "player@example.invalid".to_string(),
            default_gateway: Some("https://example.test".into()),
            gateway_uses: {
                let mut uses = baylee_client_core::lobby::gateway_use::GatewayUses::default();
                uses.record("https://example.test");
                uses
            },
            guests: std::iter::once((
                "https://example.test".to_string(),
                baylee_client_core::lobby::KeptGuest {
                    token: "guest-tok".to_string(),
                    handle: "Casper#0007".to_string(),
                },
            ))
            .collect(),
            music: {
                let mut music = baylee_client_core::music::MusicLevel::default();
                music.set_volume(0.3);
                music.set_muted(true);
                music
            },
            graphics: Some({
                let mut graphics = baylee_client_core::graphics::Graphics::of(
                    baylee_client_core::graphics::Preset::Low,
                );
                graphics.adjust(|g| g.vsync = baylee_client_core::graphics::VSync::Off);
                graphics
            }),
            audio: {
                let mut audio = baylee_client_core::audiomix::AudioMix::default();
                audio.set_master(0.4);
                audio.mute_in_background = true;
                audio.priority_cue = false;
                audio
            },
            table: baylee_client_core::tableview::TableView {
                lean: baylee_client_core::tableview::RingLean::Gentle,
                visit: baylee_client_core::tableview::VisitCamera::Across,
                ..Default::default()
            },
            reports: baylee_client_core::bugreport::Consent {
                log: true,
                crashes: baylee_client_core::bugreport::CrashConsent::Never,
                record: baylee_client_core::bugreport::RecordConsent::Never,
                ..baylee_client_core::bugreport::Consent::default()
            },
            feedback_url: Some("https://feedback.example.test".into()),
            report_url: Some("https://gateway.example.test".into()),
            report_device: Some("0123456789abcdef0123456789abcdef".into()),
            text_size: crate::shellkit::TextSize::Xl,
            report_attachments_closed: true,
            usage_count: false,
            card_fill: baylee_client_core::cachefill::FillChoices {
                on: false,
                pace: baylee_client_core::cachefill::Pace::Brisk,
                reach: baylee_client_core::cachefill::Reach::Thumbnails,
                budget: baylee_client_core::cachefill::Budget::Five,
            },
            ranked_opponents: {
                let mut remembered = baylee_client_core::aiplayers::Remembered::default();
                remembered.keep("0193-ann", baylee_client_core::aiplayers::Opponents::Local);
                remembered
            },
            ranked_against_ai: {
                let mut records = baylee_client_core::aiplayers::Records::default();
                records.of_mut("0193-ann").count(
                    [7; 16],
                    &baylee_client_core::aiplayers::AiBadge {
                        kind: baylee_client_core::aiplayers::AiKind::House,
                        label: "Haus-KI · Expert".into(),
                    },
                    baylee_client_core::aiplayers::Verdict::Won,
                );
                records
            },
            ranked_gateway_terms: std::collections::BTreeMap::from([(
                "0193-ann".to_string(),
                std::collections::BTreeMap::from([(
                    "https://play.example".to_string(),
                    "2026.11:0101".to_string(),
                )]),
            )]),
            ranked_last_format: std::collections::BTreeMap::from([(
                "0193-ann".to_string(),
                "commander".to_string(),
            )]),
            manage_visits: std::collections::BTreeMap::from([(
                "https://play.example".to_string(),
                baylee_client_core::manage::today::Visit {
                    before: 1_798_000_000,
                    seen: 1_798_090_000,
                },
            )]),
            assistant_told: "DeepSeek".to_string(),
            last_table: Some(baylee_client_core::lobby::play::LastTable::of(
                &baylee_client_core::lobby::play::TableDraft::of(
                    baylee_client_core::lobby::play::Kind::Star,
                ),
                &[],
            )),
            new_year_greeted: Some(2_461_407),
            mana_payment: baylee_client_core::tableview::ManaPayment::Heuristic,
            controls: baylee_client_core::controls::Controls {
                layout: baylee_client_core::controls::Layout::Touch,
                pictures: baylee_client_core::controls::Pictures::LettersRight,
                confirms: baylee_client_core::controls::Confirms::Lower,
            },
        };
        let text = serde_json::to_string_pretty(&written).expect("serializes");
        let read: ClientSettings = serde_json::from_str(&text).expect("decodes");
        assert_eq!(read.card_fill, written.card_fill);
        assert_eq!(read.controls, written.controls);
        let unknown: ClientSettings = serde_json::from_str(r#"{"card_fill":{"pace":"warp"}}"#)
            .expect("a pace it does not know costs the choices and not the file");
        assert_eq!(
            unknown.card_fill,
            baylee_client_core::cachefill::FillChoices::default()
        );
        assert_eq!(read.graphics, written.graphics);
        assert_eq!(read.audio, written.audio);
        assert_eq!(read.table, written.table);
        assert_eq!(read.chat_window, written.chat_window);
        assert_eq!(read.chat_window_at, written.chat_window_at);
        assert_eq!(read.chat_table, written.chat_table);
        assert_eq!(read.chat_table_at, written.chat_table_at);
        assert_eq!(read.chat_layout, written.chat_layout);
        assert_eq!(read.chat_files(), 5_000_000_000);
        assert_eq!(read.stack_panel_at, written.stack_panel_at);
        assert_eq!(read.adventure, written.adventure);
        assert_eq!(read.ranked_opponents, written.ranked_opponents);
        assert_eq!(read.ranked_against_ai, written.ranked_against_ai);
        assert_eq!(read.ranked_gateway_terms, written.ranked_gateway_terms);
        assert_eq!(read.ranked_last_format, written.ranked_last_format);
        assert_eq!(read.manage_visits, written.manage_visits);
        assert_eq!(read.last_table, written.last_table);
        assert_eq!(
            read.assistant_told, "DeepSeek",
            "the privacy sentence is said once per provider, not every start"
        );
        let unknown: ClientSettings = serde_json::from_str(r#"{"ranked_opponents":[1]}"#)
            .expect("a choice it cannot read costs the choices and not the file");
        assert!(unknown.ranked_opponents.is_empty(), "and asks again");
        assert_eq!(read.feedback_url, written.feedback_url);
        assert_eq!(read.report_url, written.report_url);
        assert_eq!(read.report_device, written.report_device);
        assert_eq!(read.text_size, crate::shellkit::TextSize::Xl);
        let unknown: ClientSettings =
            serde_json::from_str(r#"{"text_size":"huge"}"#).expect("a step it does not know reads");
        assert_eq!(unknown.text_size, crate::shellkit::TextSize::M);
        assert_eq!(read.reports, written.reports);
        assert_eq!(read.gateways, written.gateways);
        assert!((read.preview_scale - 1.75).abs() < f32::EPSILON);
        assert_eq!(read.lang, "de");
        assert!(read.prefer_text_view);
        assert!(read.deck_board);
        assert_eq!(read.reveals, written.reveals);
        assert_eq!(
            unknown.reveals,
            baylee_client_core::reveals::Preferences::default()
        );
        let place = read.zone_browser.expect("the sheet's place survived");
        assert!((place.left - 40.0).abs() < f32::EPSILON);
        assert!((place.width - 520.0).abs() < f32::EPSILON);
        assert_eq!(
            read.zone_view,
            baylee_client_core::browser::ViewMode::Grid,
            "the view the player chose has to come back, or the buttons are a setting that \
             resets every launch"
        );
        assert_eq!(read.last_username, "player@example.invalid");
        assert_eq!(read.default_gateway, written.default_gateway);
        assert_eq!(read.gateway_uses, written.gateway_uses);
        assert_eq!(
            read.music, written.music,
            "a player who silenced the front door's music has it silent on the next start"
        );
        assert_eq!(
            read.reports, written.reports,
            "what a player allowed a report to carry, and a \"don't send\" for crashes, \
             is remembered on this device (#309, #310)"
        );
        assert_eq!(read.gateway_uses.of("https://example.test").count, 1);
        assert_eq!(read.guests, written.guests, "the guest comes back");
    }

    /// A settings file written before usernames (#269) remembered an
    /// address under `last_email`; it still opens the sign-in box on it.
    #[test]
    fn the_address_remembered_before_usernames_is_still_read() {
        let settings: ClientSettings =
            serde_json::from_str(r#"{"last_email":"player@example.invalid"}"#)
                .expect("still decodes");
        assert_eq!(settings.last_username, "player@example.invalid");
    }

    /// A settings file naming a view mode this build has never heard of loads
    /// as the rest of itself, with that one field defaulted.
    ///
    /// `load` is `from_str(…).ok().unwrap_or_default()`, so a field that
    /// refused would take the sheet's rectangle, the language and the
    /// remembered username down with it — which is exactly what one retired
    /// `Action` once did to every key a player had ever bound.
    #[test]
    fn a_retired_view_mode_does_not_take_the_whole_store_with_it() {
        let settings: ClientSettings =
            serde_json::from_str(r#"{"lang":"de","zone_view":"folders"}"#).expect("still decodes");
        assert_eq!(settings.lang, "de", "the rest of the file survived");
        assert_eq!(
            settings.zone_view,
            baylee_client_core::browser::ViewMode::default()
        );
    }

    /// A store written before the language field existed must still load, and
    /// must land on English rather than on an empty language code that would
    /// make every catalog request fail.
    #[test]
    fn an_older_store_defaults_to_english() {
        let settings: ClientSettings =
            serde_json::from_str(r#"{"preview_scale":1.25}"#).expect("decodes");
        assert_eq!(settings.lang, "en");
        assert!(!settings.prefer_text_view);
        assert!(!settings.deck_board);
    }

    /// The gateway address decides where card text comes from, so a trailing
    /// slash must not turn into a double slash in every request path.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_default_gateway_url_has_no_trailing_slash() {
        let url = super::gateway_url();
        assert!(!url.ends_with('/'), "{url}");
        assert!(url.starts_with("http"), "{url}");
    }

    /// I1 (`MANA-CLIENT-TESTPLAN.md`): the Mana-AI pays unless this device
    /// says otherwise.
    #[test]
    fn the_mana_payment_defaults_to_the_net() {
        use baylee_client_core::tableview::ManaPayment;
        assert_eq!(ClientSettings::default().mana_payment, ManaPayment::Net);
        assert_eq!(ManaPayment::default(), ManaPayment::Net);
    }

    /// I2: "heuristic" reads as `Heuristic` and writes back as it was; the
    /// default is left out of a saved file.
    #[test]
    fn the_mana_payment_round_trips() {
        use baylee_client_core::tableview::ManaPayment;
        let settings: ClientSettings =
            serde_json::from_str(r#"{"mana_payment":"heuristic"}"#).expect("decodes");
        assert_eq!(settings.mana_payment, ManaPayment::Heuristic);
        let json = serde_json::to_value(&settings).expect("encodes");
        assert_eq!(json["mana_payment"], "heuristic");
        let back: ClientSettings = serde_json::from_value(json).expect("decodes again");
        assert_eq!(back.mana_payment, ManaPayment::Heuristic);
        let default = serde_json::to_value(ClientSettings::default()).expect("encodes");
        assert!(
            default.get("mana_payment").is_none(),
            "the default is left out"
        );
    }

    /// I3: a missing, unknown or mistyped value reads as the net, and the
    /// file's other settings stay.
    #[test]
    fn an_unreadable_mana_payment_reads_as_the_net() {
        use baylee_client_core::tableview::ManaPayment;
        for value in ["", r#","mana_payment":"quatsch""#, r#","mana_payment":7"#] {
            let text = format!(r#"{{"preview_scale":1.25,"lang":"de"{value}}}"#);
            let settings: ClientSettings = serde_json::from_str(&text)
                .unwrap_or_else(|e| panic!("{text} does not decode: {e}"));
            assert_eq!(settings.mana_payment, ManaPayment::Net, "{text}");
            assert!(
                (settings.preview_scale - 1.25).abs() < f32::EPSILON,
                "{text}"
            );
            assert_eq!(settings.lang, "de", "{text}");
        }
    }

    /// The chat's place beside the hand is gone; the file that kept it is not
    /// thrown away for it.
    #[test]
    fn a_file_that_still_names_the_chat_beside_the_hand_reads() {
        let old = r#"{"table_chat":"open","lang":"de"}"#;
        let new = r#"{"lang":"de"}"#;
        let read = |text: &str| {
            let read: ClientSettings = serde_json::from_str(text).expect("it reads");
            serde_json::to_string(&read).expect("it writes")
        };
        assert_eq!(read(old), read(new));
    }
}
