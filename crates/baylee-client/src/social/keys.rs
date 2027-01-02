//! The chat's keys (the beta.8 social design §12.1, the chat window design
//! §4.2): the doors at the table (`/`, `R`, `Ctrl`/`Cmd`+`Enter`), and,
//! while the composer (or one of the chat's boxes) has the caret, every key
//! but the F-keys. From the composer `Alt`+`↑` leads to the chat's own
//! buttons and the older tables, which the shell's cursor walks
//! ([`window::stops`]).
//!
//! Who else may hold the keys asks [`super::ChatUi::holds_keyboard`]: the
//! table's `KeyClaims`, the shell's `KitHolds`, its walker and its stack.

use baylee_client_core::lobby::FieldKind;
use baylee_client_core::prefs::Action;
use baylee_client_core::social::{
    ChatPhrase, ChatTab, ChatView, ComposerKey, ComposerOutcome, Intent,
};
use baylee_client_core::textbuf::{Dir, Step, TextBuffer};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::window::{self, ChatPress, ChatSurface, Older, OlderPress, older};
use super::{ChatUi, Entry, Field, OsEntropy, SocialHost, now_ms};
use crate::softkeys::{Place, SoftKeyboard};
use crate::{Duel, DuelPhase};

/// A clipboard read under way for a paste.
#[derive(Resource, Default)]
pub(crate) struct Paste(Option<bevy::clipboard::ClipboardRead>);

/// The longest text of a box that is not the composer.
const SMALL_BOX: usize = 64;

/// Installs the keys.
pub(crate) fn install(app: &mut App) {
    app.add_message::<KeyboardInput>()
        .init_resource::<Paste>()
        .add_systems(PreUpdate, unswallow.after(bevy::input::InputSystems))
        .add_systems(
            Update,
            (
                doors_by_key
                    .before(crate::outside::TellTheTable)
                    .before(crate::input::keyboard)
                    .run_if(profile_allows_keys),
                super::attach::cards::feed,
                typing
                    .before(crate::outside::TellTheTable)
                    .before(crate::input::keyboard)
                    .run_if(profile_allows_keys),
                has_the_caret.run_if(profile_allows_keys),
                walking
                    .before(crate::outside::TellTheTable)
                    .before(crate::input::keyboard)
                    .run_if(profile_allows_keys),
                let_go_on_a_press_elsewhere,
                link_a_right_pressed_card,
                age_the_hint,
                copy_out,
            )
                .chain(),
        );
}

fn profile_allows_keys(profile: Option<Res<crate::lobby::ranked_profile::Page>>) -> bool {
    profile.is_none_or(|p| !p.holds_keys())
}

/// The frame after the composer let go, the keys are the table's again.
fn unswallow(mut ui: ResMut<ChatUi>) {
    if ui.swallow {
        ui.swallow = false;
    }
}

