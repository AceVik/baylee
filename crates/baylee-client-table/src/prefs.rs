//! The account's preferences, and the two places they are kept.
//!
//! ```text
//!   gateway  GET /settings ─┐                     ┌─ PUT /settings
//!                           v                     │
//!                         Prefs  ── every edit ───┴──> local file / localStorage
//! ```
//!
//! Keys and standing orders follow the **account**, so a player who rebinds
//! confirm at home finds it rebound at a friend's table. That is the whole
//! reason the gateway stores them at all — and it stores them as an opaque
//! blob, because it links neither the client's brain nor the engine.
//!
//! The local copy is not a cache of that; it is what an *unsigned-in* client
//! uses. "Play the house AI offline" needs a keymap too, and a lobby that has
//! not been signed into yet has no account to ask. Signing in replaces the
//! local copy with the account's, which is the only ordering that does not
//! quietly upload one machine's defaults over a player's real bindings.
//! Private deck data is the exception. Each account sees only its own shelf.
//!
//! Writes are debounced: a settings screen where every keystroke costs a
//! request would send a dozen while a player drags one slider.

use baylee_client_core::automation::PhaseOrders;
use baylee_client_core::lobby::shelf::labels::Labels;
use baylee_client_core::prefs::{AutoRules, DeckFormatVariant, DeckPlayStats, Keymap, Preferences};
use bevy::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// The document the local copy is stored under.
const LOCAL: &str = "preferences.json";

/// How long an edit sits before it is written back, in seconds.
///
/// Long enough that dragging a slider or holding a key sends one request,
/// short enough that a player who closes the settings screen and quits has
/// already had their change saved.
const DEBOUNCE: f32 = 1.5;

/// Where a `GET /settings` leaves its answer.
///
/// A slot rather than a channel for the same reason as the card text: a
/// `Receiver` is not `Sync`, a Bevy resource must be, and there is only ever
/// one answer in flight.
type Slot = Arc<Mutex<Loading>>;

/// A restored seat can finish before the gateway's settings arrive. Keep
/// those results in the same slot so a change of account discards both.
#[derive(Default)]
struct Loading {
    answer: Option<Result<Preferences, ()>>,
    games: Vec<(String, bool)>,
}

impl Loading {
    fn take(&mut self) -> Option<Result<Preferences, ()>> {
        let mut answer = self.answer.take()?;
        if let Ok(prefs) = &mut answer {
            for (id, won) in self.games.drain(..) {
                prefs.record_deck_game(&id, won);
            }
        }
        Some(answer)
    }
}
type CentralSave = Arc<Mutex<Option<Result<(), baylee_account::Error>>>>;

/// Where an account signed in at Baylee Central keeps its preferences: the
/// lobby's Central worker (`lobby::central::Handle`), which stands above the
/// table and lends itself to [`Prefs`] through this.
pub trait CentralPrefs: Send + Sync {
    /// Sends `preferences` to Central; `done` hears the answer. False when
    /// the worker takes no work.
    fn save_preferences(
        &self,
        preferences: serde_json::Value,
        done: Box<dyn FnOnce(Result<(), baylee_account::Error>) + Send>,
    ) -> bool;
}

/// Only the offline library belongs in local settings, even when storing
/// a recovery copy after a failed account save.
#[derive(Default)]
struct DeviceShelf {
    unreadable: serde_json::Map<String, serde_json::Value>,
    labels: BTreeMap<String, Labels>,
    variants: BTreeMap<String, Vec<DeckFormatVariant>>,
    stats: BTreeMap<String, DeckPlayStats>,
    covers: BTreeMap<String, bool>,
    last_played: BTreeMap<String, u32>,
    favourites: Vec<String>,
    cards: BTreeMap<String, Vec<String>>,
    global_cards: Vec<String>,
}

impl DeviceShelf {
    fn swap(&mut self, prefs: &mut Preferences) {
        use std::mem::swap;
        swap(&mut self.unreadable, &mut prefs.unreadable);
        swap(&mut self.labels, &mut prefs.deck_labels);
        swap(&mut self.variants, &mut prefs.deck_variants);
        swap(&mut self.stats, &mut prefs.deck_stats);
        swap(&mut self.covers, &mut prefs.profile_covers);
        swap(&mut self.last_played, &mut prefs.deck_last_played);
        swap(&mut self.favourites, &mut prefs.favourites);
        swap(&mut self.cards, &mut prefs.deck_card_favourites);
        swap(&mut self.global_cards, &mut prefs.card_favourites);
    }
}

