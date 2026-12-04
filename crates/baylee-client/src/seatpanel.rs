//! The language-model seat's settings panel, on the settings screen
//! (`docs/llm-seat.md`): the profiles a seat bridge (`baylee-seat`) plays,
//! the default among them, the caps across games and what the spend book
//! says was spent today and this month.
//!
//! Everything that decides is `baylee_client_core::llmseat::panel` and
//! tested there; the file and the book are its `desk`. This is the shell
//! round it: when the desk is opened and read again, what it is told the
//! time is, the keys typed into its boxes, and the drawing.
//!
//! On a desktop only, where the bridge runs. A browser and a phone have no
//! bridge beside them, and the settings screen says so in one line.
//!
//! A key never goes in the file. A key typed into any of the file's boxes
//! is refused beside it and never saved; the file holds the *name* of the
//! key's environment variable. Beside it is the key box: what is typed
//! there is drawn masked, with no eye to show it, and handed to the bridge
//! on its stdin (`baylee-seat key set`), which keeps it in the OS
//! credential store under that variable and the host the key goes to
//! (`docs/llm-seat.md` §"Where a key is kept"). Of a kept key the panel
//! knows only that it is kept: it is never read back.

use crate::hud::{UiFonts, palette, tf};
use crate::lobby::{
    FieldLook, Metrics, Press, SettingsPress, button, chip, heading, note, panel, row,
};
use crate::shellkit::focus::Stop;
use baylee_client_core::i18n::{Lang, Phrase};
#[cfg(not(target_arch = "wasm32"))]
use baylee_client_core::llmseat::keys::KeyEntry;
use baylee_client_core::llmseat::keys::{KeyDesk, KeyState};
use baylee_client_core::llmseat::panel::{Act, Disk, PanelFault, Saved, SeatPanel, Slot, Spot};
use baylee_client_core::llmseat::seating::{Preset, protocol_label};
use baylee_client_core::llmseat::{AnswerMode, CapField, Provider};
use bevy::prelude::*;
use bevy::ui::{percent, px};

/// Whether this build sets up the seat: a desktop, where the bridge runs.
pub(crate) const DESKTOP: bool = !cfg!(any(
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
));

/// How often, while the settings screen is up, the file and the book are
/// looked at again (their length and time only; a quiet look reads
/// neither).
const POLL_SECS: f32 = 1.0;

/// The panel, once the settings screen has opened it.
#[derive(Default)]
pub(crate) struct SeatDesk {
    #[cfg(not(target_arch = "wasm32"))]
    opened: Opened,
    /// The key boxes, and what the store was last heard to keep.
    keys: KeyDesk,
    /// The `baylee-seat key` jobs out.
    #[cfg(not(target_arch = "wasm32"))]
    runner: crate::seatbin::KeyRunner,
    /// A paste into the key box the clipboard has not answered.
    #[cfg(not(target_arch = "wasm32"))]
    key_paste: Option<bevy::clipboard::ClipboardRead>,
    /// CLI tools and local `/v1/models` endpoints already queried.
    #[cfg(not(target_arch = "wasm32"))]
    asked_listings: std::collections::BTreeSet<String>,
    /// Completed model listings waiting to be applied to [`SeatPanel`].
    #[cfg(not(target_arch = "wasm32"))]
    listing_answers: ListingAnswers,
}

#[cfg(not(target_arch = "wasm32"))]
type ListingAnswers = std::sync::Arc<std::sync::Mutex<Vec<(String, Vec<String>)>>>;

/// A press on a profile's key box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum KeyPress {
    /// Put the caret in the key box of the profile at this place.
    Focus(usize),
    /// Hand the typed key to the store.
    Submit,
    /// Forget the key kept for the profile at this place.
    Delete(usize),
}

/// The provider's address variable, read from this program's environment
/// for a key's entry (the bridge it starts inherits it).
fn env_var(name: &str) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var(name).ok()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        None
    }
}

/// Whether the desk is open, and on what.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
enum Opened {
    /// Not yet, or never: a test, whose process may not touch the
    /// player's files ([`crate::settings::store_is_open`]).
    #[default]
    Not,
    /// This system names no configuration directory.
    Nowhere,
    /// The panel over the file, and a paste the clipboard has not answered.
    Desk(Box<Desk>),
}

#[cfg(not(target_arch = "wasm32"))]
struct Desk {
    desk: baylee_client_core::llmseat::desk::Desk,
    paste: Option<(Spot, bevy::clipboard::ClipboardRead)>,
}