/// `/`, `R` and `Ctrl`/`Cmd`+`Enter` at the table open the composer
/// (state 3) with `/`, `/r <last> ` or nothing typed, when nothing else
/// holds the keys (§4.2).
#[allow(clippy::too_many_arguments)] // a Bevy system: what may hold the keys
fn doors_by_key(
    codes: Res<ButtonInput<KeyCode>>,
    mut typed: MessageReader<KeyboardInput>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    duel: Option<ResMut<Duel>>,
    phase: Option<Res<State<DuelPhase>>>,
    desk: Option<Res<crate::report::ReportDesk>>,
    questions: Option<Res<crate::log_assistant::dialog::Held>>,
    lobby: Option<Res<crate::LobbyState>>,
) {
    if questions.is_some_and(|held| held.0) {
        typed.clear();
        return;
    }
    // What a tab shows is asked in a small window of its own, which goes first.
    if ui.filters.is_some() && ui.sheet.is_none() && codes.just_pressed(KeyCode::Escape) {
        ui.filters = None;
        ui.swallow = true;
        return;
    }
    if ui.typing || ui.sheet == Some(super::sheet::Sheet::Media) || !host.active() {
        return;
    }
    let at_table = phase.is_some_and(|p| *p.get() != DuelPhase::Closed);
    let Some(mut duel) = duel.filter(|_| at_table) else {
        return;
    };
    // The settings over the table (`lobby::table_settings`) have every key:
    // an `R` typed into their search is a letter, not a reply.
    if desk.is_some_and(|d| d.holds_keyboard())
        || lobby.is_some_and(|l| l.sheet_over_table())
        || duel.browser.is_typing()
        || duel.arrangement_menu.is_some()
        || duel.ending().is_some()
    {
        return;
    }
    // `Esc` shuts the window over the table before the game hears it.
    if ui.open && ui.sheet.is_none() && !ui.walking && codes.just_pressed(KeyCode::Escape) {
        window::shut(&mut host, &mut ui);
        ui.swallow = true;
        return;
    }
    let slash = typed.read().any(|k| {
        k.state.is_pressed() && matches!(&k.logical_key, Key::Character(c) if c.as_str() == "/")
    });
    let binds = prefs
        .as_deref()
        .map(|p| crate::keys::Binds::new(&codes, p.keymap()));
    let reply = binds
        .as_ref()
        .is_some_and(|b| b.just_pressed(Action::ChatReply));
    let open = binds
        .as_ref()
        .is_some_and(|b| b.just_pressed(Action::ChatOpen));
    let prefix = if slash {
        "/"
    } else if reply {
        "/r"
    } else if open {
        ""
    } else {
        return;
    };
    let ui = &mut *ui;
    ui.close_older();
    if ui.open && ui.tab() != ChatTab::Log {
        duel.log_open = false;
        duel.ai_log_open = false;
    } else {
        window::open_on_chat(&mut host, ui, Some(&mut duel));
    }
    if let Some(machine) = host.machine.as_mut() {
        machine.open_composer(prefix);
    }
    ui.typing = true;
    ui.walking = false;
    ui.field = Field::Composer;
    // The key that opened the box is not a key for the table.
    ui.swallow = true;
}

/// Android tells of a real keyboard's key by the sign it makes, and so of Enter
/// and Tab by a line break and a tab.
fn named(mut key: KeyboardInput) -> KeyboardInput {
    if let Key::Character(sign) = &key.logical_key {
        key.logical_key = match sign.as_str() {
            "\n" | "\r" => Key::Enter,
            "\t" => Key::Tab,
            _ => return key,
        };
    }
    key
}

/// What a key is to a text box: the composer's own keys.
fn composer_key(key: &Key, command: bool, shift: bool, alt: bool) -> Option<ComposerKey> {
    Some(match key {
        Key::Enter if shift => ComposerKey::ShiftEnter,
        Key::Enter => ComposerKey::Enter,
        Key::Escape => ComposerKey::Esc,
        Key::ArrowUp => ComposerKey::Up,
        Key::ArrowDown => ComposerKey::Down,
        Key::Tab if shift => ComposerKey::ShiftTab,
        Key::Tab => ComposerKey::Tab,
        Key::PageUp => ComposerKey::PageUp,
        Key::PageDown => ComposerKey::PageDown,
        Key::Home => ComposerKey::Home,
        Key::End => ComposerKey::End,
        Key::ArrowLeft if alt => ComposerKey::WordLeft,
        Key::ArrowRight if alt => ComposerKey::WordRight,
        Key::ArrowLeft => ComposerKey::Left,
        Key::ArrowRight => ComposerKey::Right,
        Key::Backspace if command || alt => ComposerKey::WordBackspace,
        Key::Backspace => ComposerKey::Backspace,
        Key::Delete => ComposerKey::Delete,
        Key::Character(c) if command && c.eq_ignore_ascii_case("a") => ComposerKey::SelectAll,
        Key::Character(c) if command && c.eq_ignore_ascii_case("c") => ComposerKey::Copy,
        Key::Character(c) if command && c.eq_ignore_ascii_case("x") => ComposerKey::Cut,
        Key::Character(c) if alt && c.len() == 1 && c.chars().all(|ch| ch.is_ascii_digit()) => {
            ComposerKey::AltDigit(c.parse().unwrap_or(0))
        }
        _ => return None,
    })
}