/// The account's preferences, as this client holds them.
#[derive(Resource, Default)]
pub struct Prefs {
    central: Option<Box<dyn CentralPrefs>>,
    central_saving: Option<CentralSave>,
    /// Whether the last save to Central failed.
    pub central_save_failed: bool,
    /// The preferences themselves.
    value: Preferences,
    /// Kept separate while signed in, restored on sign-out.
    device_shelf: Option<DeviceShelf>,
    /// Gateway base URL and account bearer token, once signed in.
    account: Option<(String, String)>,
    /// A `GET /settings` in flight.
    loading: Option<Slot>,
    /// A failed read must never let a partial shelf replace account data.
    gateway_read_failed: bool,
    /// Whether an edit is waiting to be written back.
    dirty: bool,
    /// Seconds left before the pending edit is written back.
    save_in: f32,
}

impl Prefs {
    /// Lets go of the Central handle and its save, and detaches the account.
    pub fn detach_central(&mut self) {
        self.central = None;
        self.central_saving = None;
        self.central_save_failed = false;
        self.detach();
        self.restore_device_shelf();
    }
    /// Takes `handle` as the Central store the preferences are saved to, drops any account link and its save, and delivers `preferences` as the truth.
    pub fn attach_central(
        &mut self,
        handle: impl CentralPrefs + 'static,
        preferences: Preferences,
    ) {
        self.enter_account();
        self.central = Some(Box::new(handle));
        self.central_saving = None;
        self.central_save_failed = false;
        self.loading = None;
        self.account = None;
        self.dirty = false;
        self.deliver(preferences);
    }
    /// The preferences a client starts with: whatever this machine last saw.
    ///
    /// Brought to the current round of shipped defaults where this machine's
    /// copy has not taken it ([`Preferences::adopt_defaults`]), since an
    /// offline table is played with this copy and no account will ever say
    /// otherwise. The first frame writes it.
    #[must_use]
    pub fn local() -> Self {
        let mut prefs = crate::settings::store::read_named(LOCAL)
            .map_or_default(|text| Preferences::from_json(&text));
        let adopted = prefs.adopt_defaults();
        Self {
            value: prefs,
            dirty: adopted,
            ..Self::default()
        }
    }

    /// Takes the account's copy as the truth, and keeps it on this machine.
    ///
    /// An account that has not taken the current round of shipped defaults
    /// takes it here, once ([`Preferences::adopt_defaults`]), and its
    /// write-back is due at once rather than after a debounce: the mark is
    /// what tells the player's next device to leave their stops alone, so it
    /// should be with the account before they have changed one.
    fn deliver(&mut self, arrived: Preferences) {
        self.value = arrived;
        if self.value.adopt_defaults() {
            self.dirty = true;
            self.save_in = 0.0;
        }
        self.store_locally();
    }

    /// The keymap, for resolving this frame's key presses.
    #[must_use]
    pub const fn keymap(&self) -> &Keymap {
        &self.value.keymap
    }

    /// What the client may answer without asking.
    #[must_use]
    pub const fn auto(&self) -> &AutoRules {
        &self.value.auto
    }

    /// The phase rail.
    #[must_use]
    pub const fn orders(&self) -> &PhaseOrders {
        &self.value.orders
    }

    /// The phase rail's *keyboard selection*, which is not a preference.
    ///
    /// Moving the highlight around the rail is navigation, not a setting, and
    /// routing it through [`Prefs::edit`] would post the whole blob to the
    /// gateway on every press of `⇧S`.
    pub const fn rail_cursor(&mut self) -> &mut PhaseOrders {
        &mut self.value.orders
    }

    /// Everything, read-only.
    #[must_use]
    pub const fn all(&self) -> &Preferences {
        &self.value
    }