// Desktop-only file and bridge state; method form keeps callers uniform on wasm.
#[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))]
impl SeatDesk {
    /// Opens the desk on the player's settings file, the first time the
    /// settings screen is up, and afterwards reads again whatever changed
    /// on disk. Whether anything drawn changed.
    pub(crate) fn poll(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            match &mut self.opened {
                Opened::Not if DESKTOP && crate::settings::store_is_open() => {
                    use baylee_client_core::llmseat::store::configured_path;
                    use baylee_client_core::userdirs::{Os, real_env};
                    // The file the bridges this client seats read: the one
                    // `BAYLEE_SEAT_CONFIG` names, else the config directory's.
                    self.opened = match configured_path(Os::current(), &real_env) {
                        Some(path) => Opened::Desk(Box::new(Desk {
                            desk: baylee_client_core::llmseat::desk::Desk::open(path, now()),
                            paste: None,
                        })),
                        None => Opened::Nowhere,
                    };
                    true
                }
                Opened::Desk(open) => open.desk.poll(now()),
                Opened::Not | Opened::Nowhere => false,
            }
        }
        #[cfg(target_arch = "wasm32")]
        false
    }

    /// Opens the desk on the settings file at `path`, as a test's scratch
    /// directory has it: a test never opens the player's own.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn open_at(&mut self, path: std::path::PathBuf) {
        self.opened = Opened::Desk(Box::new(Desk {
            desk: baylee_client_core::llmseat::desk::Desk::open(path, now()),
            paste: None,
        }));
    }

    /// Whether the desk is open, so a poll is a look at the files rather
    /// than the opening of them.
    fn is_open(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            !matches!(self.opened, Opened::Not)
        }
        #[cfg(target_arch = "wasm32")]
        true
    }

    /// The panel, when there is one.
    #[must_use]
    pub(crate) fn panel(&self) -> Option<&SeatPanel> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Opened::Desk(open) = &self.opened {
            return Some(open.desk.panel());
        }
        None
    }

    /// Whether a box of the panel has the caret.
    #[must_use]
    pub(crate) fn typing(&self) -> bool {
        self.panel().is_some_and(SeatPanel::typing) || self.keys.typing().is_some()
    }

    /// The entry the shown profile keeps its key under, as its boxes say.
    #[cfg(not(target_arch = "wasm32"))]
    fn shown_entry(&self) -> Option<(usize, KeyEntry)> {
        let panel = self.panel()?;
        let at = panel.selected()?;
        Some((at, panel.key_entry(at, &env_var)?))
    }

    /// Takes what the key jobs came to, asks the store about the shown
    /// profile's entry once, and starts the jobs waiting. Whether anything
    /// drawn changed. Runs every frame the settings screen is up and costs
    /// a lock when nothing is out; no job runs in a test, which may not
    /// touch the player's store ([`crate::settings::store_is_open`]).
    #[allow(clippy::too_many_lines)]
    pub(crate) fn pump(
        &mut self,
        also: Option<&baylee_client_core::llmseat::keys::KeyEntry>,
    ) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut changed = false;
            for (entry, came) in self.runner.take() {
                self.keys.answered(&entry, came);
                changed = true;
            }
            if let Some((_, entry)) = self.shown_entry() {
                self.keys.look(&entry);
            }
            // The chair's sheet in a room draws the key box of its adapter.
            if let Some(entry) = also {
                self.keys.look(entry);
            }
            while let Some(job) = self.keys.next_job() {
                if crate::settings::store_is_open() {
                    self.runner.run(job);
                } else {
                    let entry = job.entry().clone();
                    self.keys
                        .answered(&entry, Ok(KeyState::Unavailable("not in a test".into())));
                    changed = true;
                }
            }
            let landed = std::mem::take(
                &mut *self
                    .listing_answers
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            );
            if !landed.is_empty()
                && let Some(panel) = self.panel_mut()
            {
                for (key, ids) in landed {
                    if panel.set_listed(key, ids) {
                        changed = true;
                    }
                }
            }
            if crate::settings::store_is_open() {
                let (cli_reqs, url_reqs) = if let Some(panel) = self.panel() {
                    let mut cli_reqs = Vec::new();
                    let mut url_reqs = Vec::new();
                    for at in 0..panel.len() {
                        if let Some(tool) = panel.cli_tool(at) {
                            let key = format!("cli:{}", tool.name());
                            let cmd = panel
                                .buffer(Spot::Profile(at, Slot::Command))
                                .map(|b| b.text().trim().to_string())
                                .filter(|s| !s.is_empty());
                            cli_reqs.push((key, tool, cmd));
                        } else if panel.provider(at) == Some(Provider::OpenAi) {
                            let base = panel
                                .buffer(Spot::Profile(at, Slot::BaseUrl))
                                .map(|b| b.text().trim())
                                .filter(|s| !s.is_empty());
                            let ep = baylee_client_core::llmseat::models::Endpoint::new(
                                Provider::OpenAi,
                                base,
                            );
                            if let Some(url) = baylee_client_core::llmseat::models::listing_url(ep)
                            {
                                url_reqs.push(url);
                            }
                        }
                    }
                    (cli_reqs, url_reqs)
                } else {
                    (Vec::new(), Vec::new())
                };
                for (key, tool, cmd) in cli_reqs {
                    if self.asked_listings.insert(key.clone()) {
                        let answers = std::sync::Arc::clone(&self.listing_answers);
                        std::thread::spawn(move || {
                            let ids = crate::seatbin::discover_cli_models(tool, cmd.as_deref());
                            answers
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner)
                                .push((key, ids));
                        });
                    }
                }
                for url in url_reqs {
                    if self.asked_listings.insert(url.clone()) {
                        let answers = std::sync::Arc::clone(&self.listing_answers);
                        let request = ehttp::Request::get(&url);
                        crate::transport::fetch(request, move |result| {
                            let ids = result
                                .ok()
                                .filter(|r| r.ok)
                                .and_then(|r| r.text().map(str::to_string))
                                .and_then(|body| {
                                    baylee_client_core::llmseat::models::parse_listing(&body).ok()
                                })
                                .unwrap_or_default();
                            answers
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner)
                                .push((url, ids));
                        });
                    }
                }
            }
            changed
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = also;
            false
        }
    }

    /// The key boxes, to read: the chair's sheet in a room draws the one of
    /// its adapter (`lobby::room::chair`).
    pub(crate) fn key_desk(&self) -> &KeyDesk {
        &self.keys
    }

    /// Puts the caret in the key box of `entry`, outside the panel.
    pub(crate) fn focus_key(&mut self, entry: &baylee_client_core::llmseat::keys::KeyEntry) {
        if let Some(panel) = self.panel_mut() {
            panel.blur();
        }
        self.keys.focus(entry);
    }

    /// Hands the key typed into the box with the caret to the store.
    pub(crate) fn submit_key(&mut self) {
        self.keys.submit();
    }

    /// Forgets the key kept for `entry`.
    pub(crate) fn forget_key(&mut self, entry: &baylee_client_core::llmseat::keys::KeyEntry) {
        self.keys.delete(entry);
    }

    /// The key boxes, for a test to tell what the store answered.
    #[cfg(test)]
    pub(crate) fn keys_mut(&mut self) -> &mut KeyDesk {
        &mut self.keys
    }

    /// Does what a press on a key box asks.
    pub(crate) fn key_press(&mut self, press: KeyPress) {
        if let Some(panel) = self.panel_mut() {
            panel.blur();
        }
        match press {
            KeyPress::Focus(at) | KeyPress::Delete(at) => {
                let entry = self.panel().and_then(|panel| panel.key_entry(at, &env_var));
                if let Some(entry) = entry {
                    if matches!(press, KeyPress::Focus(_)) {
                        self.keys.focus(&entry);
                    } else {
                        self.keys.delete(&entry);
                    }
                }
            }
            KeyPress::Submit => self.keys.submit(),
        }
    }

    /// The panel, to change.
    fn panel_mut(&mut self) -> Option<&mut SeatPanel> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Opened::Desk(open) = &mut self.opened {
            return Some(open.desk.panel_mut());
        }
        None
    }

    /// Does what a press on the panel asks. [`Act::Save`] writes the file.
    pub(crate) fn act(&mut self, act: Act) {
        self.keys.blur();
        #[cfg(not(target_arch = "wasm32"))]
        if let Opened::Desk(open) = &mut self.opened {
            open.desk.act(act);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = act;
    }

    /// Takes the caret out of the panel, when anything else is pressed.
    pub(crate) fn blur(&mut self) {
        self.keys.blur();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.key_paste = None;
            if let Opened::Desk(open) = &mut self.opened {
                open.desk.panel_mut().blur();
                open.paste = None;
            }
        }
    }

    /// What the file is, to name it on the panel.
    fn path(&self) -> Option<String> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Opened::Desk(open) = &self.opened {
            return Some(open.desk.path().display().to_string());
        }
        None
    }

    /// Whether the system names no configuration directory.
    fn nowhere(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            matches!(self.opened, Opened::Nowhere)
        }
        #[cfg(target_arch = "wasm32")]
        false
    }
}

/// The moment the spend is read at: this machine's clock, and its offset
/// from UTC then, where the platform says (else the days are UTC's, and the
/// panel says so).
#[cfg(not(target_arch = "wasm32"))]
fn now() -> baylee_client_core::llmseat::ledger::Moment {
    let unix = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
        });
    let offset = time::OffsetDateTime::from_unix_timestamp(unix)
        .ok()
        .and_then(|utc| time::UtcOffset::local_offset_at(utc).ok())
        .map(time::UtcOffset::whole_seconds);
    baylee_client_core::llmseat::ledger::Moment { unix, offset }
}