/// Every key while one of the chat's boxes has the caret.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // a Bevy system: the keys and where they go
fn typing(
    codes: Res<ButtonInput<KeyCode>>,
    mut typed: MessageReader<KeyboardInput>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut duel: Option<ResMut<Duel>>,
    mut paste: ResMut<Paste>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    phase: Option<Res<State<DuelPhase>>>,
    questions: Option<Res<crate::log_assistant::dialog::Held>>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
) {
    if questions.is_some_and(|held| held.0) {
        typed.clear();
        return;
    }
    let ui = &mut *ui;
    // A paste the clipboard answered.
    if let Some(result) = paste
        .0
        .as_mut()
        .and_then(bevy::clipboard::ClipboardRead::poll_result)
    {
        paste.0 = None;
        if ui.sheet == Some(super::sheet::Sheet::Media) {
            if let Ok(text) = result {
                host.files
                    .type_in(|buffer| buffer.replace_selection(&one_line(&text)));
            }
        } else if let Ok(text) = result
            && !text.is_empty()
        {
            paste_into(&mut host, ui, &text);
        } else if ui.field == Field::Composer && ui.typing && ui.shown() && ui.sheet.is_none() {
            super::media::paste(&mut host, ui);
        }
    }
    if ui.sheet == Some(super::sheet::Sheet::Media) {
        let command = crate::shellkit::keys::command_held(&codes);
        let shift = codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        for key in typed.read().filter(|key| key.state.is_pressed()) {
            if command && key.key_code == KeyCode::KeyV {
                if let Some(clipboard) = clipboard.as_deref_mut() {
                    paste.0 = Some(clipboard.fetch_text());
                }
            } else if command || !host.files.steer(&key.logical_key, shift) {
                host.files
                    .type_in(|buffer| edit(buffer, key, command, shift, 512));
            }
        }
        return;
    }
    // Keys that arrived while the box did not have the caret, on the frame
    // it took it (the key that opened it), or while a modal sheet stands over
    // the chat, are not the box's.
    if !ui.typing || !host.active() || ui.swallow || ui.sheet.is_some() {
        typed.clear();
        return;
    }
    let shift = codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let alt = codes.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let command = crate::shellkit::keys::command_held(&codes);
    let at_table = phase.is_some_and(|p| *p.get() != DuelPhase::Closed);
    let events: Vec<KeyboardInput> = typed.read().cloned().map(named).collect();
    for key in events {
        if !key.state.is_pressed() {
            continue;
        }
        // The F-keys are the table's still (F6, F7, F8).
        if matches!(
            key.logical_key,
            Key::F1
                | Key::F2
                | Key::F3
                | Key::F4
                | Key::F5
                | Key::F6
                | Key::F7
                | Key::F8
                | Key::F9
                | Key::F10
                | Key::F11
                | Key::F12
        ) {
            continue;
        }
        if command && matches!(&key.logical_key, Key::Character(c) if c.eq_ignore_ascii_case("v")) {
            if let Some(clipboard) = clipboard.as_deref_mut() {
                paste.0 = Some(clipboard.fetch_text());
            }
            continue;
        }
        if command
            && key.logical_key == Key::Tab
            && ui.shown()
            && matches!(ui.field, Field::History | Field::Composer)
        {
            if let Some(machine) = host.machine() {
                let tabs = window::rail_order(machine, &ui.view, at_table);
                let start = tabs.iter().position(|v| v == &ui.view).map_or(0, |i| i + 1);
                if let Some(view) = tabs
                    .iter()
                    .cycle()
                    .skip(start)
                    .take(tabs.len())
                    .find(|v| **v != ui.view && machine.view_unread(v).0 > 0)
                {
                    window::select(&mut host, ui, view.clone());
                    ui.field = Field::Composer;
                }
            }
            continue;
        }
        if ui.field != Field::Composer {
            other_box(&mut host, ui, &key, command, shift);
            continue;
        }
        if super::attach::key(&mut host, ui, lobby.as_deref(), &key, command, shift) {
            continue;
        }
        if alt && key.logical_key == Key::ArrowUp {
            ui.typing = false;
            ui.walking = true;
            return;
        }
        if key.logical_key == Key::ArrowUp
            && !shift
            && !command
            && let Some(machine) = host.machine.as_mut()
            && machine.composer().text().is_empty()
            && machine.composer().suggestions().is_none()
            && let Some(id) = machine.target_conv(machine.composer().target())
            && let Some(conv) = machine.conversation(&id)
            && let Some(text) = conv.lines.iter().rev().find_map(|line| {
                use baylee_client_core::social::{LineKind, LineState};
                if let LineKind::Message {
                    body, mine: true, ..
                } = &line.kind
                    && line.state == LineState::Failed
                {
                    Some(body.text.clone())
                } else {
                    None
                }
            })
        {
            machine.composer_mut().typed(&text);
            continue;
        }
        if let Some(composer_key) = composer_key(&key.logical_key, command, shift, alt) {
            let Some(machine) = host.machine.as_mut() else {
                return;
            };
            let (outcome, effects) = machine.key(composer_key, now_ms(), &mut OsEntropy);
            host.carry_out(effects);
            match outcome {
                ComposerOutcome::Close => {
                    ui.typing = false;
                    ui.swallow = true;
                    if at_table {
                        window::shut(&mut host, ui);
                        return;
                    }
                }
                ComposerOutcome::SwitchTab(n) => {
                    if let Some(machine) = host.machine() {
                        let tabs = window::rail_order(machine, &ui.view, at_table);
                        if let Some(view) = usize::from(n)
                            .checked_sub(1)
                            .and_then(|i| tabs.get(i).cloned())
                        {
                            window::select(&mut host, ui, view);
                            ui.open = true;
                            if let Some(duel) = duel.as_deref_mut() {
                                duel.log_open = false;
                            }
                        }
                    }
                }
                ComposerOutcome::NextTab(forward) => window::select_next(&mut host, ui, forward),
                ComposerOutcome::Copy(text) => host.copy = Some(text),
                ComposerOutcome::Submit => {
                    // What was sent shows on its own tab: a whisper written
                    // at the table's stands on that person's.
                    ui.follow = true;
                }
                ComposerOutcome::Nothing
                | ComposerOutcome::Changed
                | ComposerOutcome::ScrollHistory(_) => {}
            }
            continue;
        }
        if command || alt && !matches!(&key.logical_key, Key::Character(_)) {
            continue;
        }
        if let Some(text) = key.text.as_ref() {
            let printable: String = text.chars().filter(|c| !c.is_control()).collect();
            if !printable.is_empty()
                && let Some(machine) = host.machine.as_mut()
            {
                machine.composer_mut().typed(&printable);
            }
        }
    }
}

