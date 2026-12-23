//! The host's assistant at the table (`docs/client.md` §"The assistant at
//! the table"): the host says what the room should be, Central answers with
//! steps of a closed list, and this shows them as lines the host accepts,
//! leaves out, refuses or says more about.
//!
//! What a line does and whether it can is worked out in
//! [`baylee_client_core::roomplan`]. Here are the asking, the card
//! ([`draw`]) and the presses one after the other ([`run`]), each through
//! the handler the host's own press goes through. Nothing in an answer
//! reaches the room without the host's Accept.
//!
//! A Central that does not know this question leaves the assistant as it was
//! ([`super::presets`]).

mod draw;
mod facts;
mod run;
mod words;

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::roomplan::Facts;
pub(super) use draw::{hint, panel};
use facts::{Known, Reads, facts, table};
use run::{Done, Run};
pub(in crate::lobby) use run::{heard, said, stop, tend};

use baylee_client_core::assistant::steps::{Step, Steps};
use baylee_client_core::assistant::{Ask, Task};
use baylee_client_core::roomplan::{self, Names, Proposal, Table};

/// A control of the assistant's card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Press {
    /// Words that need no model: straight to the card.
    Example(u8),
    /// Take a line in or out.
    Line(u8),
    Accept,
    Refuse,
    /// No further press.
    Stop,
    /// The room as it was.
    Undo,
    /// Put what was done away.
    Away,
}

/// Where the host's words have got to.
#[derive(Default)]
enum Stage {
    #[default]
    Idle,
    /// Lines to look at.
    Review(Box<Proposal>),
    /// Refused; the next words are told so.
    Refused(Box<Proposal>),
    /// Presses under way.
    Running(Box<Run>),
    /// What came of them.
    Done(Box<Done>),
}

/// What an ask was about, until its answer comes.
struct Asked {
    table: Table,
    names: Names,
    prompts: Vec<String>,
}

/// The assistant's side of one room. It outlives its sheet, so that what it
/// did can still be taken back when the sheet is opened again.
#[derive(Default)]
pub(in crate::lobby) struct State {
    /// The room and the session this is about.
    room: Option<(String, u64)>,
    stage: Stage,
    asked: Option<Asked>,
    /// The room changed under the lines since the host last pressed one.
    changed: bool,
    known: Known,
    reads: Reads,
    /// What the lines were last held to, for the names of decks and models.
    facts: Facts,
}

impl State {
    /// Whether presses are under way.
    pub(in crate::lobby) fn running(&self) -> bool {
        matches!(self.stage, Stage::Running(_))
    }

    /// The answer on its way is wanted no more.
    pub(super) fn call_off(&mut self) {
        self.asked = None;
    }

    fn proposal(&self) -> Option<&Proposal> {
        match &self.stage {
            Stage::Review(proposal) => Some(proposal),
            _ => None,
        }
    }
}

/// Whether the host's words become steps. A Central that answers a room's
/// question but not with steps is an older one and is asked as before;
/// without any Central the examples still work.
pub(super) fn stepped(state: &LobbyState) -> bool {
    let core = &state.assist.core;
    core.offered(Task::RoomSteps)
        || !core.offered(Task::Room)
        // What is on the card is brought to its end there.
        || !matches!(state.room_steps.stage, Stage::Idle)
}

/// The room and session the host is in.
fn here(state: &LobbyState) -> Option<(String, u64)> {
    Some((host_game(state)?.id.clone(), state.lobby.session_serial()))
}

/// Everything about the last room goes once another is entered.
fn enter(state: &mut LobbyState) -> bool {
    let here = here(state);
    if state.room_steps.room != here {
        state.room_steps = State {
            room: here,
            ..State::default()
        };
    }
    state.room_steps.room.is_some()
}

/// Sends the words with the room in numbers. True where they went out.
pub(super) fn send(state: &mut LobbyState, words: &str) -> bool {
    if !enter(state) || state.room_steps.running() {
        return false;
    }
    let Some(table) = table(state) else {
        return false;
    };
    let facts = facts(state);
    let last = match &state.room_steps.stage {
        Stage::Review(proposal) => Some((&**proposal, false)),
        Stage::Refused(proposal) => Some((&**proposal, true)),
        _ => None,
    };
    let (ask, names) = roomplan::ask(words, &table, &facts, last);
    let earlier = ask.earlier.as_ref();
    let mut prompts = earlier.map_or_default(|earlier| earlier.prompts.clone());
    prompts.push(words.to_owned());
    if !state.assist.send(Task::RoomSteps, Ask::RoomSteps(ask)) {
        return false;
    }
    state.room_steps.asked = Some(Asked {
        table,
        names,
        prompts,
    });
    true
}

/// The answer, held to the ask by the SDK already, becomes lines.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn land(state: &mut LobbyState, steps: &Steps) {
    let Some(asked) = state.room_steps.asked.take() else {
        return;
    };
    propose(state, asked, steps);
}

