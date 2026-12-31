//! The assistant over the Create-table form (`docs/client/assistant.md`
//! §"The assistant"): words into the table's settings. The prompt stands
//! at the top of the form; the answer fills only the fields it decides,
//! each marked until the player changes it, a field the player changed
//! while the job ran keeps the player's value, and one press puts the
//! whole form back as it was. A table's password is never in an answer.

use super::super::{LobbyState, play::values};
use baylee_client_core::Field;
use baylee_client_core::assistant::{FilledSet, TableAsked, TableLoops, TablePlan, Task};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::play::TableDraft;

/// The form's side of the assistant.
#[derive(Default)]
pub(crate) struct Surface {
    /// The form when the job was asked.
    asked: Option<TableAsked>,
    /// The words the last ask carried: a sentence it left goes once the
    /// prompt holds other words.
    words: Option<String>,
    /// The fields the last answer filled, marked until the player changes
    /// them or the form closes.
    pub(crate) marks: FilledSet,
    /// The last answer's line, with Undo, until Undo or the next ask.
    pub(crate) landed: Option<Landed>,
    /// The form as the marks were set, to tell which field the player
    /// changed since.
    marked: Option<(TableDraft, String)>,
    /// The app's clock when the last answer landed, for the fields' wash.
    pub(crate) landed_at: Option<f64>,
}

impl Surface {
    /// Whether something of the form's side waits to be let go.
    pub(super) const fn busy(&self) -> bool {
        self.asked.is_some()
            || self.words.is_some()
            || self.landed.is_some()
            || !self.marks.is_empty()
    }
}

/// An answer that filled the form.
pub(crate) struct Landed {
    /// The form before it.
    before: (TableDraft, String),
}

/// Whether the form is up for a new table: the assistant does not edit a
/// room that is open.
pub(crate) fn here(state: &LobbyState) -> bool {
    state
        .play
        .sheet
        .as_ref()
        .is_some_and(|(_, editing)| !editing)
}