/// Says which of the chat's boxes has the caret, for a keyboard on the screen
/// and an input method ([`SoftKeyboard::serve`]): the one [`typing`] fills.
pub(super) fn has_the_caret(
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    desk: Option<Res<crate::report::ReportDesk>>,
    questions: Option<Res<crate::log_assistant::dialog::Held>>,
    soft: Option<ResMut<SoftKeyboard>>,
) {
    let Some(mut soft) = soft else {
        return;
    };
    if ui.sheet == Some(super::sheet::Sheet::Media) {
        if let Some(buffer) = host.files.typing() {
            soft.serve(Place::ChatEntry, FieldKind::Message, buffer);
        }
        return;
    }
    if !ui.typing
        || !host.active()
        || ui.sheet.is_some()
        || questions.is_some_and(|held| held.0)
        || desk.is_some_and(|desk| desk.holds_keyboard())
    {
        return;
    }
    match ui.field {
        Field::Composer => {
            if let Some(machine) = host.machine() {
                let words = machine.composer().input();
                soft.serve(Place::Chat, FieldKind::Message, words);
            }
        }
        Field::Find => soft.serve(Place::ChatFind, FieldKind::Name, &ui.find),
        Field::Reply => {
            if let Some(reply) = &ui.reply {
                soft.serve(Place::ChatEntry, FieldKind::Message, &reply.words);
            }
        }
        Field::History => {
            if let Some(words) = &ui.history_find {
                soft.serve(Place::ChatHistory, FieldKind::Name, words);
            }
        }
        Field::Entry => {
            if let Some((_, words)) = &ui.entry {
                soft.serve(Place::ChatEntry, FieldKind::Name, words);
            }
        }
    }
}

