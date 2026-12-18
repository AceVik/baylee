//! A question is sent only by an explicit press. No interpretation of the reply,
//! including links, rich text or shortcuts. The same sheet covers both logs.
use super::Questions;
use crate::hud::{UiFonts, glyph};
use crate::settings::ClientSettings;
use crate::shellkit::InputClass;
use crate::shellkit::controls::{self, Disabled, Kit, Live, Weight};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::textbuf::{Dir, Step, TextBuffer};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

pub(super) fn install(app: &mut App) {
    app.add_message::<crate::OpenLogAssistant>()
        .add_message::<KeyboardInput>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Held>()
        .init_resource::<Editor>()
        .add_observer(press)
        .add_systems(PreUpdate, claim.after(bevy::input::InputSystems))
        .add_systems(Update, keys.before(crate::outside::TellTheTable))
        .add_systems(Update, draw.after(keys));
}

/// Includes the frame when Escape closes the sheet.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct Held(pub(crate) bool);

#[derive(Resource, Default)]
struct Editor {
    text: TextBuffer,
    paste: Option<bevy::clipboard::ClipboardRead>,
}

fn claim(
    mut requests: MessageReader<crate::OpenLogAssistant>,
    mut q: ResMut<Questions>,
    mut held: ResMut<Held>,
    mut editor: ResMut<Editor>,
    phase: Option<Res<State<crate::DuelPhase>>>,
) {
    let opening = requests.read().count() > 0;
    if opening
        && !q.open
        && phase.is_some_and(|p| {
            matches!(
                p.get(),
                crate::DuelPhase::Playing | crate::DuelPhase::Finished
            )
        })
    {
        q.open = true;
        editor.text = TextBuffer::new(&q.prompt);
    }
    if !q.open && held.0 {
        *editor = Editor::default();
    }
    held.set_if_neq(Held(q.open));
}

#[derive(Component, Clone, Copy)]
enum Action {
    Earlier,
    Later,
    Latest,
    Ask,
    Close,
}

fn ending(q: &Questions) -> u32 {
    q.turn.unwrap_or(q.latest).min(q.latest)
}

fn act(q: &mut Questions, action: Action) {
    if !q.open {
        return;
    }
    if matches!(action, Action::Close) {
        q.close();
        return;
    }
    if q.progress.is_some() {
        return;
    }
    let turn = ending(q);
    match action {
        Action::Ask if q.hold.is_none() && !q.prompt.trim().is_empty() => {
            q.send();
            return;
        }
        Action::Earlier if turn > 1 => q.turn = Some(turn - 1),
        Action::Later if turn < q.latest => q.turn = Some(turn + 1),
        Action::Latest => q.turn = None,
        _ => return,
    }
    q.answer = None;
    q.error = None;
}

fn press(
    mut click: On<PointerClick>,
    actions: Query<&Action, Without<Disabled>>,
    mut q: ResMut<Questions>,
) {
    if click.button == PointerButton::Primary
        && let Ok(&action) = actions.get(click.entity)
    {
        click.propagate(false);
        act(&mut q, action);
    }
}

fn insert(text: &mut TextBuffer, input: &str) {
    let parts = text.segments();
    let remaining = 400_usize.saturating_sub(parts.head.chars().chain(parts.tail.chars()).count());
    let printable: String = input
        .chars()
        .take(4000)
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| !c.is_control())
        .take(remaining)
        .collect();
    if !printable.is_empty() {
        text.replace_selection(&printable);
    }
}

fn sync(q: &mut Questions, text: &TextBuffer) {
    if q.prompt != text.text() {
        text.text().clone_into(&mut q.prompt);
        q.answer = None;
        q.error = None;
    }
}

fn keys(
    mut q: ResMut<Questions>,
    mut editor: ResMut<Editor>,
    mut typed: MessageReader<KeyboardInput>,
    codes: Res<ButtonInput<KeyCode>>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    desk: Option<Res<crate::report::ReportDesk>>,
) {
    if !q.open || desk.is_some_and(|d| d.holds_keyboard()) {
        typed.clear();
        return;
    }
    let shift = codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let command = codes.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    let step = if command { Step::Word } else { Step::Char };
    if editor.paste.is_some()
        && let Some(result) = editor
            .paste
            .as_mut()
            .and_then(bevy::clipboard::ClipboardRead::poll_result)
    {
        editor.paste = None;
        if let Ok(value) = result
            && q.progress.is_none()
        {
            insert(&mut editor.text, &value);
            sync(&mut q, &editor.text);
        }
    }
    for key in typed.read().filter(|key| key.state.is_pressed()) {
        if key.logical_key == Key::Escape {
            q.close();
            break;
        }
        if q.progress.is_some() {
            continue;
        }
        let text = &mut editor.text;
        match &key.logical_key {
            Key::Enter if !key.repeat => {
                act(&mut q, Action::Ask);
                break;
            }
            Key::Backspace => text.delete_back(),
            Key::Delete => text.delete_forward(),
            Key::ArrowLeft => text.move_caret(step, Dir::Left, shift),
            Key::ArrowRight => text.move_caret(step, Dir::Right, shift),
            Key::Home => text.move_caret(Step::Line, Dir::Left, shift),
            Key::End => text.move_caret(Step::Line, Dir::Right, shift),
            Key::Character(c) if command && c.eq_ignore_ascii_case("a") => text.select_all(),
            Key::Character(c) if command && c.eq_ignore_ascii_case("v") => {
                editor.paste = clipboard
                    .as_deref_mut()
                    .map(bevy::clipboard::Clipboard::fetch_text);
                continue;
            }
            _ if !command => {
                if let Some(value) = key.text.as_deref() {
                    insert(text, value);
                }
            }
            _ => continue,
        }
        sync(&mut q, text);
    }
}