/// Opens the desk when the settings screen is up, and looks at the files
/// again once a second while it stays up. The key jobs run for the chair's
/// sheet in a room as well, whose adapter has a key box of its own.
///
/// Through `bypass_change_detection`, so a quiet look marks nothing
/// changed and the screen is not rebuilt for it.
pub(crate) fn poll(
    mut state: ResMut<crate::lobby::LobbyState>,
    time: Res<Time<Real>>,
    mut last: Local<Option<f32>>,
    mut up: Local<bool>,
) {
    let settings = DESKTOP && state.settings_open();
    let chair = if DESKTOP && !settings && state.chair_sheet.is_some() && !state.hosted_sheet {
        state.llm.draft_key_entry()
    } else {
        None
    };
    if !settings && chair.is_none() {
        *last = None;
        if std::mem::take(&mut *up) {
            // Opened again later, every key is asked about anew: one may
            // have been kept from a terminal meanwhile.
            state.bypass_change_detection().seat.keys.forget();
        }
        return;
    }
    *up = true;
    if state.bypass_change_detection().seat.pump(chair.as_ref()) {
        state.set_changed();
    }
    if !settings {
        // The file is the settings screen's to watch.
        *last = None;
        return;
    }
    let at = time.elapsed_secs();
    if state.seat.is_open() && last.is_some_and(|last| at - last < POLL_SECS) {
        return;
    }
    *last = Some(at);
    if state.bypass_change_detection().seat.poll() {
        state.set_changed();
    }
}

/// Types into the panel's box with the caret: the keys the lobby's other
/// boxes answer, `Tab` to the next box, `Enter` to save and `Escape` to
/// put the caret away. Touches the lobby only when a key was pressed or a
/// paste landed, so a quiet frame rebuilds nothing.
pub(crate) fn keys(
    keys: &mut MessageReader<bevy::input::keyboard::KeyboardInput>,
    codes: &ButtonInput<KeyCode>,
    state: &mut ResMut<crate::lobby::LobbyState>,
    clipboard: Option<&mut bevy::clipboard::Clipboard>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        land_paste(state);
        if keys.is_empty() {
            return;
        }
        if !state.seat.typing() {
            keys.clear();
            return;
        }
        if state.seat.keys.typing().is_some() {
            type_key(keys, codes, &mut state.seat, clipboard);
            return;
        }
        let Opened::Desk(open) = &mut state.seat.opened else {
            keys.clear();
            return;
        };
        type_keys(keys, codes, open, clipboard);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (codes, state, clipboard);
        keys.clear();
    }
}

/// Types into the key box: what the other boxes answer, but `Enter` hands
/// the key over and `Tab` and `Escape` drop it. Nothing typed here is
/// logged, and the box draws it masked.
#[cfg(not(target_arch = "wasm32"))]
fn type_key(
    keys: &mut MessageReader<bevy::input::keyboard::KeyboardInput>,
    codes: &ButtonInput<KeyCode>,
    seat: &mut SeatDesk,
    clipboard: Option<&mut bevy::clipboard::Clipboard>,
) {
    use baylee_client_core::textbuf::{Dir, Step, TextBuffer};
    use bevy::input::keyboard::Key;
    let shift = codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let command = codes.any_pressed([
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);
    let mut clipboard = clipboard;
    for key in keys.read() {
        if !key.state.is_pressed() || seat.keys.typing().is_none() {
            continue;
        }
        let desk = &mut seat.keys;
        match &key.logical_key {
            Key::Backspace => desk.edit(TextBuffer::delete_back),
            Key::Delete => desk.edit(TextBuffer::delete_forward),
            Key::ArrowLeft => desk.edit(|b| b.move_caret(Step::Char, Dir::Left, shift)),
            Key::ArrowRight => desk.edit(|b| b.move_caret(Step::Char, Dir::Right, shift)),
            Key::Home => desk.edit(|b| b.move_caret(Step::Line, Dir::Left, shift)),
            Key::End => desk.edit(|b| b.move_caret(Step::Line, Dir::Right, shift)),
            Key::Tab | Key::Escape => desk.blur(),
            Key::Enter => desk.submit(),
            Key::Character(text) if command => {
                if text.eq_ignore_ascii_case("a") {
                    desk.edit(TextBuffer::select_all);
                } else if text.eq_ignore_ascii_case("v")
                    && let Some(cb) = clipboard.as_deref_mut()
                {
                    let mut read = cb.fetch_text();
                    match read.poll_result() {
                        Some(Ok(text)) => desk.edit(|b| b.insert(text.trim())),
                        Some(Err(_)) => {}
                        None => seat.key_paste = Some(read),
                    }
                }
            }
            _ => {
                if let Some(text) = key.text.as_ref() {
                    desk.edit(|b| b.insert(text));
                }
            }
        }
    }
}

/// Lands a paste the clipboard has now answered, in the box it was asked
/// for while that box still has the caret.
#[cfg(not(target_arch = "wasm32"))]
fn land_paste(state: &mut ResMut<crate::lobby::LobbyState>) {
    if state.seat.key_paste.is_some() {
        let seat = &mut state.bypass_change_detection().seat;
        let answer = seat
            .key_paste
            .as_mut()
            .and_then(bevy::clipboard::ClipboardRead::poll_result);
        if let Some(answer) = answer {
            seat.key_paste = None;
            if let Ok(text) = answer
                && seat.keys.typing().is_some()
            {
                seat.keys.edit(|b| b.insert(text.trim()));
                state.set_changed();
            }
        }
    }
    let Opened::Desk(open) = &state.seat.opened else {
        return;
    };
    let Some((spot, _)) = &open.paste else {
        return;
    };
    let spot = *spot;
    let seat = &mut state.bypass_change_detection().seat;
    let Opened::Desk(open) = &mut seat.opened else {
        return;
    };
    let Some(answer) = open.paste.as_mut().and_then(|(_, read)| read.poll_result()) else {
        return;
    };
    open.paste = None;
    if let Ok(text) = answer
        && open.desk.panel().focus() == Some(spot)
    {
        open.desk.panel_mut().edit(|buffer| buffer.insert(&text));
        state.set_changed();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn type_keys(
    keys: &mut MessageReader<bevy::input::keyboard::KeyboardInput>,
    codes: &ButtonInput<KeyCode>,
    open: &mut Desk,
    mut clipboard: Option<&mut bevy::clipboard::Clipboard>,
) {
    use baylee_client_core::textbuf::{Dir, Step, TextBuffer};
    use bevy::input::keyboard::Key;
    // Read once for the batch, as the lobby's boxes do: a key event carries
    // no modifier state of its own.
    let shift = codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let word = codes.any_pressed([
        KeyCode::AltLeft,
        KeyCode::AltRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);
    let line = codes.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]);
    let command = line || codes.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let reach = if line {
        Step::Line
    } else if word {
        Step::Word
    } else {
        Step::Char
    };
    for key in keys.read() {
        if !key.state.is_pressed() || !open.desk.panel().typing() {
            continue;
        }
        let panel = open.desk.panel_mut();
        match &key.logical_key {
            Key::Backspace => panel.edit(TextBuffer::delete_back),
            Key::Delete => panel.edit(TextBuffer::delete_forward),
            Key::ArrowLeft => panel.edit(|b| b.move_caret(reach, Dir::Left, shift)),
            Key::ArrowRight => panel.edit(|b| b.move_caret(reach, Dir::Right, shift)),
            Key::Home => panel.edit(|b| b.move_caret(Step::Line, Dir::Left, shift)),
            Key::End => panel.edit(|b| b.move_caret(Step::Line, Dir::Right, shift)),
            Key::Tab => panel.tab(shift),
            Key::Escape => panel.blur(),
            Key::Enter => open.desk.act(Act::Save),
            Key::Character(text) if command => {
                if text.eq_ignore_ascii_case("a") {
                    panel.edit(TextBuffer::select_all);
                } else if text.eq_ignore_ascii_case("v")
                    && let Some(cb) = clipboard.as_deref_mut()
                    && let Some(spot) = panel.focus()
                {
                    let mut read = cb.fetch_text();
                    match read.poll_result() {
                        // `insert` drops the line breaks a copied value
                        // brings along.
                        Some(Ok(text)) => panel.edit(|b| b.insert(&text)),
                        Some(Err(_)) => {}
                        None => open.paste = Some((spot, read)),
                    }
                }
            }
            _ => {
                if let Some(text) = key.text.as_ref() {
                    panel.edit(|b| b.insert(text));
                }
            }
        }
    }
}

// ------------------------------------------------------------------ drawing

/// Localized label for a ready-made language-model adapter preset.
pub(crate) const fn preset_label(preset: Preset, lang: Lang) -> &'static str {
    match (lang, preset) {
        (Lang::De, Preset::DeepSeekAnthropic) => "DeepSeek (Anthropic-Protokoll)",
        (Lang::De, Preset::LmStudio) => "LM Studio (dieser Rechner)",
        _ => preset.label(),
    }
}

/// Whether the variable named `name` is set, and not blank, in this
/// program's environment — as the bridge's own reading of it
/// (`baylee-seat`'s `Secret::new`) takes it. Its value is never kept.
pub(crate) fn is_set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| !value.to_string_lossy().trim().is_empty())
}

