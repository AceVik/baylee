//! The account worker waits for one owned answer. No editor, component,
//! preference or control snapshot ever contains the password.
use super::{Act, LobbyState, Phrase, WAIT};
use crate::{
    hud::UiFonts,
    lobby::{
        Press, SharedPress,
        field::{self, FieldLook, Masked},
        front::faces,
        manage::draw::metrics_of,
    },
    shellkit::{
        InputClass,
        controls::{self, Kit, Live, Weight},
        surfaces::{self, SheetHeader, SheetWidth},
        tokens,
    },
    softkeys::{Owner, SoftKey, SoftKeyboard},
    ui_button::Clicks,
};
use baylee_client_core::{lobby::FieldKind, textbuf::TextBuffer};
use bevy::{
    clipboard::{Clipboard, ClipboardRead},
    input::{
        InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};
use std::{
    sync::{Arc, mpsc},
    time::Instant,
};
use zeroize::Zeroizing;

#[derive(Clone, Copy, PartialEq, Eq, Component)]
#[require(crate::ui_button::UiButton)]
enum Action {
    Accept,
    Cancel,
    Nothing,
}

#[derive(Resource, Default)]
struct Entry {
    scope: Option<Arc<std::sync::atomic::AtomicBool>>,
    since: Option<Instant>,
    reply: Option<mpsc::SyncSender<Zeroizing<String>>>,
    secret: Zeroizing<String>,
    action: Option<Action>,
    /// The command key is held. The key state itself is kept from the lobby.
    command: bool,
    paste: Option<ClipboardRead>,
}

/// The longest password the field takes, in bytes.
const LONGEST: usize = 1024;

impl Entry {
    fn put(&mut self, text: &str) {
        if self.reply.is_some()
            && self.secret.len() + text.len() <= LONGEST
            && !text.chars().any(char::is_control)
        {
            self.secret.push_str(text);
        }
    }

    /// Takes a paste once the clipboard has answered.
    fn land(&mut self) {
        let Some(answer) = self.paste.as_mut().and_then(ClipboardRead::poll_result) else {
            return;
        };
        self.paste = None;
        if let Ok(text) = answer.map(Zeroizing::new) {
            self.put(text.trim_end_matches(['\r', '\n']));
        }
    }
}

#[derive(Component)]
struct Sheet;

pub(super) fn install(app: &mut App) {
    crate::ui_button::know::<Action>(app.world_mut());
    app.init_resource::<Entry>()
        .add_systems(PreUpdate, keys.after(InputSystems))
        .add_systems(Update, respond.before(super::drive))
        .add_systems(PostUpdate, draw);
}

fn keys(
    mut entry: ResMut<Entry>,
    events: Option<ResMut<Messages<KeyboardInput>>>,
    codes: Option<ResMut<ButtonInput<KeyCode>>>,
    logical: Option<ResMut<ButtonInput<Key>>>,
    mut clipboard: Option<ResMut<Clipboard>>,
) {
    if entry.scope.is_none() {
        return;
    }
    if entry.paste.is_some() {
        entry.land();
    }
    if let Some(mut codes) = codes {
        codes.reset_all();
    }
    if let Some(mut logical) = logical {
        logical.reset_all();
    }
    let Some(mut events) = events else { return };
    for key in events.drain() {
        let down = key.state.is_pressed();
        match key.logical_key {
            Key::Super | Key::Control | Key::Meta => entry.command = down,
            _ if !down => (),
            Key::Enter if !key.repeat => entry.action = Some(Action::Accept),
            Key::Escape => entry.action = Some(Action::Cancel),
            Key::Backspace => {
                entry.secret.pop();
            }
            // AltGr holds the control key too, and types no plain letter.
            Key::Character(letter)
                if entry.command && letter.chars().all(|c| c.is_ascii_alphabetic()) =>
            {
                if letter.eq_ignore_ascii_case("v")
                    && let Some(clipboard) = clipboard.as_mut()
                {
                    entry.paste = Some(clipboard.fetch_text());
                    entry.land();
                }
            }
            _ => {
                if let Some(text) = key.text {
                    entry.put(&text);
                }
            }
        }
    }
}

fn respond(
    mut state: ResMut<LobbyState>,
    mut entry: ResMut<Entry>,
    mut clicks: Clicks<Action>,
    mut soft: Option<ResMut<SoftKeyboard>>,
) {
    let pressed = clicks
        .read()
        .into_iter()
        .find(|action| *action != Action::Nothing);
    let Some(central) = &state.central else {
        if entry.scope.is_some() {
            *entry = Entry::default();
            close(soft);
        }
        return;
    };
    let view = &central.quick;
    if let Some(scope) = &entry.scope {
        if !Arc::ptr_eq(scope, &view.scope)
            || central.handle.as_ref().is_some_and(|h| !h.is_active())
        {
            *entry = Entry::default();
            close(soft);
            return;
        }
    } else {
        let reply = central
            .handle
            .as_ref()
            .and_then(|h| h.line.proof.lock().ok()?.take());
        if reply.is_none() && (!view.renew || view.waiting) {
            return;
        }
        if reply.is_some()
            && let Some(keys) = soft.as_mut()
        {
            keys.by(Owner::Lobby).open(FieldKind::Password, "");
        }
        entry.scope = Some(view.scope.clone());
        entry.reply = reply;
        entry.since = Some(Instant::now());
        // One buffer for its whole life, so no shorter copy stays behind.
        entry.secret = Zeroizing::new(String::with_capacity(LONGEST));
        if let Some(central) = &mut state.central {
            central.quick.proof_open = true;
        }
        return;
    }
    if entry.reply.is_some()
        && let Some(keys) = soft.as_mut()
    {
        for event in keys.by(Owner::Lobby).drain() {
            match event {
                SoftKey::Text { value, .. } => {
                    let text = Zeroizing::new(value);
                    if text.len() <= LONGEST {
                        entry.secret = text;
                    }
                }
                SoftKey::Submit => entry.action = Some(Action::Accept),
                SoftKey::Dismiss => entry.action = Some(Action::Cancel),
                SoftKey::Caret { .. } => (),
            }
        }
    }
    let timeout = entry.since.is_some_and(|at| at.elapsed() >= WAIT);
    let action = pressed
        .or(entry.action)
        .or(timeout.then_some(Action::Cancel));
    let Some(action) = action else {
        return;
    };
    if action == Action::Accept && entry.reply.is_some() && entry.secret.is_empty() {
        entry.action = None;
        return;
    }
    let password = entry.reply.take();
    if let Some(central) = &mut state.central {
        central.quick.proof_open = false;
        if password.is_none() {
            central.quick.renew = false;
        }
    }
    if action == Action::Accept {
        if let Some(answer) = password {
            let _ = answer.send(std::mem::take(&mut entry.secret));
        } else {
            crate::lobby::quick::press(&mut state, Act::Login);
        }
    }
    *entry = Entry::default();
    close(soft);
}

fn close(soft: Option<ResMut<SoftKeyboard>>) {
    if let Some(mut keys) = soft {
        keys.by(Owner::Lobby).close();
    }
}

#[allow(clippy::too_many_arguments)] // Bevy system parameters
fn draw(
    mut commands: Commands,
    entry: Res<Entry>,
    state: Res<LobbyState>,
    roots: Query<Entity, With<Sheet>>,
    fonts: Option<Res<UiFonts>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    input: Option<Res<InputClass>>,
    duel: Option<Res<State<crate::DuelPhase>>>,
) {
    if !entry.is_changed() {
        return;
    }
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    let Some(fonts) = fonts.filter(|_| entry.scope.is_some()) else {
        return;
    };
    let lang = state.lobby.lang();
    let (m, _) = metrics_of(
        windows.iter().next(),
        ui.as_deref(),
        settings.as_deref(),
        input.as_deref(),
    );
    let at_table = duel.is_some_and(|phase| *phase.get() != crate::DuelPhase::Closed)
        || state.quick().is_some_and(|view| view.at_table);
    let m = if at_table { m.at_dusk() } else { m };
    let kit = Kit {
        fonts: &fonts,
        m,
        language: lang,
    };
    let mut body = Vec::new();
    let (confirm, key) = if entry.reply.is_some() {
        body.push(surfaces::prose(
            &mut commands,
            kit,
            Phrase::QuickProve.text(lang),
            false,
        ));
        let dots = TextBuffer::new(&"•".repeat(entry.secret.chars().count()));
        body.push(field::text_field(
            &mut commands,
            &fonts,
            faces::field_metrics(kit),
            Phrase::Password.text(lang),
            &FieldLook {
                buffer: &dots,
                focused: true,
                mask: Some(Masked::sealed()),
                press: Press::Shared(SharedPress::PickerNothing),
                tail: None,
                lead: None,
                hint: None,
            },
        ));
        (Phrase::Continue.text(lang).to_owned(), Some("Enter"))
    } else {
        body.push(surfaces::prose(
            &mut commands,
            kit,
            Phrase::QuickRenew.text(lang),
            false,
        ));
        let Some(method) = state.quick().and_then(|v| v.method) else {
            return;
        };
        // The name of the method leaves no room for a key beside it.
        (Phrase::QuickLogin.fill(lang, &[method.text(lang)]), None)
    };
    let cancel = controls::button(
        &mut commands,
        kit,
        Phrase::SheetCancel.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Action::Cancel,
    );
    let accept = controls::button(
        &mut commands,
        kit,
        &confirm,
        Weight::Primary,
        Live::Yes,
        key,
        Action::Accept,
    );
    let header = SheetHeader::new(Phrase::SignIn.text(lang)).close((Action::Cancel, ()));
    let sheet = surfaces::sheet_box_headed(
        &mut commands,
        kit,
        SheetWidth::Small,
        header,
        &body,
        &[cancel, accept],
        Action::Nothing,
    );
    // At a table chat floats above the HUD (900–970). Keep the password
    // sheet above chat, with the report form (1000) still available.
    let layer = if at_table { 990 } else { tokens::z::TOAST + 1 };
    let root = surfaces::scrim(&mut commands, kit, layer, Action::Cancel, sheet);
    commands.entity(root).insert(Sheet);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::ButtonState;

    fn open() -> (App, mpsc::Receiver<Zeroizing<String>>) {
        let (reply, answer) = mpsc::sync_channel(1);
        let mut app = App::new();
        app.add_message::<KeyboardInput>()
            .insert_resource(Entry {
                scope: Some(Arc::default()),
                reply: Some(reply),
                ..default()
            })
            .add_systems(Update, keys);
        (app, answer)
    }

    fn press(app: &mut App, key: Key, text: Option<&str>, state: ButtonState) {
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyV,
            logical_key: key,
            state,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }

    fn secret(app: &App) -> &str {
        &app.world().resource::<Entry>().secret
    }

    /// The sheet as it is drawn, over a signed-in lobby that asks for the password.
    fn drawn() -> (App, mpsc::Receiver<Zeroizing<String>>) {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        crate::lobby::central::enable(&mut state);
        let scope = state.quick().unwrap().scope.clone();
        let (reply, answer) = mpsc::sync_channel(1);
        let mut app = crate::ui_button::testing::app();
        app.insert_resource(state)
            .insert_resource(UiFonts::default())
            .insert_resource(Entry {
                scope: Some(scope),
                reply: Some(reply),
                secret: Zeroizing::new("example".into()),
                ..default()
            })
            .add_systems(Update, respond)
            .add_systems(PostUpdate, draw);
        app.update();
        (app, answer)
    }

    fn all(app: &mut App, action: Action) -> Vec<Entity> {
        let mut controls = app.world_mut().query::<(Entity, &Action)>();
        controls
            .iter(app.world())
            .filter_map(|(entity, does)| (*does == action).then_some(entity))
            .collect()
    }

    #[test]
    fn a_press_answers_or_closes_the_sheet_and_one_on_the_sheet_does_neither() {
        // The ×, *Cancel* and whatever lies beside the sheet.
        let (mut app, _answer) = drawn();
        assert_eq!(all(&mut app, Action::Cancel).len(), 3);
        for at in 0..3 {
            let (mut app, answer) = drawn();
            let control = all(&mut app, Action::Cancel)[at];
            crate::ui_button::testing::click(&mut app, control);
            assert!(app.world().resource::<Entry>().scope.is_none(), "{at}");
            assert_eq!(answer.try_recv(), Err(mpsc::TryRecvError::Disconnected));
            app.update();
            assert!(all(&mut app, Action::Nothing).is_empty(), "{at}: it stands");
        }
        let (mut app, answer) = drawn();
        let sheet = all(&mut app, Action::Nothing)[0];
        crate::ui_button::testing::click(&mut app, sheet);
        assert_eq!(answer.try_recv(), Err(mpsc::TryRecvError::Empty));
        let go = all(&mut app, Action::Accept)[0];
        crate::ui_button::testing::click(&mut app, go);
        assert_eq!(answer.try_recv().unwrap().as_str(), "example");
        assert!(app.world().resource::<Entry>().scope.is_none());
    }

    #[test]
    fn a_command_types_no_letter_and_letters_come_back_with_its_release() {
        let (mut app, _answer) = open();
        for command in [Key::Super, Key::Meta, Key::Control] {
            press(&mut app, command.clone(), None, ButtonState::Pressed);
            let letter = Key::Character("v".into());
            press(&mut app, letter.clone(), Some("v"), ButtonState::Pressed);
            assert_eq!(secret(&app), "");
            // AltGr is the control key and Alt: its signs are typed.
            let sign = Key::Character("@".into());
            press(&mut app, sign, Some("@"), ButtonState::Pressed);
            assert_eq!(secret(&app), "@");
            press(&mut app, command, None, ButtonState::Released);
            press(&mut app, letter, Some("v"), ButtonState::Pressed);
            assert_eq!(secret(&app), "@v");
            app.world_mut().resource_mut::<Entry>().secret.clear();
        }
    }

    #[test]
    fn a_paste_lands_whole_and_never_half_or_with_a_line_break_inside() {
        for (copied, taken) in [
            ("correct horse\n", "correct horse"),
            (" leading", " leading"),
            ("two\nlines", ""),
        ] {
            let (mut app, _answer) = open();
            app.world_mut().resource_mut::<Entry>().paste =
                Some(ClipboardRead::Ready(Ok(copied.into())));
            app.update();
            assert_eq!(secret(&app), taken);
        }
        let (mut app, _answer) = open();
        app.world_mut().resource_mut::<Entry>().paste =
            Some(ClipboardRead::Ready(Ok("x".repeat(LONGEST + 1))));
        app.update();
        assert_eq!(secret(&app), "");
    }
}
