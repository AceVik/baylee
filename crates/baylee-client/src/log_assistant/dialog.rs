//! A question is sent only by an explicit press. No interpretation of the reply,
//! including links, rich text or shortcuts. The same sheet covers both logs.
use super::Questions;
use crate::hud::{UiFonts, glyph};
use crate::settings::ClientSettings;
use crate::shellkit::controls::{self, Disabled, Kit, Live, Weight};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{
    InputClass,
    entry::{self, insert},
};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::textbuf::TextBuffer;
use baylee_client_kit::tokens;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

mod insights;
mod links;
mod motion;

pub(super) fn install(app: &mut App) {
    crate::ui_button::know::<Action>(app.world_mut());
    motion::install(app);
    entry::install::<Editor>(app);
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
            (reconcile, draw, readings)
                .chain()
                .after(keys)
                .after(super::sync),
        );
}

/// Includes the frame when Escape closes the sheet.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct Held(pub(crate) bool);

#[derive(Resource, Default)]
struct Editor {
    text: TextBuffer,
    edits: entry::Editing,
    focus: bool,
    closed: bool,
}

impl entry::Source for Editor {
    fn buffer(&self) -> &TextBuffer {
        &self.text
    }

    fn focused(&self) -> bool {
        !self.closed
    }

    fn frozen(&self) -> bool {
        self.closed
    }

    fn place(&mut self, cursor: usize, anchor: Option<usize>) {
        self.edits.cancel();
        self.text.place(cursor, anchor);
    }
}

/// The draft's measures in characters: how long it is, how much of it is
/// selected and where the caret stands. A harness checks the editing by them,
/// because the words themselves never reach it ([`super::PrivateText`]).
#[cfg(feature = "dev-control")]
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct DraftProbe<'w> {
    editor: Option<Res<'w, Editor>>,
}

#[cfg(feature = "dev-control")]
impl DraftProbe<'_> {
    /// `None` while the assistant is closed.
    pub(crate) fn measures(&self) -> Option<[usize; 3]> {
        let editor = self.editor.as_deref().filter(|editor| !editor.closed)?;
        let text = &editor.text;
        Some([
            text.text().chars().count(),
            text.segments().selected.chars().count(),
            text.text()[..text.cursor()].chars().count(),
        ])
    }
}

// Success, including a reply that arrives between two input frames, starts
// a fresh draft. A clipboard request made for the old draft dies with it.
fn reconcile(q: Res<Questions>, mut editor: ResMut<Editor>) {
    if !q.open {
        if !editor.closed {
            // Release the draft, undo stack and pending paste immediately.
            // The outgoing sheet keeps only what it already rendered.
            *editor = Editor {
                closed: true,
                ..default()
            };
        }
    } else if editor.closed
        || editor.text.text() != q.prompt
        || q.progress.is_some() && editor.edits.pending()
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
        *editor = Editor {
            text: TextBuffer::new(&q.prompt),
            ..default()
        };
    }
    held.set_if_neq(Held(q.open));
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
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
                    editor.edits.paste(clipboard.as_deref_mut());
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
            editor.edits.edit(&mut editor.text, |t| {
                insert(t, phrase.text(lang), q.limit());
            });
        }
        Action::Clear => editor.edits.edit(&mut editor.text, TextBuffer::clear),
        Action::Quote => {
            let Some(answer) = &q.answer else { return };
            let quote = super::conversation::clip(answer, 128);
            editor.edits.edit(&mut editor.text, |t| {
                insert(t, &format!("«{quote}» "), q.limit());
            });
        }
        _ => return,
    }
    editor.edits.cancel();
    sync(q, &editor.text);
}

// The field, buttons and meter update in place. Removing a previous error
// also removes its paragraph; that changes the structure of the sheet.
fn sync_edit(q: &mut ResMut<Questions>, text: &TextBuffer) {
    if q.prompt == text.text() {
        return;
    }
    if q.error.is_some() {
        q.set_changed();
    }
    sync(q.bypass_change_detection(), text);
}

fn sync(q: &mut Questions, text: &TextBuffer) {
    if q.prompt != text.text() {
        text.text().clone_into(&mut q.prompt);
        q.error = None;
    }
}

#[allow(clippy::too_many_arguments)] // Bevy system parameters
fn keys(
    mut q: ResMut<Questions>,
    mut editor: ResMut<Editor>,
    mut typed: MessageReader<KeyboardInput>,
    codes: Res<ButtonInput<KeyCode>>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    desk: Option<Res<crate::report::ReportDesk>>,
    settings: Option<Res<ClientSettings>>,
    lines: entry::Lines<Editor>,
    soft: Option<ResMut<crate::softkeys::SoftKeyboard>>,
) {
    if !q.open || desk.is_some_and(|d| d.holds_keyboard()) {
        typed.clear();
        return;
    }
    let command = crate::shellkit::keys::command_held(&codes);
    if editor.edits.pending() && q.progress.is_none() {
        let editor = &mut *editor;
        editor.edits.poll(&mut editor.text, q.limit());
        sync_edit(&mut q, &editor.text);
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
        if key.logical_key == Key::Enter {
            if !key.repeat {
                act(&mut q, Action::Ask);
            }
            break;
        }
        if key.logical_key == Key::Tab || lines.navigate(&mut editor, key, &codes) {
            continue;
        }
        let editor = &mut *editor;
        editor.edits.key(
            &mut editor.text,
            key,
            &codes,
            clipboard.as_deref_mut(),
            q.limit(),
        );
        sync_edit(&mut q, &editor.text);
    }
    if let Some(mut soft) = soft
        && q.open
        && q.progress.is_none()
    {
        let kind = baylee_client_core::lobby::FieldKind::Message;
        soft.serve(crate::softkeys::Place::Assistant, kind, &editor.text);
    }
}