fn propose(state: &mut LobbyState, asked: Asked, steps: &Steps) {
    let Some(now) = table(state) else {
        return;
    };
    let mut known = facts(state);
    known.cards = facts::cards(state, steps);
    known.seed = facts::seed();
    let mut proposal = Proposal::new(
        asked.table,
        known.clone(),
        asked.names,
        asked.prompts,
        steps,
    );
    state.room_steps.facts = known.clone();
    state.room_steps.changed = proposal.look_again(now, known);
    state.room_steps.known = Known::of(state);
    if proposal.lines.is_empty() {
        state.room_steps.stage = Stage::Idle;
        state.starts.problem = Some(Phrase::RoomStepsNothing);
        return;
    }
    state.room_steps.stage = Stage::Review(Box::new(proposal));
    state.starts.problem = None;
    state.lobby.set_field(Field::RoomAssist, "");
}

/// The examples: a chip, the words it stands for, and their steps, which
/// need no model.
fn examples(state: &LobbyState) -> Vec<(Phrase, Phrase, Vec<Step>)> {
    let Some(table) = table(state) else {
        return Vec::new();
    };
    let mut all = Vec::new();
    let seats = || 1..=u8::try_from(table.chairs.len()).unwrap_or(8);
    let mut sides: Vec<u8> = table.chairs.iter().map(|chair| chair.team).collect();
    sides.sort_unstable();
    sides.dedup();
    if table.places.is_some() && sides.iter().filter(|side| **side > 0).count() > 1 {
        all.push((
            Phrase::RoomStepsTurns,
            Phrase::RoomStepsTurnsWords,
            vec![Step::SpreadTeams {}],
        ));
    } else if table.chairs.len() > 2 {
        all.push((
            Phrase::RoomStepsTeams,
            Phrase::RoomStepsTeamsWords,
            vec![Step::Teams {
                teams: seats().map(|seat| 2 - seat % 2).collect(),
            }],
        ));
    }
    let free: Vec<u8> = seats()
        .zip(&table.chairs)
        .filter(|(_, chair)| chair.kind == roomplan::Kind::Nobody)
        .map(|(seat, _)| seat)
        .collect();
    if !free.is_empty() && !table.local {
        all.push((
            Phrase::RoomStepsFill,
            Phrase::RoomStepsFillWords,
            vec![
                Step::House {
                    seats: free.clone(),
                    level: Some(4),
                },
                Step::Decks {
                    seats: free,
                    named: Vec::new(),
                    fitting: 3,
                },
            ],
        ));
    }
    all.push((
        Phrase::RoomStepsQuick,
        Phrase::RoomStepsQuickWords,
        vec![Step::Rules {
            game: None,
            life: Some(30),
            mulligans: Some(1),
            loops: None,
        }],
    ));
    all
}

pub(super) fn handle(press: Press, state: &mut LobbyState, scroll: &mut Scrolled) {
    if !enter(state) {
        return;
    }
    match press {
        Press::Example(at) => {
            let Some((_, words, steps)) = examples(state).into_iter().nth(usize::from(at)) else {
                return;
            };
            if state.room_steps.running() || presets::pending(state) {
                return;
            }
            let Some(table) = table(state) else {
                return;
            };
            let asked = Asked {
                table,
                names: Names::default(),
                prompts: vec![words.text(state.lobby.lang()).to_owned()],
            };
            propose(state, asked, &Steps { steps });
            scroll.set(List::ChairSheet, 0.);
        }
        Press::Line(at) => {
            state.room_steps.changed = false;
            if let Stage::Review(proposal) = &mut state.room_steps.stage {
                proposal.toggle(usize::from(at));
            }
        }
        Press::Accept => {
            if let Stage::Review(proposal) = &state.room_steps.stage
                && hold(state).is_none()
            {
                let run = Run::accept(proposal);
                run_it(state, scroll, run);
            }
        }
        Press::Refuse => {
            if let Stage::Review(proposal) = std::mem::take(&mut state.room_steps.stage) {
                state.room_steps.stage = Stage::Refused(proposal);
                state.lobby.focus_on(Field::RoomAssist);
            }
        }
        Press::Stop => stop(state),
        Press::Undo => {
            if let Stage::Done(done) = &state.room_steps.stage
                && let Some(run) = run::back(state, done)
            {
                run_it(state, scroll, run);
            }
        }
        Press::Away => state.room_steps.stage = Stage::Idle,
    }
}

/// The room is in no other editor while presses are under way.
fn run_it(state: &mut LobbyState, scroll: &mut Scrolled, run: Run) {
    state.room_target = None;
    state.room_detail = None;
    state.room_steps.stage = Stage::Running(Box::new(run));
    state.lobby.park_caret();
    scroll.set(List::ChairSheet, 0.);
}

/// Why the lines cannot be accepted now.
fn hold(state: &LobbyState) -> Option<Phrase> {
    let proposal = state.room_steps.proposal()?;
    if state.lobby.room_dirty() {
        Some(Phrase::RoomStepsDraft)
    } else if presets::pending(state) {
        Some(Phrase::RoomStepsAsking)
    } else if !proposal.ready() {
        // Two of them may take each other back.
        let any = proposal.lines.iter().any(roomplan::Line::counts);
        Some(if any {
            Phrase::RoomStepsNoEffect
        } else {
            Phrase::RoomStepsNoLine
        })
    } else if state.team_batch.is_some() {
        Some(Phrase::ArrangingTable)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
