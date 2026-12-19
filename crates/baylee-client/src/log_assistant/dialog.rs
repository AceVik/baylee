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
use baylee_client_kit::tokens;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

mod insights;
mod links;
mod motion;

pub(super) fn install(app: &mut App) {
    motion::install(app);
    app.add_systems(Update, links::tint);
    app.add_message::<crate::OpenLogAssistant>()
        .add_message::<KeyboardInput>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Held>()
        .init_resource::<Editor>()
        .add_observer(press)
        .add_systems(PreUpdate, claim.after(bevy::input::InputSystems))
        .add_systems(Update, keys.before(crate::outside::TellTheTable))
        .add_systems(
            Update,
            (reconcile, draw).chain().after(keys).after(super::sync),
        );
}

/// Includes the frame when Escape closes the sheet.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct Held(pub(crate) bool);

#[derive(Resource, Default)]
struct Editor {
    text: TextBuffer,
    paste: Option<bevy::clipboard::ClipboardRead>,
    focus: bool,
}

// Success, including a reply that arrives between two input frames, starts
// a fresh draft. A clipboard request made for the old draft dies with it.
fn reconcile(q: Res<Questions>, mut editor: ResMut<Editor>) {
    if q.open && (editor.text.text() != q.prompt || q.progress.is_some() && editor.paste.is_some())
    {
        *editor = Editor {
            text: TextBuffer::new(&q.prompt),
            ..default()
        };
    }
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
    Template(Phrase, Lang),
    CopyAnswer,
    Focus,
    Quote,
    History,
    NewTopic,
    Paste,
    Clear,
    Preview(Option<usize>),
    Earlier,
    Later,
    Latest,
    Ask,
    Jump(usize),
    Select(usize),
    Expand,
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
        Action::History => {
            q.thread.expanded = !q.thread.expanded;
            return;
        }
        Action::NewTopic => {}
        Action::Preview(page) => {
            q.preview = page;
            return;
        }
        Action::Jump(index) if index < q.evidence.len() => return q.jump(index),
        Action::Select(index) if index < q.cards.len() => return q.toggle_card(index),
        Action::Expand if q.more.is_some() && q.hold.is_none() => return q.expand(),
        Action::Ask
            if (q.more.is_none() || q.answer.is_some())
                && q.hold.is_none()
                && !q.prompt.trim().is_empty() =>
        {
            q.send();
            return;
        }
        Action::Earlier if turn > 1 => q.turn = Some(turn - 1),
        Action::Later if turn < q.latest => q.turn = Some(turn + 1),
        Action::Latest => q.turn = None,
        _ => return,
    }
    q.reset_context();
    q.error = None;
}

fn press(
    mut click: On<PointerClick>,
    actions: Query<&Action, Without<Disabled>>,
    mut q: ResMut<Questions>,
    mut editor: ResMut<Editor>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
) {
    if click.button == PointerButton::Primary
        && let Ok(&action) = actions.get(click.entity)
    {
        click.propagate(false);
        if !q.open {
            return;
        }
        if q.progress.is_none() {
            match action {
                Action::Focus => {
                    editor.focus = true;
                    return;
                }
                Action::Template(..) | Action::Clear | Action::Quote => {
                    draft(&mut q, &mut editor, action);
                    return;
                }
                Action::CopyAnswer => {
                    if let Some(answer) = &q.answer {
                        let ok = clipboard
                            .as_deref_mut()
                            .is_some_and(|c| c.set_text(answer.clone()).is_ok());
                        q.copied = Some(if ok {
                            Phrase::UpdateCopied
                        } else {
                            Phrase::LogCopyFailed
                        });
                    }
                    return;
                }
                Action::Paste => {
                    editor.paste = clipboard
                        .as_deref_mut()
                        .map(bevy::clipboard::Clipboard::fetch_text);
                    return;
                }
                _ => {}
            }
        }
        act(&mut q, action);
    }
}

fn draft(q: &mut Questions, editor: &mut Editor, action: Action) {
    if q.progress.is_some() {
        return;
    }
    match action {
        Action::Template(phrase, lang) if editor.text.is_empty() => {
            editor.text = TextBuffer::new(phrase.text(lang));
        }
        Action::Clear => editor.text.clear(),
        Action::Quote => {
            let Some(answer) = &q.answer else { return };
            let quote = super::conversation::clip(answer, 128);
            insert(&mut editor.text, &format!("«{quote}» "), q.limit());
        }
        _ => return,
    }
    editor.paste = None;
    sync(q, &editor.text);
}

