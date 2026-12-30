//! The assistant atop the Create-table form (`docs/client.md` §"The
//! assistant"): the prompt, the row under it, and the line an answer left
//! with Undo; and the marks on the fields an answer filled, which stay
//! until the player changes the field or the form closes. Only a new table
//! is described this way: a room that is open keeps its own settings.

#[allow(clippy::wildcard_imports)] // the Play screen's own vocabulary
use super::*;
use crate::lobby::assistant::{Action, draw};
use baylee_client_core::assistant::{COUNT_FROM, Filled, MAX_PROMPT_CHARS, Task};

/// Whether the form shows the assistant: the form is for a new table. It
/// is live where Central offers tables, and drawn off where it does not
/// ([`off`]).
pub(super) const fn shown(editing: bool) -> bool {
    !editing
}

/// Whether the prompt is unfolded over the questions: the player opened it,
/// or it has something to say.
pub(super) fn open(state: &LobbyState) -> bool {
    let assist = &state.assist;
    assist.off(Task::Table).is_none()
        && (state.play.assist
            || assist.core.running(Task::Table)
            || assist.table.landed.is_some()
            || !state.lobby.field(Field::TableAssist).trim().is_empty())
}

/// "Fill the table" in the page's head: it unfolds the prompt, and folds it
/// again.
pub(super) fn button(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    use crate::shellkit::controls::{self, Live, Weight};
    let lang = kit.lang();
    if let Some(why) = state.assist.off(Task::Table) {
        return off(commands, kit, lang, why);
    }
    let button = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::ASSIST,
        Phrase::AssistFillTable.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        Press::Play(PlayPress::Assistant),
    );
    orders::stop(commands, button, &orders::CREATE, "assist-open");
    button
}

/// The assistant where Central offers no tables: one button drawn off,
/// its tooltip saying why (no Central account, or a Central that does not
/// offer it now).
fn off(commands: &mut Commands, kit: Kit, lang: Lang, why: Phrase) -> Entity {
    use crate::shellkit::controls::{self, Live, Weight};
    let button = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::ASSIST,
        Phrase::AssistFillTable.text(lang),
        Weight::Secondary,
        Live::No(why.text(lang)),
        None,
        Press::Assist(Action::Nothing),
    );
    orders::stop(commands, button, &orders::CREATE, "assist-open");
    commands
        .entity(button)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.align_self = AlignSelf::FlexStart;
        });
    button
}

/// The prompt, the row under it, the privacy sentence on first use, and
/// the line an answer left.
pub(super) fn block(
    commands: &mut Commands,
    state: &LobbyState,
    metrics: Metrics,
    kit: Kit,
) -> Entity {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let assist = &state.assist;
    let running = assist.core.running(Task::Table);
    let column = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let buffer = lobby.buffer(Field::TableAssist);
    let typed = !buffer.text().trim().is_empty();
    let prompt = text_field(
        commands,
        kit.fonts,
        metrics,
        "",
        &FieldLook {
            buffer,
            focused: lobby.focus() == Field::TableAssist,
            mask: None,
            press: Press::Shared(SharedPress::Focus(Field::TableAssist)),
            lead: Some(crate::hud::glyph::ASSIST),
            hint: Some(Phrase::AssistTableHint.text(lang)),
            tail: Some(FieldTail {
                glyph: crate::hud::glyph::SEND,
                press: Press::Assist(Action::Send(Task::Table)),
                lit: typed && !running,
            }),
        },
    );
    orders::field(commands, prompt, &orders::CREATE, "assist");
    commands.entity(column).add_child(prompt);
    let count = buffer.text().chars().count();
    if count >= COUNT_FROM {
        let counter = parts::line(
            commands,
            kit,
            &Phrase::AssistCount.fill(lang, &[&count.to_string(), &MAX_PROMPT_CHARS.to_string()]),
            kit.m.small,
            tokens::MUTED,
        );
        commands.entity(counter).insert(Node {
            align_self: AlignSelf::FlexEnd,
            ..default()
        });
        commands.entity(column).add_child(counter);
    }

    let meta = draw::meta_row(
        commands,
        kit,
        assist,
        lang,
        Task::Table,
        Some((orders::CREATE.name, "assist-tiers")),
    );
    if running {
        let cancel = crate::buildui::link(
            commands,
            kit,
            Phrase::AssistCancel.text(lang),
            Press::Assist(Action::Cancel(Task::Table)),
        );
        orders::stop(commands, cancel, &orders::CREATE, "assist-cancel");
        commands.entity(meta).add_child(cancel);
    }
    commands.entity(column).add_child(meta);
    if !running && let Some(privacy) = assist.privacy(lang) {
        let said = draw::wrapped(commands, kit, &privacy);
        commands.entity(column).add_child(said);
    }

    if assist.table.landed.is_some() {
        let row = parts::row(commands, kit, false);
        commands.entity(row).entry::<Node>().and_modify(|mut n| {
            n.width = percent(100);
        });
        let mark = mark_glyph(commands, kit);
        // A model can quote directives from pasted text. Only the client
        // writes the message next to the confirmation controls.
        let note = draw::wrapped(commands, kit, Phrase::AssistTableFilled.text(lang));
        let undo = crate::buildui::link(
            commands,
            kit,
            Phrase::AssistUndo.text(lang),
            Press::Assist(Action::Undo(Task::Table)),
        );
        orders::stop(commands, undo, &orders::CREATE, "assist-undo");
        commands.entity(row).add_children(&[mark, note, undo]);
        commands.entity(column).add_child(row);
    }
    column
}

/// Whether the last answer filled `field` and the player has not changed it.
pub(super) fn marked(state: &LobbyState, field: Filled) -> bool {
    state.assist.table.marks.has(field)
}

/// The assistant's small mark, in the accent, which says on hover who set
/// the field.
fn mark_glyph(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Text::new(crate::hud::glyph::ASSIST.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.9),
            TextColor(tokens::ACCENT),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The assistant's mark as a field's caption wears it: hovered, it says
/// who set the field.
pub(super) fn mark(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let mark = mark_glyph(commands, kit);
    commands.entity(mark).insert(Pickable::default());
    controls::attach_tooltip(commands, mark, kit, Phrase::AssistMarked.text(lang));
    mark
}

/// A form row's caption (`lobby::form::row_with`), followed by the mark
/// when the last answer filled the row's field.
pub(super) fn caption(
    commands: &mut Commands,
    kit: Kit,
    lang: Lang,
    text: &str,
    marked: bool,
) -> Vec<Entity> {
    let mut caption = vec![crate::lobby::form::caption(commands, kit, text)];
    if marked {
        caption.push(mark(commands, kit, lang));
    }
    caption
}