    /// Changes something, and schedules the write-back.
    pub const fn edit(&mut self) -> Edit<'_> {
        Edit { prefs: self }
    }

    /// Show the result immediately. If this account is still loading, also
    /// apply it to the incoming totals before the first write-back.
    pub fn record_deck_game(&mut self, id: &str, won: bool) {
        if let Some(slot) = &self.loading
            && let Ok(mut loading) = slot.lock()
        {
            loading.games.push((id.to_owned(), won));
        }
        let mut edit = self.edit();
        edit.record_deck_game(id, won);
        if let Ok(day) = u32::try_from(time::OffsetDateTime::now_utc().unix_timestamp() / 86_400) {
            edit.deck_last_played.insert(id.to_owned(), day);
        }
    }

    /// Whether this copy came from the signed-in Central account.
    #[must_use]
    pub fn from_central(&self) -> bool {
        self.central.is_some()
    }

    /// A publisher must not race a debounced change to a deck's visibility.
    #[must_use]
    pub fn covers_saved(&self) -> bool {
        self.central.is_some()
            && self.central_saving.is_none()
            && !self.dirty
            && !self.central_save_failed
    }

    /// The session the preferences are kept under, while signed in: a copy
    /// of the lobby's, which a report must not carry either.
    #[must_use]
    pub fn session_token(&self) -> Option<&str> {
        self.account.as_ref().map(|(_, token)| token.as_str())
    }

    /// Signs in: from here on the account's copy is the truth.
    ///
    /// Called by whatever owns the sign-in — the lobby, or an embedding
    /// application that already has an account. Idempotent, so a lobby that
    /// calls it every frame while signed in costs one request in total.
    pub fn attach(&mut self, gateway: &str, token: &str) {
        if self
            .account
            .as_ref()
            .is_some_and(|(g, t)| g == gateway && t == token)
        {
            return;
        }
        self.account = Some((gateway.to_string(), token.to_string()));
        if self.central.is_some() {
            return;
        }
        self.enter_account();
        self.gateway_read_failed = false;
        // Anything this machine had queued belongs to nobody now: the account
        // is about to say what the preferences are.
        self.dirty = false;
        self.save_in = 0.0;
        let slot: Slot = Arc::default();
        let target = Arc::clone(&slot);
        let mut request = ehttp::Request::get(format!("{gateway}/settings"));
        request
            .headers
            .insert("authorization", format!("Bearer {token}"));
        crate::transport::fetch(request, move |result| {
            let prefs = match result {
                Ok(response) if response.ok => response.text().map(Preferences::from_json),
                Ok(response) => {
                    bevy::log::warn!(status = response.status, "settings request refused");
                    None
                }
                Err(err) => {
                    // Not worth a visible error: the client has a keymap, and
                    // the one it has works.
                    bevy::log::info!("settings unavailable: {err}");
                    None
                }
            };
            if let Ok(mut slot) = target.lock() {
                slot.answer = Some(prefs.ok_or(()));
            }
        });
        self.loading = Some(slot);
    }

    /// Signs out: the account's copy stays on the gateway, and this client
    /// keeps what it has, writing it only to this machine from here on.
    ///
    /// Idempotent, like [`Prefs::attach`], so a caller can follow the token
    /// every frame; a detach that changed nothing must not discard an edit
    /// still waiting on its debounce.
    pub fn detach(&mut self) {
        if self.account.is_none() {
            return;
        }
        self.account = None;
        self.loading = None;
        if self.central.is_some() {
            return;
        }
        self.restore_device_shelf();
    }

    fn enter_account(&mut self) {
        let mut previous = DeviceShelf::default();
        previous.swap(&mut self.value);
        self.device_shelf.get_or_insert(previous);
    }

    fn restore_device_shelf(&mut self) {
        if let Some(mut shelf) = self.device_shelf.take() {
            shelf.swap(&mut self.value);
        }
    }

    fn device_json(&mut self) -> String {
        let Some(shelf) = &mut self.device_shelf else {
            return self.value.to_json();
        };
        // Avoid cloning every list and card note for a volume adjustment.
        shelf.swap(&mut self.value);
        let json = self.value.to_json();
        shelf.swap(&mut self.value);
        json
    }

    /// Writes the local copy. Best effort — a read-only home directory is not
    /// worth interrupting a game for.
    fn store_locally(&mut self) {
        crate::settings::store::write_named(LOCAL, &self.device_json());
    }

    /// Writes the edit that waited, here and to the account. One the account
    /// cannot take yet waits on, for [`sync`] to send.
    fn write_back(&mut self) {
        self.store_locally();
        // Never the interim totals over a history that is still being read.
        self.dirty = self.loading.is_some();
        if !self.dirty {
            self.store_remotely();
        }
    }

    /// Sends the account's copy to the gateway.
    fn store_remotely(&mut self) {
        if let Some(central) = &self.central {
            if self.central_saving.is_some() {
                self.dirty = true;
                return;
            }
            let Ok(preferences) = serde_json::from_str(&self.value.to_json()) else {
                self.central_save_failed = true;
                self.dirty = true;
                return;
            };
            let result = Arc::new(Mutex::new(None));
            let reply = result.clone();
            if central.save_preferences(
                preferences,
                Box::new(move |value| {
                    if let Ok(mut slot) = reply.lock() {
                        *slot = Some(value);
                    }
                }),
            ) {
                self.central_saving = Some(result);
            } else {
                self.dirty = true;
            }
            self.save_in = DEBOUNCE;
            return;
        }
        let Some((gateway, token)) = self.account.as_ref() else {
            return;
        };
        if self.gateway_read_failed {
            return;
        }
        let body = self.value.to_json().into_bytes();
        let mut request = ehttp::Request::post(format!("{gateway}/settings"), body);
        request.method = ehttp::Method::PUT;
        request.headers = ehttp::Headers::new(&[
            ("Accept", "application/json"),
            ("Content-Type", "application/json"),
            ("Authorization", &format!("Bearer {token}")),
        ]);
        crate::transport::fetch(request, |result| match result {
            Ok(response) if response.ok => {}
            Ok(response) => bevy::log::warn!(status = response.status, "settings not saved"),
            Err(err) => bevy::log::info!("settings not saved: {err}"),
        });
    }
}