fn insert(text: &mut TextBuffer, input: &str, limit: usize) {
    let parts = text.segments();
    let remaining = limit.saturating_sub(parts.head.chars().chain(parts.tail.chars()).count());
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
    settings: Option<Res<ClientSettings>>,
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
            insert(&mut editor.text, &value, q.limit());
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
        if command
            && !key.repeat
            && let Some(action) = insights::shortcut(
                &q,
                key.key_code,
                settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang)),
            )
        {
            if matches!(action, Action::Template(..)) {
                draft(&mut q, &mut editor, action);
            } else {
                act(&mut q, action);
            }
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
            Key::Character(c)
                if command && (c.eq_ignore_ascii_case("c") || c.eq_ignore_ascii_case("x")) =>
            {
                let selected = text.segments().selected;
                if !selected.is_empty()
                    && clipboard
                        .as_deref_mut()
                        .is_some_and(|cb| cb.set_text(selected.to_owned()).is_ok())
                    && c.eq_ignore_ascii_case("x")
                {
                    text.replace_selection("");
                }
            }
            Key::Character(c) if command && c.eq_ignore_ascii_case("v") => {
                editor.paste = clipboard
                    .as_deref_mut()
                    .map(bevy::clipboard::Clipboard::fetch_text);
                continue;
            }
            _ if !command => {
                if let Some(value) = key.text.as_deref() {
                    insert(text, value, q.limit());
                }
            }
            _ => continue,
        }
        sync(&mut q, text);
    }
}

#[derive(Component)]
struct Root;

#[derive(Component, PartialEq, Eq)]
struct Context(u32, bool, bool);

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
    scroll: Query<(&Context, &ScrollPosition)>,
    mut previous: Local<Option<(Vec2, f32, InputClass, Lang)>>,
) {
    if !q.open {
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
    let Some(fonts) = fonts else {
        return;
    };
    *previous = Some(view);
    let kit = crate::report::form::kit_for(&fonts, size, input, lang, ui);
    let context = Context(ending(&q), q.answer.is_some(), q.progress.is_some());
    let offset = scroll
        .single()
        .ok()
        .filter(|(seen, _)| **seen == context)
        .map_or_else(ScrollPosition::default, |(_, pos)| pos.clone());
    let sheet = sheet(&mut commands, kit, &q, &editor.text, (context, offset));
    let root = surfaces::sheet(&mut commands, sheet);
    commands.entity(root).insert((
        Root,
        super::PrivateText,
        GlobalZIndex(980),
        surfaces::ModalKey(0x10_6a),
    ));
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
    let start = turn
        .saturating_sub(q.turns.max(super::excerpt::INITIAL) - 1)
        .max(1);
    let span = if q.excerpt.is_some() && turn > start {
        format!("{start}–{turn}")
    } else {
        turn.to_string()
    };
    let title = Phrase::ChallengeFactTurn.fill(lang, &[&span]);
    let label = controls::pill(commands, kit, Some(tokens::ACCENT), &title, false, ());
    commands.entity(row).add_child(label);
    if q.progress.is_none() {
        for (text, action, visible) in [
            ("‹", Action::Earlier, turn > 1),
            ("›", Action::Later, turn < q.latest),
            (
                Phrase::GameLogLatest.text(lang),
                Action::Latest,
                q.turn.is_some(),
            ),
        ] {
            if visible {
                let button = controls::chip(commands, kit, text, false, None, false, action);
                commands.entity(row).add_child(button);
            }
        }
    }
    insights::context_panel(commands, kit, q, row)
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
        q.sending().to_owned()
    } else if text.is_empty() {
        hint(q).text(kit.lang()).to_owned()
    } else {
        let s = text.segments();
        if s.selected.is_empty() {
            format!("{}│{}", s.head, s.tail)
        } else {
            format!("{}⟦{}⟧{}", s.head, s.selected, s.tail)
        }
    };
    let words = paragraph(commands, kit, &value, text.is_empty());
    commands.entity(words).insert(motion::Draft);
    let length = q.sending().chars().count();
    let limit = q.limit();
    let count = Phrase::AssistCount.fill(kit.lang(), &[&length.to_string(), &limit.to_string()]);
    let counter = surfaces::prose(commands, kit, &count, true);
    let ink = if length >= limit {
        tokens::GOLD
    } else {
        tokens::ACCENT
    };
    let fill = commands
        .spawn((
            Node {
                width: percent(f32::from(
                    u16::try_from(100 * length.min(limit) / limit).unwrap_or(100),
                )),
                height: percent(100),
                ..default()
            },
            BackgroundColor(ink),
        ))
        .id();
    let rail = commands
        .spawn((
            Node {
                height: px(3),
                flex_grow: 1.,
                ..default()
            },
            BackgroundColor(ink.with_alpha(0.20)),
        ))
        .add_child(fill)
        .id();
    let meter = commands
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        })
        .add_children(&[rail, counter])
        .id();
    commands
        .entity(panel)
        .insert(BorderColor::all(ink.with_alpha(0.42)))
        .add_child(words);
    if q.progress.is_none() {
        let shortcuts = insights::shortcuts(commands, kit, text.is_empty(), q.answer.is_some());
        commands.entity(panel).add_child(shortcuts);
    }
    commands.entity(panel).add_child(meter);
    panel
}