/// An older Central cannot propose a loop policy. Accept an exact field
/// command locally until that server is upgraded. Never scan a sentence
/// for fragments (for example a quoted table name or a negated request).
fn loop_command(prompt: &str, lang: Lang) -> Option<TableLoops> {
    let words = prompt
        .trim_end_matches(['.', '!'])
        .replace([':', '='], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let field = Phrase::CreateLoops.text(lang).to_lowercase();
    for (label, policy) in [
        (Phrase::TableLoopsOff, TableLoops::Off),
        (Phrase::TableLoopsDraw, TableLoops::Draw),
        (Phrase::TableLoopsBreak, TableLoops::Break),
    ] {
        let value = label.text(lang).to_lowercase();
        if words == format!("{field} {value}") {
            return Some(policy);
        }
    }
    match words.as_str() {
        "schleifen aus" | "schleifenerkennung aus" | "loops off" | "disable loop detection" => {
            Some(TableLoops::Off)
        }
        "schleife unterbrechen"
        | "schleifen unterbrechen"
        | "endlosschleifen unterbrechen"
        | "break loops"
        | "break infinite loops" => Some(TableLoops::Break),
        "schleifen unentschieden"
        | "bei endlosschleifen unentschieden"
        | "draw on loops"
        | "draw on infinite loops" => Some(TableLoops::Draw),
        _ => None,
    }
}

/// Enter in the prompt, or its send glyph: the words go with the form's
/// clocks.
pub(crate) fn send(state: &mut LobbyState) {
    let Some((draft, _)) = state.play.sheet.as_ref().filter(|_| here(state)) else {
        return;
    };
    let prompt = state.lobby.field(Field::TableAssist).trim().to_string();
    if prompt.is_empty() {
        return;
    }
    let clocks = state.lobby.clocks();
    let asked = TableAsked::new(draft, state.lobby.field(Field::RoomName), &clocks);
    let negotiated = state.assist.core.offered(Task::TableLoops);
    if !negotiated
        && state.assist.core.hold(Task::Table).is_none()
        && let Some(rule) = loop_command(&prompt, state.lobby.lang())
    {
        state.assist.core.unsay(Task::Table);
        state.assist.asks = true;
        state.assist.table.words = Some(prompt);
        state.assist.table.asked = Some(asked);
        land(
            state,
            &TablePlan {
                loops: Some(rule),
                ..TablePlan::default()
            },
        );
        return;
    }
    let ask = asked.ask(&prompt, state.lobby.lang(), &clocks, negotiated);
    let sent = state.assist.send(Task::Table, ask);
    // Sent or held, a sentence it leaves goes once the words change.
    state.assist.table.words = Some(prompt);
    if sent {
        state.assist.table.asked = Some(asked);
        state.assist.table.landed = None;
        state.assist.table.marks = FilledSet::default();
        state.assist.table.marked = None;
    }
}

/// "Cancel": the job is called off; the words and the form stay.
pub(crate) fn cancel(state: &mut LobbyState) {
    state.assist.call_off(Task::Table);
}

/// The answer came: it fills the form, if the form is still up.
pub(super) fn land(state: &mut LobbyState, plan: &TablePlan) {
    let Some(asked) = state.assist.table.asked.take() else {
        return;
    };
    if state.assist.table.words.as_deref() != Some(state.lobby.field(Field::TableAssist).trim()) {
        return;
    }
    if !values::read(state) {
        return;
    }
    let name = state.lobby.field(Field::RoomName).to_string();
    let clocks = state.lobby.clocks();
    let Some((draft, false)) = state.play.sheet.as_mut() else {
        return;
    };
    let before = (draft.clone(), name.clone());
    let (filled, renamed) = asked.fill(plan, draft, &name, &clocks);
    if filled.is_empty() {
        state.assist.core.said = Some((Task::Table, Phrase::AssistUnreadable));
        return;
    }
    let after = draft.clone();
    if let Some(renamed) = &renamed {
        state.lobby.set_field(Field::RoomName, renamed);
    }
    state.lobby.set_field(Field::TableAssist, "");
    values::write_all(state);
    let surface = &mut state.assist.table;
    surface.marks = filled;
    surface.marked = Some((after, renamed.unwrap_or(name)));
    surface.landed = Some(Landed { before });
    surface.landed_at = Some(state.assist.now);
}

/// "Undo": the form as it was before the answer, marks gone.
pub(crate) fn undo(state: &mut LobbyState) {
    let Some(landed) = state.assist.table.landed.take() else {
        return;
    };
    if let Some((draft, false)) = state.play.sheet.as_mut() {
        let (before, name) = landed.before;
        *draft = before;
        state.lobby.set_field(Field::RoomName, &name);
        values::write_all(state);
    }
    state.assist.table.marks = FilledSet::default();
    state.assist.table.marked = None;
}

/// A mark goes once the player changes its field; everything goes with
/// the form.
pub(crate) fn settle(state: &mut LobbyState) {
    use baylee_client_core::assistant::Filled;
    if !here(state) {
        if state.assist.core.running(Task::Table) {
            state.assist.call_off(Task::Table);
        }
        let surface = &mut state.assist.table;
        surface.asked = None;
        surface.words = None;
        surface.landed = None;
        surface.marks = FilledSet::default();
        surface.marked = None;
        return;
    }
    let typed = state
        .assist
        .table
        .words
        .as_ref()
        .is_some_and(|words| state.lobby.field(Field::TableAssist).trim() != words);
    if typed {
        cancel(state);
        state.assist.table.asked = None;
        state.assist.table.words = None;
        state.assist.core.unsay(Task::Table);
    }
    let Some((marked, marked_name)) = state.assist.table.marked.as_ref() else {
        return;
    };
    let Some((draft, _)) = state.play.sheet.as_ref() else {
        return;
    };
    let name = state.lobby.field(Field::RoomName);
    let changed = [
        (
            Filled::Template,
            draft.kind != marked.kind
                || draft.rules != marked.rules
                || draft.mixed != marked.mixed
                || draft.modes != marked.modes,
        ),
        (Filled::Players, draft.players != marked.players),
        (Filled::Life, draft.life != marked.life),
        (Filled::Mulligans, draft.mulligans != marked.mulligans),
        (Filled::Loops, draft.loop_policy != marked.loop_policy),
        (Filled::Clock, draft.clock != marked.clock),
        (Filled::Spectators, draft.spectators != marked.spectators),
        (Filled::Name, name != marked_name),
    ];
    let mut marks = state.assist.table.marks;
    for (field, moved) in changed {
        if moved {
            marks.remove(field);
        }
    }
    state.assist.table.marks = marks;
}