/// A borrow that marks the preferences dirty when it is dropped.
///
/// The point is that there is no way to change a preference without
/// scheduling the save — a `pub` field would let one caller forget, and the
/// symptom would be a setting that survives until the next restart and then
/// silently reverts.
pub struct Edit<'a> {
    /// The resource being edited.
    prefs: &'a mut Prefs,
}

impl std::ops::Deref for Edit<'_> {
    type Target = Preferences;

    fn deref(&self) -> &Self::Target {
        &self.prefs.value
    }
}

impl std::ops::DerefMut for Edit<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.prefs.value
    }
}

impl Drop for Edit<'_> {
    fn drop(&mut self) {
        self.prefs.dirty = true;
        self.prefs.save_in = DEBOUNCE;
    }
}

/// Installs [`Prefs`] and keeps it in sync.
///
/// Added by both the duel and the lobby, because both read the keymap and
/// only one of them is present in any given launch. `is_plugin_added` rather
/// than an unconditional `add_plugins`: Bevy panics on a duplicate plugin,
/// and "whoever gets there first" is exactly the semantics wanted here.
pub struct PrefsPlugin;

impl Plugin for PrefsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Prefs::local())
            // The keymap is resolved against this, and a headless test has no
            // `InputPlugin` to create it. `init_resource` is what both do, so
            // whichever runs first wins and the other is a no-op — a real
            // keyboard still writes into the same resource.
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, sync);
        crate::leaving::on_leaving(app, put_away);
    }
}

/// Adds [`PrefsPlugin`] unless another plugin already did.
pub fn install(app: &mut App) {
    if !app.is_plugin_added::<PrefsPlugin>() {
        app.add_plugins(PrefsPlugin);
    }
}

/// Takes delivery of the account's copy, and writes edits back once they
/// have stopped arriving.
pub fn sync(mut prefs: ResMut<Prefs>, time: Res<Time>) {
    if let Some(pending) = &prefs.central_saving {
        let completed = pending.lock().ok().and_then(|mut result| result.take());
        if let Some(completed) = completed {
            prefs.central_saving = None;
            prefs.central_save_failed = completed.is_err();
            if completed.is_err() {
                // Keep a separate recovery copy: a later successful login may replace LOCAL.
                crate::settings::store::write_named(
                    "preferences-unsynced.json",
                    &prefs.device_json(),
                );
                prefs.dirty = true;
                prefs.save_in = 10.0;
            }
        }
    }
    if let Some(slot) = prefs.loading.clone() {
        // Never send the interim totals over the account's still-unread
        // history. A failed read leaves the current session's values intact.
        let Some(answer) = slot.lock().ok().and_then(|mut s| s.take()) else {
            return;
        };
        prefs.loading = None;
        if let Ok(arrived) = answer {
            prefs.deliver(arrived);
            bevy::log::info!("preferences loaded from the gateway");
        } else {
            prefs.gateway_read_failed = true;
        }
    }
    if !prefs.dirty {
        return;
    }
    // A save timer is not a visible preference change (#188).
    let prefs = prefs.bypass_change_detection();
    prefs.save_in -= time.delta_secs();
    if prefs.save_in > 0.0 {
        return;
    }
    prefs.write_back();
}