/// Draws the panel into the settings screen's scrolling column `root`.
pub(crate) fn draw(
    commands: &mut Commands,
    root: Entity,
    seat: &SeatDesk,
    lang: Lang,
    fonts: &UiFonts,
    metrics: Metrics,
) {
    if !DESKTOP {
        let line = note(commands, fonts, metrics, Phrase::SeatDesktopOnly.text(lang));
        commands.entity(root).add_child(line);
        return;
    }
    if !seat.is_open() {
        return;
    }
    let column = panel(commands, metrics, percent(100), 0.0);
    commands.entity(column).insert(Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(metrics.gap * 0.8),
        padding: UiRect::all(px(metrics.pad * 1.5)),
        border_radius: BorderRadius::all(px(14)),
        border: UiRect::all(px(1)),
        ..default()
    });
    commands.entity(root).add_child(column);
    let title = heading(commands, fonts, metrics, Phrase::SeatPanelTitle.text(lang));
    let about = note(commands, fonts, metrics, Phrase::SeatPanelAbout.text(lang));
    commands.entity(column).add_children(&[title, about]);
    if seat.nowhere() {
        let line = note(commands, fonts, metrics, Phrase::SeatNoConfigDir.text(lang));
        commands.entity(column).add_child(line);
        return;
    }
    let (Some(panel), Some(path)) = (seat.panel(), seat.path()) else {
        return;
    };
    let file = note(
        commands,
        fonts,
        metrics,
        &Phrase::SeatFileAt.fill(lang, &[path.as_str()]),
    );
    commands.entity(column).add_child(file);
    let faults = panel.faults();
    let mut out = Drawn {
        commands,
        fonts,
        metrics,
        lang,
        panel,
        faults: &faults,
        keys: &seat.keys,
        tabs: Tabs::new(crate::settingsui::keys::SETTINGS.name, "llm"),
    };
    match panel.disk() {
        Disk::Refused(why) => {
            out.line(
                column,
                &Phrase::SeatFileRefused.fill(lang, &[why.as_str()]),
                palette::DANGER,
            );
        }
        Disk::Missing if panel.is_empty() => {
            out.line(column, Phrase::SeatEmpty.text(lang), palette::MUTED);
        }
        Disk::Read(_) | Disk::Missing => {}
    }
    if panel.newer_on_disk() {
        out.line(
            column,
            Phrase::SeatChangedOnDisk.text(lang),
            palette::ACCENT,
        );
    }
    if panel.editable() {
        out.list(column);
        out.caps(column);
    }
    out.spent(column);
    if panel.editable() {
        out.footer(column);
    }
}