#[derive(Component)]
struct Root;

#[allow(clippy::too_many_arguments)] // Bevy resources for the current viewport and sheet.
fn draw(
    mut commands: Commands,
    q: Res<Questions>,
    editor: Res<Editor>,
    settings: Option<Res<ClientSettings>>,
    fonts: Option<Res<UiFonts>>,
    input: Option<Res<InputClass>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    roots: Query<Entity, With<Root>>,
    mut previous: Local<Option<(Vec2, f32, InputClass, Lang)>>,
) {
    if !q.open && roots.is_empty() {
        return;
    }
    let size = windows.single().map_or(Vec2::new(1280.0, 800.0), |w| {
        Vec2::new(w.width(), w.height())
    });
    let ui = scale.map_or(1.0, |s| s.0);
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let input = input.as_deref().copied().unwrap_or(InputClass::Pointer);
    let view = (size, ui, input, lang);
    if q.open
        && !q.is_changed()
        && !editor.is_changed()
        && !roots.is_empty()
        && *previous == Some(view)
    {
        return;
    }
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    if !q.open {
        return;
    }
    let Some(fonts) = fonts else {
        return;
    };
    *previous = Some(view);
    let kit = crate::report::form::kit_for(&fonts, size, input, lang, ui);
    let sheet = sheet(&mut commands, kit, &q, &editor.text);
    let root = surfaces::sheet(&mut commands, sheet);
    commands
        .entity(root)
        .insert((Root, super::PrivateText, GlobalZIndex(980)));
}

fn turn_control(commands: &mut Commands, kit: Kit, q: &Questions) -> Entity {
    let turn = ending(q);
    let lang = kit.lang();
    let row = commands
        .spawn(Node {
            width: percent(100),
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(8),
            row_gap: px(4),
            ..default()
        })
        .id();
    let title = Phrase::ChallengeFactTurn.fill(lang, &[&turn.to_string()]);
    let label = surfaces::heading(commands, kit, &title);
    commands.entity(row).add_child(label);
    if q.progress.is_none() {
        for (text, action, visible) in [
            ("−", Action::Earlier, turn > 1),
            ("+", Action::Later, turn < q.latest),
            (
                Phrase::GameLogLatest.text(lang),
                Action::Latest,
                q.turn.is_some(),
            ),
        ] {
            if visible {
                let button = controls::button(
                    commands,
                    kit,
                    text,
                    Weight::Secondary,
                    Live::Yes,
                    None,
                    action,
                );
                commands.entity(row).add_child(button);
            }
        }
    }
    row
}

fn paragraph(commands: &mut Commands, kit: Kit, value: &str, muted: bool) -> Entity {
    let text = surfaces::prose(commands, kit, value, muted);
    commands.entity(text).insert(TextLayout::linebreak(
        bevy::text::LineBreak::WordOrCharacter,
    ));
    text
}

fn field(commands: &mut Commands, kit: Kit, q: &Questions, text: &TextBuffer) -> Entity {
    let panel = surfaces::panel(commands, kit, percent(100));
    let value = if q.progress.is_some() {
        q.prompt.clone()
    } else if text.is_empty() {
        Phrase::LogQuestionHint.text(kit.lang()).to_owned()
    } else {
        let s = text.segments();
        if s.selected.is_empty() {
            format!("{}│{}", s.head, s.tail)
        } else {
            format!("{}⟦{}⟧{}", s.head, s.selected, s.tail)
        }
    };
    let words = paragraph(commands, kit, &value, text.is_empty());
    let count =
        Phrase::AssistCount.fill(kit.lang(), &[&q.prompt.chars().count().to_string(), "400"]);
    let counter = surfaces::prose(commands, kit, &count, true);
    commands.entity(panel).add_children(&[words, counter]);
    panel
}