/// The client may be about to end: an edit still waiting is written now.
fn put_away(mut prefs: ResMut<Prefs>) {
    if prefs.dirty {
        prefs.bypass_change_detection().write_back();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::automation::{RailRow, RailSide};

    #[test]
    fn an_account_shelf_never_enters_device_files_or_the_next_account() {
        let mut p = Prefs::default();
        p.value.edit_labels("device", |l| l.folder = "Local".into());
        p.value.favourites.push("device".into());
        p.enter_account();
        assert!(p.value.deck_labels.is_empty());
        assert!(p.value.favourites.is_empty());
        p.value
            .edit_labels("private", |l| l.folder = "Secret".into());
        p.value.favourites.push("private".into());
        p.value
            .deck_stats
            .insert("private".into(), DeckPlayStats::default());
        p.value.card_favourites.push("Island".into());
        p.value
            .deck_card_favourites
            .insert("private".into(), vec!["Island".into()]);
        p.value.capture_deck_variant(
            "private",
            DeckFormatVariant {
                label: "Private list".into(),
                format: "freeform".into(),
                cards: vec!["1 Forest".into()],
                sideboard: Vec::new(),
                commanders: Vec::new(),
                banlist_id: None,
            },
        );
        assert!(p.value.to_json().contains("Secret"));
        p.value.unreadable.insert(
            "deck_labels".into(),
            serde_json::json!({"next":"Private account label"}),
        );
        let device = p.device_json();
        assert!(!device.contains("Private account label"));
        assert!(p.value.to_json().contains("Private account label"));
        assert!(!device.contains("Secret"));
        assert!(!device.contains("private"));
        assert!(!device.contains("Forest"));
        assert!(!device.contains("Island"));
        assert_eq!(Preferences::from_json(&device).favourites, ["device"]);
        assert_eq!(p.value.variants_for_deck("private").len(), 1);
        assert_eq!(p.value.favourites, ["private"]);
        p.enter_account();
        assert!(p.value.deck_labels.is_empty());
        assert!(p.value.deck_variants.is_empty());
        assert!(p.value.deck_stats.is_empty());
        assert!(p.value.favourites.is_empty());
        p.restore_device_shelf();
        assert_eq!(p.value.favourites, ["device"]);
        assert_eq!(p.value.deck_labels["device"].folder, "Local");
    }
    use baylee_client_core::prefs::{Action, Chord};

    /// A phone may end the client once it is off the screen, and a client
    /// that is closed ends with the frame: an edit does not wait longer.
    #[test]
    fn an_edit_is_written_before_the_client_can_end() {
        use bevy::window::AppLifecycle;
        let mut app = App::new();
        app.add_plugins(PrefsPlugin).init_resource::<Time>();
        app.insert_resource(Prefs::default());
        let waits = |app: &mut App| {
            app.update();
            app.world().resource::<Prefs>().dirty
        };
        let edit = |app: &mut App| {
            app.world_mut().resource_mut::<Prefs>().edit().auto = AutoRules::default();
        };
        edit(&mut app);
        assert!(waits(&mut app), "it waits for the next one");
        app.world_mut().write_message(AppLifecycle::Suspended);
        assert!(!waits(&mut app));
        edit(&mut app);
        app.world_mut().write_message(AppExit::Success);
        assert!(!waits(&mut app));
        // The account's own copy is not here yet: it must not be replaced.
        app.world_mut().resource_mut::<Prefs>().loading = Some(Slot::default());
        edit(&mut app);
        app.world_mut().write_message(AppLifecycle::Suspended);
        assert!(waits(&mut app), "the account gets it once it was read");
    }

    #[test]
    fn an_edit_schedules_its_own_write_back() {
        let mut prefs = Prefs::default();
        assert!(!prefs.dirty, "nothing has changed yet");
        prefs
            .edit()
            .keymap
            .bind(Action::Confirm, vec![Chord::key("KeyZ")]);
        assert!(prefs.dirty, "an edit did not schedule a save");
        assert!(prefs.save_in > 0.0, "the save was not debounced");
        assert_eq!(
            prefs.keymap().chords(Action::Confirm),
            &[Chord::key("KeyZ")]
        );
    }

    /// Moving the rail highlight is navigation, not a preference. Routing it
    /// through `edit` would post the whole blob on every `⇧S`.
    #[test]
    fn walking_the_rail_does_not_schedule_a_request() {
        let mut prefs = Prefs::default();
        prefs.rail_cursor().move_selection(1);
        assert!(prefs.orders().selected().is_some());
        assert!(!prefs.dirty, "moving the highlight queued a save");
        // …but toggling a button is.
        prefs.edit().orders.toggle(RailSide::Mine, RailRow::Upkeep);
        assert!(prefs.dirty);
    }

    #[test]
    fn a_late_gateway_read_preserves_games_in_order() {
        let slot: Slot = Arc::default();
        let mut prefs = Prefs {
            loading: Some(slot.clone()),
            ..Prefs::default()
        };
        prefs.record_deck_game("played", true);
        assert_eq!(prefs.all().stats_for_deck("played").wins, 1);
        let mut prior = Preferences::default();
        prior.record_deck_game("played", true);
        slot.lock().unwrap().answer = Some(Ok(prior));
        prefs.record_deck_game("played", false);
        let arrived = slot.lock().unwrap().take().unwrap().unwrap();
        let stats = arrived.stats_for_deck("played");
        assert_eq!(stats.games_played, 3);
        assert_eq!(stats.wins, 2);
        assert_eq!(stats.best_streak, 2);
        assert_eq!(stats.current_streak, 0);
        assert!(slot.lock().unwrap().take().is_none());
    }

    /// Signing in must not upload this machine's defaults over the account's
    /// real bindings — the account's copy is the one that wins.
    #[test]
    fn signing_in_drops_whatever_was_queued_locally() {
        let mut prefs = Prefs::default();
        prefs.edit().auto.skip_empty_blocks = true;
        assert!(prefs.dirty);
        prefs.attach("http://gateway.invalid", "tok");
        assert!(
            !prefs.dirty,
            "a queued local edit would have overwritten the account"
        );
        assert!(
            prefs.loading.is_some(),
            "signing in did not ask for the account's copy"
        );
    }

    /// An account from before the open betas takes their defaults when its
    /// copy arrives, and the account is told at once; the copy that comes
    /// back with the mark is the player's own and is left as it is.
    #[test]
    fn an_arriving_account_takes_the_defaults_once_and_is_told() {
        use baylee_client_core::automation::RailPreset;
        use baylee_client_core::prefs::DEFAULTS_EPOCH;
        let mut stored = Preferences::default();
        stored.orders.set_to(RailPreset::EveryStep);
        stored.auto.skip_opponent_turns = true;
        assert_eq!(stored.defaults_epoch, 0);

        let mut prefs = Prefs::default();
        prefs.deliver(stored);
        assert_eq!(prefs.orders(), &PhaseOrders::default());
        assert_eq!(prefs.auto(), &AutoRules::default());
        assert_eq!(prefs.all().defaults_epoch, DEFAULTS_EPOCH);
        assert!(
            prefs.dirty && prefs.save_in <= 0.0,
            "the account was not told it has taken the round"
        );

        // What the account holds from here on is the player's: a stop set
        // after the round comes back as it was set, and nothing is queued.
        let mut theirs = prefs.all().clone();
        theirs.orders.toggle(RailSide::Mine, RailRow::Upkeep);
        let mut next = Prefs::default();
        next.deliver(theirs.clone());
        assert_eq!(next.all(), &theirs);
        assert!(
            !next.dirty,
            "a second device queued a write over the player's rail"
        );
    }

    #[test]
    fn attaching_the_same_account_twice_asks_once() {
        let mut prefs = Prefs::default();
        prefs.attach("http://gateway.invalid", "tok");
        let first = prefs.loading.clone();
        prefs.attach("http://gateway.invalid", "tok");
        assert!(
            Arc::ptr_eq(
                first.as_ref().expect("a request went out"),
                prefs.loading.as_ref().expect("still the same request")
            ),
            "a second attach with the same credentials started a second request"
        );
        // A different account is a different question, and does ask again.
        prefs.attach("http://gateway.invalid", "other");
        assert!(!Arc::ptr_eq(
            first.as_ref().expect("a request went out"),
            prefs.loading.as_ref().expect("a fresh request")
        ));
    }

    #[test]
    fn signing_out_keeps_the_preferences_but_stops_writing_to_the_account() {
        let mut prefs = Prefs::default();
        prefs.attach("http://gateway.invalid", "tok");
        prefs.edit().auto.skip_opponent_turns = true;
        prefs.detach();
        assert!(
            prefs.auto().skip_opponent_turns,
            "the player lost their settings"
        );
        assert!(prefs.account.is_none());
        prefs.store_remotely(); // a no-op, and must not panic
    }
}