/// The shown profile's sheet (§12): its name, model, key and effort, and
/// behind Advanced its protocol, address, command, answers and money;
/// Save, Discard and Close at its foot. `None` where nothing is shown.
#[allow(clippy::too_many_arguments)] // settings screen context + kit + scroll state
pub(crate) fn sheet(
    commands: &mut Commands,
    seat: &SeatDesk,
    lang: Lang,
    kit: crate::shellkit::controls::Kit<'_>,
    metrics: Metrics,
    advanced: bool,
    scroll: f32,
) -> Option<Entity> {
    if !DESKTOP {
        return None;
    }
    let fonts = kit.fonts;
    let panel = seat.panel()?;
    let at = panel.selected()?;
    if !panel.editable() {
        return None;
    }
    let name = panel.name(at).unwrap_or_default().to_string();
    let body = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(metrics.gap * 0.8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let faults = panel.faults();
    let mut out = Drawn {
        commands,
        fonts,
        metrics,
        lang,
        panel,
        faults: &faults,
        keys: &seat.keys,
        tabs: Tabs::new(crate::settingsui::keys::PROFILE_SHEET.name, "field"),
    };
    out.basic(body, at);
    // Advanced opens by itself where something in it is wrong or has the
    // caret: a fault is shown where it is.
    let inside =
        |spot: &Spot| matches!(spot, Spot::Profile(p, slot) if *p == at && ADVANCED.contains(slot));
    let open = advanced
        || out.faults.iter().any(|f| inside(&f.spot))
        || out.panel.focus().as_ref().is_some_and(inside);
    let toggle = chip(
        out.commands,
        out.fonts,
        out.metrics,
        Phrase::ShellAdvanced.text(lang),
        Press::Settings(SettingsPress::ProfileAdvanced),
        open,
    );
    let chevron = out
        .commands
        .spawn((
            Text::new(
                if open {
                    crate::hud::glyph::CHEVRON_UP
                } else {
                    crate::hud::glyph::CHEVRON_DOWN
                }
                .to_string(),
            ),
            crate::hud::icon_tf(out.fonts, out.metrics.small * 0.85),
            TextColor(if open {
                palette::DOCK_INK
            } else {
                palette::MUTED
            }),
            Pickable::IGNORE,
        ))
        .id();
    out.commands.entity(toggle).add_child(chevron);
    out.tab(toggle);
    out.commands.entity(body).add_child(toggle);
    if open {
        out.advanced(body, at);
    }
    out.tabs = Tabs::new(crate::settingsui::keys::PROFILE_SHEET.name, "foot");
    let foot_items = out.sheet_foot_items();

    let surface = crate::shellkit::surfaces::sheet_box_headed_listed(
        commands,
        kit,
        crate::shellkit::surfaces::SheetWidth::Medium,
        crate::shellkit::surfaces::SheetHeader::new(&name)
            .icon('\u{f544}')
            .close(Press::Settings(SettingsPress::CloseProfile)),
        &[body],
        &foot_items,
        (
            ScrollPosition(Vec2::new(0.0, scroll)),
            crate::lobby::Scrollable(crate::lobby::List::ProfileSheet),
            crate::shellkit::role::Role::Scroll,
            Pickable::default(),
        ),
    );
    commands
        .entity(surface)
        .insert(Press::Shared(crate::lobby::SharedPress::PickerNothing));
    Some(crate::shellkit::surfaces::sheet(commands, surface))
}

/// The fields behind a sheet's Advanced.
const ADVANCED: [Slot; 11] = [
    Slot::Provider,
    Slot::Answer,
    Slot::MaxTokens,
    Slot::ThinkSecs,
    Slot::PriceIn,
    Slot::PriceOut,
    Slot::GameUsd,
    Slot::GameTokens,
    Slot::GameCalls,
    Slot::BaseUrl,
    Slot::Command,
];

/// Where the panel's controls stand in the kit's tab order: items of one
/// composite stop, numbered in the order they are drawn.
struct Tabs {
    table: &'static str,
    id: &'static str,
    next: u8,
}

impl Tabs {
    const fn new(table: &'static str, id: &'static str) -> Self {
        Self { table, id, next: 0 }
    }

    fn take(&mut self) -> Stop {
        let stop = Stop::item(self.table, self.id, self.next);
        self.next = self.next.saturating_add(1);
        stop
    }
}

/// What one drawing of the panel draws with.
struct Drawn<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    fonts: &'a UiFonts,
    metrics: Metrics,
    lang: Lang,
    panel: &'a SeatPanel,
    faults: &'a [PanelFault],
    keys: &'a KeyDesk,
    tabs: Tabs,
}