fn sheet(commands: &mut Commands, kit: Kit, q: &Questions, text: &TextBuffer) -> Entity {
    let lang = kit.lang();
    let mut body = Vec::new();
    if let Some(answer) = &q.answer {
        body.push(paragraph(commands, kit, answer, false));
        body.push(paragraph(
            commands,
            kit,
            Phrase::LogQuestionCaution.text(lang),
            true,
        ));
    }
    body.push(turn_control(commands, kit, q));
    body.push(field(commands, kit, q, text));
    if let Some(reason) = q.error.or(q.hold).filter(|_| q.progress.is_none()) {
        body.push(paragraph(commands, kit, reason.text(lang), false));
    }
    let mut footer = Vec::new();
    if let Some((elapsed, limit)) = q.progress {
        let progress =
            Phrase::AssistProgress.fill(lang, &[&elapsed.to_string(), &limit.to_string()]);
        body.push(paragraph(commands, kit, &progress, false));
        footer.push(controls::button(
            commands,
            kit,
            Phrase::AssistCancel.text(lang),
            Weight::Secondary,
            Live::Yes,
            Some("Esc"),
            Action::Close,
        ));
    } else {
        body.push(paragraph(
            commands,
            kit,
            Phrase::LogQuestionConsent.text(lang),
            true,
        ));
        let live = if let Some(reason) = q.hold {
            Live::No(reason.text(lang))
        } else if q.prompt.trim().is_empty() {
            Live::No(Phrase::LogQuestionHint.text(lang))
        } else {
            Live::Yes
        };
        footer.push(controls::button_with_icon(
            commands,
            kit,
            glyph::ASSIST,
            Phrase::StartAsk.text(lang),
            Weight::Primary,
            live,
            None,
            Action::Ask,
        ));
    }
    surfaces::sheet_box_headed_listed(
        commands,
        kit,
        SheetWidth::Medium,
        SheetHeader::new(Phrase::AssistName.text(lang))
            .icon(glyph::ASSIST)
            .subtitle(&q.via)
            .meta(Phrase::GameLogTitle.text(lang))
            .close(Action::Close),
        &body,
        &footer,
        (),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DuelPhase;

    #[test]
    fn both_logs_claim_the_escape_frame_and_release_the_next() {
        for phase in [DuelPhase::Playing, DuelPhase::Finished] {
            let mut app = App::new();
            app.init_resource::<Questions>()
                .insert_resource(State::new(phase));
            install(&mut app);
            app.world_mut().write_message(crate::OpenLogAssistant);
            app.update();
            assert!(app.world().resource::<Questions>().open);
            assert!(app.world().resource::<Held>().0);
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::Escape,
                logical_key: Key::Escape,
                state: bevy::input::ButtonState::Pressed,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
            assert!(!app.world().resource::<Questions>().open);
            assert!(app.world().resource::<Held>().0);
            app.update();
            assert!(!app.world().resource::<Held>().0);
        }
    }

    #[test]
    fn bounded_single_line_paste_respects_selection_and_unicode() {
        let mut text = TextBuffer::new(&"🌕".repeat(400));
        insert(&mut text, "x");
        assert_eq!(text.text().chars().count(), 400);
        text.select_all();
        insert(&mut text, "A\nB\tC");
        assert_eq!(text.text(), "A B C");
        insert(&mut text, &"🌕".repeat(500));
        assert_eq!(text.text().chars().count(), 400);
    }

    #[test]
    fn previous_turn_invalidates_a_reply_and_tracks_latest_only_by_request() {
        let mut q = Questions {
            open: true,
            latest: 3,
            answer: Some("last".into()),
            ..default()
        };
        act(&mut q, Action::Earlier);
        assert!(q.answer.is_none());
        assert_eq!(ending(&q), 2);
        q.latest = 4;
        assert_eq!(ending(&q), 2);
        act(&mut q, Action::Later);
        assert_eq!(ending(&q), 3);
        act(&mut q, Action::Latest);
        assert_eq!(ending(&q), 4);
        q.progress = Some((1, 15));
        act(&mut q, Action::Earlier);
        assert_eq!(ending(&q), 4);
    }

    #[test]
    fn narrow_sheet_keeps_consent_and_treats_the_reply_as_inert_text() {
        let fonts = UiFonts::default();
        let kit = crate::report::form::kit_for(
            &fonts,
            Vec2::new(640., 440.),
            InputClass::Pointer,
            Lang::De,
            1.,
        );
        let reply = "[button](https://example.invalid)";
        let q = Questions {
            open: true,
            prompt: "Warum?".into(),
            via: "Central".into(),
            latest: 7,
            answer: Some(reply.into()),
            ..default()
        };
        let mut world = World::new();
        sheet(&mut world.commands(), kit, &q, &TextBuffer::new(&q.prompt));
        world.flush();
        for expected in [
            Phrase::LogQuestionConsent.text(Lang::De),
            Phrase::LogQuestionCaution.text(Lang::De),
            reply,
        ] {
            assert!(
                world
                    .query::<&Text>()
                    .iter(&world)
                    .any(|line| line.0 == expected)
            );
        }
        assert_eq!(
            world
                .query::<&Action>()
                .iter(&world)
                .filter(|a| matches!(a, Action::Ask))
                .count(),
            1
        );
    }
}