#[derive(Component)]
struct Root;

#[derive(Component, PartialEq, Eq)]
struct Context(u32, bool, bool);

// Only these two controls can change shape when typing the first letter
// or clearing the last one. Keep the answer, editor and scroll list mounted.
#[derive(Component)]
enum DraftControl {
    Shortcuts { empty: bool },
    Submit { blank: bool },
}

fn shortcuts(commands: &mut Commands, kit: Kit, q: &Questions) -> Entity {
    let empty = q.prompt.is_empty();
    let row = insights::shortcuts(commands, kit, empty, q.answer.is_some());
    commands
        .entity(row)
        .insert(DraftControl::Shortcuts { empty });
    row
}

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
    controls: Query<(Entity, &ChildOf, &DraftControl)>,
    children: Query<&Children>,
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
    if !q.is_changed() && !roots.is_empty() && *previous == Some(view) {
        if !editor.is_changed() || q.progress.is_some() {
            return;
        }
        let Some(fonts) = fonts else { return };
        for (old, parent, control) in &controls {
            let build = match control {
                DraftControl::Shortcuts { empty } if *empty != q.prompt.is_empty() => shortcuts,
                DraftControl::Submit { blank } if *blank != q.prompt.trim().is_empty() => submit,
                _ => continue,
            };
            if let Ok(siblings) = children.get(parent.parent())
                && let Some(index) = siblings[..].iter().position(|&child| child == old)
            {
                let kit = crate::report::form::kit_for(&fonts, size, input, lang, ui);
                let new = build(&mut commands, kit, &q);
                commands
                    .entity(parent.parent())
                    .insert_children(index, &[new]);
                commands.entity(old).try_despawn();
            }
        }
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
    let sheet = sheet(&mut commands, kit, &q, (context, offset));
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

#[derive(Component)]
struct Meter {
    lang: Lang,
    count: Entity,
    fill: Entity,
    rail: Entity,
}

fn reading(q: &Questions, lang: Lang) -> (String, Val, Color) {
    let length = q.sending().chars().count();
    let limit = q.limit();
    let count = Phrase::AssistCount.fill(lang, &[&length.to_string(), &limit.to_string()]);
    let ink = if length >= limit {
        tokens::GOLD
    } else {
        tokens::READY
    };
    let width = percent(f32::from(
        u16::try_from(100 * length.min(limit) / limit).unwrap_or(100),
    ));
    (count, width, ink)
}

fn readings(
    q: Res<Questions>,
    editor: Res<Editor>,
    mut meters: Query<(&Meter, &mut BorderColor)>,
    mut labels: Query<&mut Text>,
    mut nodes: Query<&mut Node>,
    mut colors: Query<&mut BackgroundColor>,
    mut last: Local<u64>,
) {
    if !q.open || q.progress.is_some() || !editor.is_changed() || *last == editor.text.revision() {
        return;
    }
    *last = editor.text.revision();
    for (meter, mut border) in &mut meters {
        let (count, width, ink) = reading(&q, meter.lang);
        if let Ok(mut label) = labels.get_mut(meter.count)
            && label.0 != count
        {
            label.0 = count;
        }
        if let Ok(mut node) = nodes.get_mut(meter.fill)
            && node.width != width
        {
            node.width = width;
        }
        if let Ok(mut color) = colors.get_mut(meter.fill) {
            color.set_if_neq(BackgroundColor(ink));
        }
        if let Ok(mut color) = colors.get_mut(meter.rail) {
            color.set_if_neq(BackgroundColor(ink.with_alpha(0.20)));
        }
        border.set_if_neq(BorderColor::all(ink.with_alpha(0.42)));
    }
}

fn field(commands: &mut Commands, kit: Kit, q: &Questions) -> Entity {
    let panel = surfaces::panel(commands, kit, percent(100));
    let words = if q.progress.is_some() {
        paragraph(commands, kit, q.sending(), false)
    } else {
        let field = entry::view::<Editor>(
            commands,
            crate::hud::tf(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            entry::Said {
                text: &q.prompt,
                hint: hint(q).text(kit.lang()),
                ink: tokens::INK,
                muted: tokens::MUTED,
            },
            true,
            Node {
                width: percent(100),
                height: px(kit.m.text * 5. + 20.),
                flex_shrink: 0.,
                padding: UiRect::axes(px(12), px(8)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
        );
        commands.entity(field).insert((
            motion::Draft,
            BackgroundColor(tokens::CONTROL),
            BorderColor::all(tokens::ACCENT.with_alpha(0.6)),
        ));
        field
    };
    let (count, width, ink) = reading(q, kit.lang());
    let counter = surfaces::prose(commands, kit, &count, true);
    let fill = commands
        .spawn((
            Node {
                width,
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
        .insert((
            BorderColor::all(ink.with_alpha(0.42)),
            Meter {
                lang: kit.lang(),
                count: counter,
                fill,
                rail,
            },
        ))
        .add_child(words);
    if q.progress.is_none() {
        let shortcuts = shortcuts(commands, kit, q);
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

fn sheet(commands: &mut Commands, kit: Kit, q: &Questions, marker: impl Bundle) -> Entity {
    let lang = kit.lang();
    let mut body = Vec::new();
    if let Some(answer) = &q.answer
        && q.progress.is_none()
    {
        body.push(links::response(commands, kit, q, answer));
        body.push(field(commands, kit, q));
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
        body.push(field(commands, kit, q));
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
    let button = controls::button_with_icon(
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
    );
    commands
        .entity(button)
        .insert(DraftControl::Submit { blank });
    button
}

#[cfg(test)]
mod tests;