fn hint(q: &Questions) -> Phrase {
    if q.answer.is_some() {
        Phrase::LogReplyHint
    } else {
        Phrase::LogQuestionHint
    }
}

fn sheet(
    commands: &mut Commands,
    kit: Kit,
    q: &Questions,
    text: &TextBuffer,
    marker: impl Bundle,
) -> Entity {
    let lang = kit.lang();
    let mut body = Vec::new();
    if let Some(answer) = &q.answer
        && q.progress.is_none()
    {
        body.push(links::response(commands, kit, q, answer));
        body.push(field(commands, kit, q, text));
        body.push(paragraph(
            commands,
            kit,
            Phrase::LogReplyConsent.text(lang),
            true,
        ));
        links::history(commands, kit, q, &mut body);
        body.push(paragraph(
            commands,
            kit,
            Phrase::LogQuestionCaution.text(lang),
            true,
        ));
    }
    body.push(turn_control(commands, kit, q));
    if q.answer.is_none() || q.progress.is_some() {
        body.push(field(commands, kit, q, text));
    }
    if let Some(reason) = q.error.or(q.hold).filter(|_| q.progress.is_none()) {
        body.push(paragraph(commands, kit, reason.text(lang), false));
    }
    let mut footer = Vec::new();
    if let Some((elapsed, limit)) = q.progress {
        let progress =
            Phrase::AssistProgress.fill(lang, &[&elapsed.to_string(), &limit.to_string()]);
        body.insert(0, motion::waiting(commands, kit, &progress));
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
            if q.excerpt.is_some() {
                Phrase::LogRichConsent.text(lang)
            } else {
                Phrase::LogQuestionConsent.text(lang)
            },
            true,
        ));
        if !q.cards.is_empty() {
            body.push(links::picker(commands, kit, q));
        }
        footer.push(submit(commands, kit, q));
    }
    let header = SheetHeader::new(Phrase::StartAssistant.text(lang))
        .icon(glyph::ASSIST)
        .subtitle(Phrase::GameLogTitle.text(lang))
        .close(Action::Close);
    surfaces::sheet_box_headed_listed(
        commands,
        kit,
        SheetWidth::Large,
        if q.via.is_empty() {
            header
        } else {
            header.meta(&q.via)
        },
        &body,
        &footer,
        marker,
    )
}

fn submit(commands: &mut Commands, kit: Kit, q: &Questions) -> Entity {
    let lang = kit.lang();
    let blank = q.prompt.trim().is_empty();
    let expand = q.more.filter(|_| blank);
    let live = if let Some(reason) = q.hold {
        Live::No(reason.text(lang))
    } else if expand.is_none() && blank {
        Live::No(hint(q).text(lang))
    } else {
        Live::Yes
    };
    let label = if q.answer.is_some() {
        Phrase::LogReply
    } else {
        Phrase::StartAsk
    };
    let caption = expand.map(|n| Phrase::LogExpand.fill(lang, &[&n.to_string()]));
    controls::button_with_icon(
        commands,
        kit,
        glyph::ASSIST,
        caption.as_deref().unwrap_or(label.text(lang)),
        Weight::Primary,
        live,
        expand.is_none().then_some("Enter"),
        if expand.is_some() {
            Action::Expand
        } else {
            Action::Ask
        },
    )
}

#[cfg(test)]
mod tests;