/// The keys the walker does not know while the cursor walks the chat's own
/// buttons: `Esc` goes back a step at a time and then lets go, `Alt`+`↓` is
/// the way back into the box, and `Delete` on an older table asks and, once
/// more, deletes its chat; on a person's tab it closes that.
#[allow(clippy::too_many_arguments)] // a Bevy system: the cursor and what may stand over the chat
fn walking(
    codes: Res<ButtonInput<KeyCode>>,
    mut typed: MessageReader<KeyboardInput>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    controls: Query<&ChatPress>,
    desk: Option<Res<crate::report::ReportDesk>>,
    questions: Option<Res<crate::log_assistant::dialog::Held>>,
    lobby: Option<Res<crate::LobbyState>>,
) {
    if !ui.walking {
        typed.clear();
        return;
    }
    let ui = &mut *ui;
    if ui.typing
        || ui.vault_open
        || ui.sheet.is_some()
        || !host.active()
        || questions.is_some_and(|held| held.0)
        || desk.is_some_and(|desk| desk.holds_keyboard())
        || lobby.is_some_and(|lobby| lobby.sheet_over_table())
    {
        ui.walking = false;
        typed.clear();
        return;
    }
    let alt = codes.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    for key in typed.read() {
        if !key.state.is_pressed() || key.repeat {
            continue;
        }
        match &key.logical_key {
            Key::Escape if ui.older_armed.is_some() => ui.older_armed = None,
            Key::Escape => match ui.older {
                Some(Older::Table(_)) => older::press(&mut host, ui, OlderPress::List),
                Some(Older::List | Older::Talks) => {
                    older::press(&mut host, ui, OlderPress::Back);
                }
                None => {
                    ui.walking = false;
                    ui.swallow = true;
                }
            },
            Key::ArrowDown if alt => {
                ui.close_older();
                ui.walking = false;
                ui.typing = true;
                ui.field = Field::Composer;
            }
            Key::Delete | Key::Backspace => {
                let row = focus.as_deref().and_then(|at| controls.get(at.get()?).ok());
                match row {
                    Some(ChatPress::Older(OlderPress::Open(game))) => {
                        let what = OlderPress::Delete(Some(game.clone()));
                        older::press(&mut host, ui, what);
                    }
                    Some(ChatPress::Tab(ChatView::With(conv))) if row_is_person(row) => {
                        window::close_view(&mut host, ui, conv.clone());
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

/// Whether a control is a person's tab, which can be closed.
fn row_is_person(row: Option<&ChatPress>) -> bool {
    matches!(row, Some(ChatPress::Tab(view)) if view.is_person())
}

/// A paste lands in the box that has the caret.
fn paste_into(host: &mut SocialHost, ui: &mut ChatUi, text: &str) {
    match ui.field {
        Field::Composer => {
            if let Some(machine) = host.machine.as_mut() {
                let (_, effects) = machine.key(
                    ComposerKey::Paste(text.to_string()),
                    now_ms(),
                    &mut OsEntropy,
                );
                host.carry_out(effects);
            }
        }
        Field::Find => ui.find.replace_selection(&one_line(text)),
        Field::Reply => {
            if let Some(reply) = &mut ui.reply {
                reply.words.replace_selection(&one_line(text));
            }
        }
        Field::History => {
            if let Some(buffer) = ui.history_find.as_mut() {
                let available = 64_usize.saturating_sub(buffer.text().chars().count());
                buffer
                    .replace_selection(&one_line(text).chars().take(available).collect::<String>());
            }
        }
        Field::Entry => {
            if let Some((_, buffer)) = ui.entry.as_mut() {
                buffer.replace_selection(&one_line(text));
            }
        }
    }
}

fn one_line(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(64).collect()
}

/// The buffer of a box that is not the composer.
fn small(ui: &mut ChatUi) -> Option<&mut TextBuffer> {
    match ui.field {
        Field::Composer => None,
        Field::Find => Some(&mut ui.find),
        Field::Reply => ui.reply.as_mut().map(|reply| &mut reply.words),
        Field::History => ui.history_find.as_mut(),
        Field::Entry => ui.entry.as_mut().map(|(_, buffer)| buffer),
    }
}

/// The drawer's search box and the small entry box: one line each; Enter
/// answers, Esc lets go.
fn other_box(
    host: &mut SocialHost,
    ui: &mut ChatUi,
    key: &KeyboardInput,
    command: bool,
    shift: bool,
) {
    if ui.field == Field::Find {
        match key.logical_key {
            Key::ArrowUp | Key::ArrowDown => {
                ui.contacts.walk(key.logical_key == Key::ArrowDown);
                return;
            }
            Key::Enter if ui.contacts.take() => return,
            _ => {}
        }
    }
    let Some(buffer) = small(ui) else {
        if ui.field == Field::Entry {
            ui.typing = false;
        }
        return;
    };
    match &key.logical_key {
        Key::Escape => {
            if ui.field == Field::Reply {
                ui.reply = None;
            }
            if ui.field == Field::History {
                ui.history_find = None;
            }
            if ui.field == Field::Entry {
                ui.entry = None;
            }
            ui.typing = false;
            ui.swallow = true;
            ui.field = Field::Composer;
        }
        Key::Enter => {
            answer_box(host, ui);
        }
        _ => edit(buffer, key, command, shift, SMALL_BOX),
    }
}

fn edit(buffer: &mut TextBuffer, key: &KeyboardInput, command: bool, shift: bool, limit: usize) {
    match &key.logical_key {
        Key::Backspace => buffer.delete_back(),
        Key::Delete => buffer.delete_forward(),
        Key::ArrowLeft => buffer.move_caret(Step::Char, Dir::Left, shift),
        Key::ArrowRight => buffer.move_caret(Step::Char, Dir::Right, shift),
        Key::Home => buffer.move_caret(Step::Line, Dir::Left, shift),
        Key::End => buffer.move_caret(Step::Line, Dir::Right, shift),
        Key::Character(c) if command && c.eq_ignore_ascii_case("a") => buffer.select_all(),
        _ if command => {}
        _ => {
            if let Some(text) = key.text.as_ref() {
                let printable: String = text.chars().filter(|c| !c.is_control()).collect();
                if !printable.is_empty() && buffer.text().chars().count() < limit {
                    buffer.replace_selection(&printable);
                }
            }
        }
    }
}

/// Enter in the drawer's search or the small entry box.
pub(crate) fn answer_box(host: &mut SocialHost, ui: &mut ChatUi) {
    match ui.field {
        Field::Reply => crate::notices::answer(host, ui),
        Field::History => {
            ui.typing = false;
            ui.swallow = true;
            ui.field = Field::Composer;
        }
        Field::Find => {
            let typed = ui.find.text().trim().to_string();
            if typed.contains('#') {
                host.act(Intent::AddFriend { handle: typed });
                ui.find.clear();
                ui.typing = false;
                ui.swallow = true;
            }
        }
        Field::Entry => {
            let Some((entry, buffer)) = ui.entry.take() else {
                return;
            };
            let text = buffer.text().trim().to_string();
            if !text.is_empty() || matches!(entry, Entry::Nickname(_)) {
                let intent = match entry {
                    Entry::NewGroup => Intent::NewGroup { name: text },
                    Entry::Rename(id) => Intent::RenameGroup { id, name: text },
                    Entry::Nickname(tag) => Intent::Nickname {
                        tag,
                        name: (!text.is_empty()).then_some(text),
                    },
                    Entry::InviteToGroup(id) => {
                        let tag = baylee_client_core::social::tag_of(&text)
                            .map(str::to_string)
                            .or_else(|| {
                                host.machine().and_then(|m| {
                                    m.contacts()
                                        .friends
                                        .iter()
                                        .find(|f| f.person.handle.eq_ignore_ascii_case(&text))
                                        .map(|f| f.person.tag.clone())
                                })
                            });
                        match tag {
                            Some(tag) => Intent::InviteToGroup { id, tag },
                            None => return,
                        }
                    }
                };
                host.act(intent);
            }
            ui.typing = false;
            ui.swallow = true;
            ui.field = Field::Composer;
        }
        Field::Composer => {}
    }
}

/// A press anywhere but on the chat's own surfaces takes the keys back
/// (state 3 → 2).
fn let_go_on_a_press_elsewhere(
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    touches: Option<Res<Touches>>,
    windows: Query<&Window>,
    surfaces: Query<
        (
            &RelativeCursorPosition,
            &InheritedVisibility,
            &ComputedNode,
            &UiGlobalTransform,
        ),
        With<ChatSurface>,
    >,
    mut ui: ResMut<ChatUi>,
) {
    // A finger moves no cursor: where it came down is asked of itself.
    let finger = touches
        .as_ref()
        .and_then(|t| t.iter_just_pressed().next())
        .zip(windows.iter().next())
        .map(|(touch, window)| touch.position() * window.scale_factor());
    let pressed = finger.is_some() || mouse.is_some_and(|m| m.just_pressed(MouseButton::Left));
    if !(ui.typing || ui.walking) || !pressed {
        return;
    }
    let inside = surfaces.iter().any(|(at, seen, node, place)| {
        seen.get() && finger.map_or(at.cursor_over(), |p| node.contains_point(*place, p))
    });
    if !inside {
        ui.share = None;
        ui.links = default();
        ui.typing = false;
        ui.walking = false;
        if ui.field == Field::Entry {
            ui.entry = None;
        }
        ui.field = Field::Composer;
    }
}

/// A right-press on a card while the composer has the caret links it at
/// the caret (§11.9); a card whose identity is not this seat's to share
/// inserts nothing and says so.
#[allow(clippy::too_many_arguments)] // a Bevy system: the card under the pointer and the box
fn link_a_right_pressed_card(
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    duel: Option<Res<Duel>>,
    texts: Option<Res<crate::cardtext::CardTexts>>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
) {
    if !ui.typing
        || ui.field != Field::Composer
        || !mouse.is_some_and(|m| m.just_pressed(MouseButton::Right))
    {
        return;
    }
    let Some(duel) = duel else {
        return;
    };
    let Some(object) = duel.hovered else {
        return;
    };
    let Some(view) = duel.view.as_ref() else {
        return;
    };
    let lookup = |card: baylee_core::ids::CardIndex, face: u8| {
        texts.as_deref().and_then(|texts| texts.face(card, face))
    };
    let shown = view
        .identities()
        .into_iter()
        .find(|s| s.object == Some(object));
    let Some(shown) = shown else {
        ui.hint = Some((ChatPhrase::PrivateCard, 0.0));
        return;
    };
    let candidates = crate::report::references(Some(&duel), texts.as_deref(), lobby.as_deref());
    let row = candidates
        .cards
        .iter()
        .find(|c| c.object == Some(object))
        .cloned();
    let card = baylee_client_core::social::LinkedCard {
        card: shown.card.index,
        face: shown.card.face,
        print: row.as_ref().and_then(|r| r.print.clone()),
        seen: Some(shown.zone),
        face_down: shown.face_down,
        name: row
            .as_ref()
            .map_or_else(|| shown.name.to_string(), |r| r.name.clone()),
        english: shown.name.to_string(),
    };
    let _ = lookup;
    if let Some(machine) = host.machine.as_mut()
        && let Some(hint) = machine.insert_card(card)
    {
        ui.hint = Some((hint, 0.0));
    }
}

/// A hint shows for three seconds.
fn age_the_hint(time: Res<Time>, mut ui: ResMut<ChatUi>) {
    if let Some((_, age)) = ui.hint.as_mut() {
        *age += time.delta_secs();
        if *age > 3.0 {
            ui.hint = None;
        }
    }
}

/// Puts what the machine asked to copy on the clipboard.
fn copy_out(mut host: ResMut<SocialHost>, clipboard: Option<ResMut<bevy::clipboard::Clipboard>>) {
    let Some(text) = host.copy.take() else {
        return;
    };
    if let Some(mut clipboard) = clipboard {
        let _ = clipboard.set_text(text);
    }
}