impl Drawn<'_, '_, '_> {
    /// Gives `control` the next stop.
    fn tab(&mut self, control: Entity) {
        let stop = self.tabs.take();
        self.commands.entity(control).insert(stop);
    }

    /// A line of text in `ink`, under `parent`.
    fn line(&mut self, parent: Entity, words: &str, ink: Color) -> Entity {
        let id = self
            .commands
            .spawn((
                Text::new(words),
                tf(self.fonts, self.metrics.small),
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        self.commands.entity(parent).add_child(id);
        id
    }

    /// A section's caption, as the keymap's groups are captioned.
    fn caption(&mut self, parent: Entity, words: &str) {
        self.line(parent, words, palette::ACCENT);
    }

    /// A wrapping row of cells.
    fn cells(&mut self, parent: Entity) -> Entity {
        let id = self
            .commands
            .spawn((
                Node {
                    width: percent(100),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(self.metrics.gap),
                    row_gap: px(self.metrics.gap * 0.6),
                    align_items: AlignItems::FlexStart,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        self.commands.entity(parent).add_child(id);
        id
    }

    /// A cell of a row of cells: wide enough for a model id, and the whole
    /// width on a phone.
    fn cell(&mut self, parent: Entity) -> Entity {
        let phone = self.metrics.frame == crate::lobby::Frame::Compact;
        let id = self
            .commands
            .spawn((
                Node {
                    width: if phone { percent(100) } else { px(300) },
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        self.commands.entity(parent).add_child(id);
        id
    }

    /// Every fault shown at `spot`, in the fault's own ink, under `parent`.
    fn faults_at(&mut self, parent: Entity, spot: Spot) {
        let said: Vec<String> = self
            .faults
            .iter()
            .filter(|fault| fault.spot == spot)
            .map(|fault| self.panel.say(fault, self.lang))
            .collect();
        for words in said {
            self.line(parent, &words, palette::DANGER);
        }
    }

    /// The box at `spot`, its caption, what an empty one means, and every
    /// fault beside it.
    fn field(&mut self, parent: Entity, spot: Spot, label: &str) -> Entity {
        let cell = self.cell(parent);
        let Some(buffer) = self.panel.buffer(spot) else {
            return cell;
        };
        let hint = self.panel.hint(spot, self.lang);
        let look = FieldLook {
            buffer,
            focused: self.panel.focus() == Some(spot),
            mask: None,
            press: Press::Settings(SettingsPress::Seat(Act::Focus(spot))),
            tail: None,
            lead: None,
            hint: hint.as_deref(),
        };
        let stops = crate::lobby::FieldStops {
            field: self.tabs.take(),
            typed: None,
            eye: None,
        };
        let boxed = crate::lobby::text_field_with(
            self.commands,
            self.fonts,
            self.metrics,
            label,
            &look,
            Some(stops),
        );
        self.commands.entity(cell).add_child(boxed);
        self.faults_at(cell, spot);
        cell
    }

    /// A caption over a row of chips, one of them lit.
    fn choice(&mut self, parent: Entity, label: &str, chips: &[(&str, Press, bool)]) -> Entity {
        let cell = self.cell(parent);
        let caption = self
            .commands
            .spawn((
                Text::new(label),
                tf(self.fonts, self.metrics.small * 0.8),
                TextColor(palette::MUTED),
                Pickable::IGNORE,
            ))
            .id();
        let line = row(self.commands, self.metrics, true);
        self.commands
            .entity(line)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_wrap = FlexWrap::Wrap);
        for (words, press, on) in chips {
            let chip = chip(self.commands, self.fonts, self.metrics, words, *press, *on);
            self.tab(chip);
            self.commands.entity(line).add_child(chip);
        }
        self.commands.entity(cell).add_children(&[caption, line]);
        cell
    }

    /// The profiles, one row each (name, protocol, model; pressed, its
    /// sheet), with Make default, Duplicate and Remove beside it; then Add
    /// and the ready-made adapters.
    fn list(&mut self, parent: Entity) {
        let lang = self.lang;
        for at in 0..self.panel.len() {
            self.profile_row(parent, at);
        }
        let line = row(self.commands, self.metrics, true);
        self.commands.entity(parent).add_child(line);
        let add = button(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatAdd.text(lang),
            Press::Settings(SettingsPress::Seat(Act::Add)),
            palette::PANEL_LIT,
            true,
        );
        self.tab(add);
        self.commands.entity(line).add_child(add);
        let presets: Vec<(&str, Press, bool)> = Preset::ALL
            .iter()
            .map(|preset| {
                (
                    preset_label(*preset, lang),
                    Press::Settings(SettingsPress::Seat(Act::AddPreset(*preset))),
                    false,
                )
            })
            .collect();
        // A row of its own across the panel, not a cell of a form's row.
        let row_of_presets = self.choice(parent, Phrase::SeatPresets.text(lang), &presets);
        self.commands
            .entity(row_of_presets)
            .entry::<Node>()
            .and_modify(|mut node| node.width = percent(100));
        if self.panel.is_empty() && matches!(self.panel.disk(), Disk::Read(_)) {
            self.line(parent, Phrase::SeatNoProfiles.text(lang), palette::MUTED);
        } else if !self.panel.is_empty() {
            let words = if self.panel.default().is_some() {
                Phrase::SeatDefaultAbout
            } else {
                Phrase::SeatDefaultNone
            };
            self.line(parent, words.text(lang), palette::MUTED);
        }
        self.faults_at(parent, Spot::Default);
    }

    /// One profile in the list: its name, protocol and model (pressed, its
    /// sheet), Make default, Duplicate, Remove.
    fn profile_row(&mut self, parent: Entity, at: usize) {
        let lang = self.lang;
        let line = row(self.commands, self.metrics, true);
        self.commands.entity(parent).add_child(line);
        let name = self.panel.name(at).unwrap_or_default();
        let summary = self.panel.profile_summary(at);
        let protocol = protocol_label(self.panel.provider(at).unwrap_or(Provider::Anthropic));
        let is_default = self.panel.default() == Some(at);
        let named = if is_default {
            Phrase::SeatChipDefault.fill(lang, &[name])
        } else {
            name.to_string()
        };
        let open = button(
            self.commands,
            self.fonts,
            self.metrics,
            &format!("{named} \u{b7} {protocol} \u{b7} {summary}"),
            Press::Settings(SettingsPress::OpenProfile(at)),
            palette::PANEL_LIT,
            true,
        );
        // A profile with something wrong in it says so from the list,
        // so a fault in a profile not shown is not a Save that is dead
        // for no reason on screen.
        if self
            .faults
            .iter()
            .any(|fault| matches!(fault.spot, Spot::Profile(p, _) if p == at))
        {
            self.commands
                .entity(open)
                .insert(BorderColor::all(palette::DANGER));
        }
        self.tab(open);
        let default = chip(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatDefault.text(lang),
            Press::Settings(SettingsPress::Seat(Act::Default(at))),
            is_default,
        );
        self.tab(default);
        let copy = button(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatDuplicate.text(lang),
            Press::Settings(SettingsPress::Seat(Act::Duplicate(at))),
            palette::PANEL_LIT,
            true,
        );
        self.tab(copy);
        let remove = button(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatRemove.text(lang),
            Press::Settings(SettingsPress::Seat(Act::Remove(at))),
            palette::DANGER,
            true,
        );
        self.tab(remove);
        self.commands
            .entity(line)
            .add_children(&[open, default, copy, remove]);
    }

    /// The sheet's first fields: the name, the model (with CLI tool chips,
    /// priced suggestions, and discovered model chips), the key's variable
    /// and its sealed box, and the thinking effort (with clickable effort chips).
    #[allow(clippy::too_many_lines)] // one profile editor form laid out top-to-bottom
    fn basic(&mut self, parent: Entity, at: usize) {
        let lang = self.lang;
        let spot = |slot| Spot::Profile(at, slot);
        let first = self.cells(parent);
        self.field(first, spot(Slot::Name), Phrase::SeatName.text(lang));
        let cell = self.field(first, spot(Slot::Model), Phrase::SeatModel.text(lang));
        let chosen = self
            .panel
            .buffer(spot(Slot::Model))
            .map(|b| b.text().trim().to_string());
        if let Some(resolved) = self.panel.resolved_model(at)
            && resolved.label != resolved.id
        {
            self.line(cell, &resolved.caption(), palette::ACCENT);
        }
        if self.panel.provider(at) == Some(Provider::Cli) {
            let active_tool = self.panel.cli_tool(at);
            let tool_line = row(self.commands, self.metrics, true);
            self.commands
                .entity(tool_line)
                .entry::<Node>()
                .and_modify(|mut node| node.flex_wrap = FlexWrap::Wrap);
            self.commands.entity(cell).add_child(tool_line);
            for tool in baylee_client_core::llmseat::CliTool::ALL {
                let id = chip(
                    self.commands,
                    self.fonts,
                    self.metrics,
                    baylee_client_core::llmseat::models::tool_label(tool),
                    Press::Settings(SettingsPress::Seat(Act::PickCliTool(at, tool))),
                    active_tool == Some(tool),
                );
                self.tab(id);
                self.commands.entity(tool_line).add_child(id);
            }
        }
        let offered = self.panel.suggestions(at);
        if offered.is_empty() {
            let models = self.panel.offered_models(at);
            if !models.is_empty() {
                let line = row(self.commands, self.metrics, true);
                self.commands
                    .entity(line)
                    .entry::<Node>()
                    .and_modify(|mut node| node.flex_wrap = FlexWrap::Wrap);
                self.commands.entity(cell).add_child(line);
                for (index, model) in models.iter().enumerate().take(16) {
                    let words = model.caption();
                    let id = chip(
                        self.commands,
                        self.fonts,
                        self.metrics,
                        &words,
                        Press::Settings(SettingsPress::Seat(Act::PickModel(at, index))),
                        chosen.as_deref() == Some(model.id.as_str()),
                    );
                    self.tab(id);
                    self.commands.entity(line).add_child(id);
                }
            }
        } else {
            let line = row(self.commands, self.metrics, true);
            self.commands
                .entity(line)
                .entry::<Node>()
                .and_modify(|mut node| node.flex_wrap = FlexWrap::Wrap);
            self.commands.entity(cell).add_child(line);
            for (index, name, price) in offered {
                let words = SeatPanel::suggestion(name, price, lang);
                let id = chip(
                    self.commands,
                    self.fonts,
                    self.metrics,
                    &words,
                    Press::Settings(SettingsPress::Seat(Act::Suggest(at, index))),
                    chosen.as_deref() == Some(name),
                );
                self.tab(id);
                self.commands.entity(line).add_child(id);
            }
            self.line(cell, Phrase::SeatPricedAbout.text(lang), palette::MUTED);
        }
        if let Some(note) = self.panel.model_note(at, lang) {
            self.line(cell, &note, palette::MUTED);
        }
        let reach = self.cells(parent);
        if self.panel.shows(spot(Slot::KeyEnv)) {
            let key = self.field(reach, spot(Slot::KeyEnv), Phrase::SeatKeyEnv.text(lang));
            if let Some((words, set)) = self.panel.key_line(at, &is_set, lang) {
                self.line(key, &words, if set { palette::INK } else { palette::MUTED });
            }
            self.key_box(reach, at);
        }
        let play = self.cells(parent);
        let effort_cell = self.field(play, spot(Slot::Effort), Slot::Effort.label().text(lang));
        if let Some(resolved) = self.panel.resolved_model(at)
            && !resolved.efforts.is_empty()
        {
            let chosen_effort = self
                .panel
                .buffer(spot(Slot::Effort))
                .map_or_default(|b| b.text().trim().to_string());
            let line = row(self.commands, self.metrics, true);
            self.commands
                .entity(line)
                .entry::<Node>()
                .and_modify(|mut node| node.flex_wrap = FlexWrap::Wrap);
            self.commands.entity(effort_cell).add_child(line);
            let default_label = resolved.default_effort.map_or_else(
                || Phrase::RoomLlmEffortOwn.text(lang).to_string(),
                |def| format!("{} ({def})", Phrase::RoomLlmEffortOwn.text(lang)),
            );
            let def_chip = chip(
                self.commands,
                self.fonts,
                self.metrics,
                &default_label,
                Press::Settings(SettingsPress::Seat(Act::PickEffort(at, None))),
                chosen_effort.is_empty(),
            );
            self.tab(def_chip);
            self.commands.entity(line).add_child(def_chip);
            for &effort in resolved.efforts {
                let id = chip(
                    self.commands,
                    self.fonts,
                    self.metrics,
                    effort,
                    Press::Settings(SettingsPress::Seat(Act::PickEffort(at, Some(effort)))),
                    chosen_effort == effort,
                );
                self.tab(id);
                self.commands.entity(line).add_child(id);
            }
        }
    }

    /// Behind Advanced: the protocol, how it answers, the reply's limits,
    /// the money, and where the API or the program is.
    fn advanced(&mut self, parent: Entity, at: usize) {
        let lang = self.lang;
        let spot = |slot| Spot::Profile(at, slot);
        let provider = self.panel.provider(at).unwrap_or(Provider::Anthropic);
        let first = self.cells(parent);
        let protocols = [Provider::Anthropic, Provider::OpenAi, Provider::Cli].map(|p| {
            (
                protocol_label(p),
                Press::Settings(SettingsPress::Seat(Act::Provider(at, p))),
                provider == p,
            )
        });
        self.choice(first, Phrase::SeatProvider.text(lang), &protocols);
        let answer = self.panel.answer(at);
        let answers = [
            (Phrase::SeatAnswerBuild, None),
            (Phrase::SeatAnswerTools, Some(AnswerMode::Tools)),
            (Phrase::SeatAnswerJson, Some(AnswerMode::Json)),
            (Phrase::SeatAnswerJsonSchema, Some(AnswerMode::JsonSchema)),
        ]
        .map(|(words, mode)| {
            (
                words.text(lang),
                Press::Settings(SettingsPress::Seat(Act::Answer(at, mode))),
                answer == mode,
            )
        });
        self.choice(first, Phrase::SeatAnswer.text(lang), &answers);
        self.faults_at(first, spot(Slot::Answer));
        if provider == Provider::OpenAi || self.panel.session_api(at) {
            let sessions = self.cells(parent);
            let choices = [
                (Phrase::SeatSessionOff, false),
                (Phrase::SeatSessionOn, true),
            ]
            .map(|(label, enabled)| {
                (
                    label.text(lang),
                    Press::Settings(SettingsPress::Seat(Act::SessionApi(at, enabled))),
                    self.panel.session_api(at) == enabled,
                )
            });
            self.choice(sessions, Phrase::SeatSessionApi.text(lang), &choices);
            self.line(
                parent,
                Phrase::SeatSessionApiAbout.text(lang),
                palette::MUTED,
            );
            self.faults_at(sessions, spot(Slot::SessionApi));
        }
        let reach = self.cells(parent);
        for slot in [Slot::BaseUrl, Slot::Command] {
            if self.panel.shows(spot(slot)) {
                self.field(reach, spot(slot), slot.label().text(lang));
            }
        }
        let play = self.cells(parent);
        for slot in [Slot::MaxTokens, Slot::ThinkSecs] {
            self.field(play, spot(slot), slot.label().text(lang));
        }
        let money = self.cells(parent);
        for slot in [
            Slot::PriceIn,
            Slot::PriceOut,
            Slot::GameUsd,
            Slot::GameTokens,
            Slot::GameCalls,
        ] {
            if self.panel.shows(spot(slot)) {
                self.field(money, spot(slot), slot.label().text(lang));
            }
        }
        let price = self.panel.price_note(at, lang);
        self.line(parent, &price, palette::MUTED);
        if let Some(warning) = self.panel.warning(at, lang) {
            self.line(parent, &warning, palette::ACCENT);
        }
    }

    /// The key box of the profile at `at`: what the store keeps for its
    /// entry (never the key), a masked box to type one into, and Keep and
    /// Forget. Unavailable, with the reason, where this machine has no
    /// store the bridge can open; the variable keeps working everywhere.
    #[allow(clippy::too_many_lines)]
    fn key_box(&mut self, parent: Entity, at: usize) {
        let lang = self.lang;
        let cell = self.cell(parent);
        let Some(entry) = self.panel.key_entry(at, &env_var) else {
            self.line(cell, Phrase::SeatKeyNoEntry.text(lang), palette::MUTED);
            return;
        };
        let state = self.keys.state(&entry).cloned();
        let busy = self.keys.busy(&entry);
        let said = self.keys.said(&entry).map(str::to_string);
        let host = entry.host().to_string();
        let status = match (&state, busy) {
            (_, true) => Some((Phrase::SeatKeyAsking.text(lang).to_string(), palette::MUTED)),
            (None, false) if said.is_none() => {
                Some((Phrase::SeatKeyAsking.text(lang).to_string(), palette::MUTED))
            }
            (None, false) => None,
            (Some(KeyState::Set), false) => {
                Some((Phrase::SeatKeyKept.fill(lang, &[&host]), palette::INK))
            }
            (Some(KeyState::Absent), false) => {
                Some((Phrase::SeatKeyNoneKept.fill(lang, &[&host]), palette::MUTED))
            }
            (Some(KeyState::Unavailable(why)), false) => {
                let words = Phrase::SeatKeyStoreUnavailable.fill(lang, &[why.as_str()]);
                self.line(cell, &words, palette::MUTED);
                return;
            }
        };
        let typing = self.keys.typing().filter(|(e, _)| **e == entry);
        let blank = baylee_client_core::textbuf::TextBuffer::default();
        let look = FieldLook {
            buffer: typing.map_or(&blank, |(_, buffer)| buffer),
            focused: typing.is_some(),
            mask: Some(crate::lobby::Masked::sealed()),
            press: Press::Settings(SettingsPress::SeatKey(KeyPress::Focus(at))),
            tail: None,
            lead: None,
            hint: Some(if matches!(state, Some(KeyState::Set)) {
                Phrase::SeatKeyReplaceHint.text(lang)
            } else {
                Phrase::SeatKeyHint.text(lang)
            }),
        };
        let stops = crate::lobby::FieldStops {
            field: self.tabs.take(),
            typed: None,
            eye: None,
        };
        let boxed = crate::lobby::text_field_with(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatKeyBox.text(lang),
            &look,
            Some(stops),
        );
        self.commands.entity(cell).add_child(boxed);
        let doors = row(self.commands, self.metrics, true);
        self.commands.entity(cell).add_child(doors);
        let can_keep = typing.is_some_and(|(_, b)| !b.is_empty()) && !busy;
        let keep = button(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatKeyKeep.text(lang),
            Press::Settings(SettingsPress::SeatKey(KeyPress::Submit)),
            palette::ACCENT,
            can_keep,
        );
        if !can_keep {
            let reason = if busy {
                Phrase::SeatKeyAsking.text(lang)
            } else {
                Phrase::SeatKeyHint.text(lang)
            };
            self.commands
                .entity(keep)
                .insert(crate::lobby::HoverHint(reason.to_string()));
        }
        let can_forget = matches!(state, Some(KeyState::Set)) && !busy;
        let forget = button(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatKeyForget.text(lang),
            Press::Settings(SettingsPress::SeatKey(KeyPress::Delete(at))),
            palette::DANGER,
            can_forget,
        );
        if !can_forget {
            let reason = if busy {
                Phrase::SeatKeyAsking.text(lang).to_string()
            } else if state.is_none()
                && let Some(why) = &said
            {
                why.clone()
            } else {
                Phrase::SeatKeyNoneKept.fill(lang, &[&host])
            };
            self.commands
                .entity(forget)
                .insert(crate::lobby::HoverHint(reason));
        }
        self.tab(keep);
        self.tab(forget);
        self.commands.entity(doors).add_children(&[keep, forget]);
        if let Some((words, ink)) = status {
            self.line(cell, &words, ink);
        }
        if let Some(why) = said {
            self.line(cell, &why, palette::DANGER);
        }
    }

    /// The caps across games (arranged in a balanced 2×2 grid on desktop).
    fn caps(&mut self, parent: Entity) {
        let lang = self.lang;
        let phone = self.metrics.frame == crate::lobby::Frame::Compact;
        self.caption(parent, Phrase::SeatCaps.text(lang));
        self.line(parent, Phrase::SeatCapsAbout.text(lang), palette::MUTED);
        let cells = self.cells(parent);
        for cap in CapField::ALL {
            let label = baylee_client_core::llmseat::panel::cap_label(cap).text(lang);
            let cell = self.field(cells, Spot::Cap(cap), label);
            if !phone {
                self.commands
                    .entity(cell)
                    .entry::<Node>()
                    .and_modify(|mut n| {
                        n.width = Val::Auto;
                        n.flex_basis = percent(46);
                        n.min_width = px(220);
                    });
            }
        }
    }

    /// What the book says was spent, and in which zone the days are
    /// counted.
    fn spent(&mut self, parent: Entity) {
        let lines = self.panel.spent_lines(self.lang);
        if lines.is_empty() {
            return;
        }
        self.caption(parent, Phrase::SeatSpent.text(self.lang));
        let unreadable = matches!(self.panel.spent(), Some(Err(_)));
        for words in lines {
            let ink = if unreadable {
                palette::DANGER
            } else {
                palette::INK
            };
            self.line(parent, &words, ink);
        }
    }

    /// Save, Discard and Close items for a sheet's symmetric footer.
    fn sheet_foot_items(&mut self) -> Vec<Entity> {
        let mut items = Vec::with_capacity(4);
        if let Some((words, ink)) = self.save_status() {
            let status = self
                .commands
                .spawn((
                    Text::new(words),
                    tf(self.fonts, self.metrics.small),
                    TextColor(ink),
                    Pickable::IGNORE,
                ))
                .id();
            items.push(status);
        }
        let (save, revert) = self.spawn_save_pair();
        let close = button(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SheetClose.text(self.lang),
            Press::Settings(SettingsPress::CloseProfile),
            palette::PANEL_LIT,
            true,
        );
        self.tab(close);
        for btn in [save, revert, close] {
            self.commands
                .entity(btn)
                .insert(crate::shellkit::role::Role::Button);
        }
        items.extend([save, revert, close]);
        items
    }

    /// Save, Discard, and how the last save went or why none can be made.
    fn footer(&mut self, parent: Entity) {
        self.faults_at(parent, Spot::File);
        let line = row(self.commands, self.metrics, true);
        self.commands.entity(parent).add_child(line);
        self.save_buttons(line);
    }

    fn spawn_save_pair(&mut self) -> (Entity, Entity) {
        let lang = self.lang;
        let can_save = self.panel.to_save().is_some();
        let save = button(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatSave.text(lang),
            Press::Settings(SettingsPress::Seat(Act::Save)),
            palette::ACCENT,
            can_save,
        );
        if !can_save {
            let why = if self.faults.is_empty() {
                Phrase::SeatSavedNote.text(lang)
            } else {
                Phrase::SeatFixFirst.text(lang)
            };
            self.commands
                .entity(save)
                .insert(crate::lobby::HoverHint(why.to_string()));
        }
        let can_revert = self.panel.changed() || self.panel.newer_on_disk();
        let revert = button(
            self.commands,
            self.fonts,
            self.metrics,
            Phrase::SeatRevert.text(lang),
            Press::Settings(SettingsPress::Seat(Act::Revert)),
            palette::PANEL_LIT,
            can_revert,
        );
        if !can_revert {
            self.commands.entity(revert).insert(crate::lobby::HoverHint(
                Phrase::SeatSavedNote.text(lang).to_string(),
            ));
        }
        self.tab(save);
        self.tab(revert);
        (save, revert)
    }

    fn save_status(&self) -> Option<(String, Color)> {
        let lang = self.lang;
        match self.panel.last_save() {
            Some(Saved::Written) => {
                Some((Phrase::SeatSavedNote.text(lang).to_string(), palette::MUTED))
            }
            Some(Saved::Failed(why)) => Some((
                Phrase::SeatNotSaved.fill(lang, &[why.as_str()]),
                palette::DANGER,
            )),
            None if self.panel.changed() && !self.faults.is_empty() => {
                Some((Phrase::SeatFixFirst.text(lang).to_string(), palette::DANGER))
            }
            None if self.panel.changed() => {
                Some((Phrase::SeatUnsaved.text(lang).to_string(), palette::MUTED))
            }
            None => None,
        }
    }

    /// Save and Discard into `line`, and the save's state after them.
    fn save_buttons(&mut self, line: Entity) {
        let (save, revert) = self.spawn_save_pair();
        self.commands.entity(line).add_children(&[save, revert]);
        if let Some((words, ink)) = self.save_status() {
            self.line(line, &words, ink);
        }
    }
}
