//! A host may prepare positions for one chair, a selection or the whole
//! table. The player chooses the recipients locally. Central gets only
//! the explicit prompt. Even a checked answer only produces a preview.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::{
    assistant::{self as ai, Ask, TableAsk, Task},
    lobby::{GameSeat, room::StartChange},
};
use baylee_core::preset::RoomSetup;
mod draw;
mod host;
pub(super) use draw::{editor, prompt};
pub(in crate::lobby) use host::confirm;

impl State {
    pub(super) fn host_mode(&self) -> bool {
        self.mode == Mode::Host
    }
    pub(in crate::lobby) fn open(&self) -> bool {
        self.room.is_some()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    Host,
    #[default]
    Rules,
    Cards,
    Find,
}
impl Mode {
    fn task(self) -> Task {
        match self {
            Self::Host => Task::Room,
            Self::Rules => Task::Table,
            Self::Cards => Task::Deck,
            Self::Find => Task::Search,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Host,
    Example(u8),
    Confirm,
    Open(Option<u8>),
    Close,
    Target(u8),
    All,
    Team(u8),
    Mode(Mode),
    Life(i32),
    Lands,
    Reset,
    Copy(u8),
    Find(usize),
    Local,
    Send,
    Cancel,
    Take,
    Undo,
}

#[derive(Default)]
pub(in crate::lobby) struct State {
    room: Option<(String, u64)>,
    roster: Vec<GameSeat>,
    mask: u8,
    mode: Mode,
    suggestion: Option<host::Suggestion>,
    request: Option<Request>,
    result_prompt: Option<String>,
    preview: Option<Proposal>,
    undo: Option<Proposal>,
    found: Vec<(usize, String)>,
    pub(super) problem: Option<Phrase>,
}

struct Request {
    prompt: String,
    task: Task,
    /// What the form held when the assistant was asked: its answer lands on
    /// nothing else. A browser has no assistant to answer.
    #[cfg(not(target_arch = "wasm32"))]
    asked: AskedOf,
}

/// The form an assistant's answer is for.
#[cfg(not(target_arch = "wasm32"))]
struct AskedOf {
    revision: Option<u64>,
    before: RoomSetup,
    chairs: usize,
    mask: u8,
}

struct Proposal {
    before: RoomSetup,
    after: RoomSetup,
    chairs: usize,
    mask: u8,
}

fn everyone(chairs: usize) -> u8 {
    u8::MAX >> (8 - chairs.min(8)).min(7)
}

pub(in crate::lobby) fn here(state: &LobbyState) -> bool {
    !state.room_away
        && state.play.sheet.is_none()
        && matches!(state.lobby.screen(), Screen::Table)
        && state.starts.room.as_ref().is_some_and(|(id, serial)| {
            *serial == state.lobby.session_serial() && host_game(state).is_some_and(|g| g.id == *id)
        })
}

/// What the sheet's words are asked as. The host's go out as steps where
/// Central answers with steps ([`assist`]).
pub(super) fn task(state: &LobbyState) -> Task {
    if stepped(state) {
        Task::RoomSteps
    } else {
        state.starts.mode.task()
    }
}

fn stepped(state: &LobbyState) -> bool {
    state.starts.host_mode() && assist::stepped(state)
}

pub(in crate::lobby) fn pending(state: &LobbyState) -> bool {
    state.starts.request.is_some()
}

pub(in crate::lobby) fn interrupt(state: &mut LobbyState) {
    if let Some(req) = state.starts.request.take() {
        state.assist.call_off(req.task);
        state.room_steps.call_off();
    }
    state.starts.preview = None;
    state.starts.suggestion = None;
    state.starts.result_prompt = None;
    state.starts.found.clear();
    state.starts.problem = None;
}

pub(in crate::lobby) fn close(state: &mut LobbyState) {
    if state.starts.room.is_none() {
        return;
    }
    interrupt(state);
    let task = task(state);
    state.assist.core.unsay(task);
    // Presses under way end with the one that is out.
    assist::stop(state);
    state.starts = State::default();
    state.lobby.set_field(Field::RoomAssist, "");
    if state.lobby.focus() == Field::RoomAssist {
        state.lobby.park_caret();
    }
}

pub(in crate::lobby) fn settle(state: &mut LobbyState) {
    if !here(state) {
        close(state);
        return;
    }
    // A seat can change hands without changing its starting position.
    // Readiness and deck changes alone do not invalidate a proposal.
    if let Some(game) = host_game(state) {
        let before = &state.starts.roster;
        let changed = before.len() != game.seats.len()
            || before
                .iter()
                .zip(&game.seats)
                .enumerate()
                .any(|(i, (a, b))| {
                    i < 8
                        && (state.starts.host_mode() || state.starts.mask & (1 << i) != 0)
                        && (a.player != b.player
                            || a.kind != b.kind
                            || a.ai != b.ai
                            || a.team != b.team
                            || a.taken != b.taken
                            || a.delegated_by != b.delegated_by)
                });
        if changed && stepped(state) {
            // The lines, and an answer on its way, are held to the room as
            // it is, each by itself.
            let roster = game.seats.clone();
            state.starts.mask = everyone(roster.len());
            state.starts.roster = roster;
        } else if changed {
            let roster = game.seats.clone();
            let had_preview = pending(state)
                || state.starts.preview.is_some()
                || state.starts.suggestion.is_some()
                || !state.starts.found.is_empty();
            interrupt(state);
            state.starts.mask &= everyone(roster.len());
            state.starts.roster = roster;
            if had_preview {
                state.starts.problem = Some(Phrase::StartChanged);
            }
        }
    }
    let prompt = state.lobby.field(Field::RoomAssist).trim();
    if state
        .starts
        .request
        .as_ref()
        .is_some_and(|req| !state.assist.core.running(req.task) || prompt != req.prompt)
        || state
            .starts
            .result_prompt
            .as_deref()
            .is_some_and(|p| p != prompt)
    {
        interrupt(state);
    }
}

fn preview(state: &mut LobbyState, change: &StartChange) {
    let Some(d) = state.lobby.room_draft() else {
        return;
    };
    let mask = state.starts.mask;
    state.starts.preview = change
        .preview(&d.setup, d.chairs, mask)
        .map(|after| Proposal {
            before: d.setup.clone(),
            after,
            chairs: d.chairs,
            mask,
        });
    state.starts.problem = state
        .starts
        .preview
        .is_none()
        .then_some(Phrase::StartInvalid);
}

fn stage(state: &mut LobbyState, undo: bool) {
    let Some((id, _)) = state.starts.room.as_ref() else {
        return;
    };
    let Some(mut p) = (if undo {
        state.starts.undo.take()
    } else {
        state.starts.preview.take()
    }) else {
        return;
    };
    if undo {
        std::mem::swap(&mut p.before, &mut p.after);
    }
    if !state
        .lobby
        .stage_start(id, p.chairs, &p.before, p.after.clone())
    {
        state.starts.problem = Some(Phrase::StartChanged);
        return;
    }
    state.starts.undo = (!undo).then_some(p);
    state.starts.preview = None;
    state.starts.problem = None;
    state.room_card_edit = None;
}

pub(in crate::lobby) fn send(state: &mut LobbyState) {
    if !here(state) || pending(state) {
        return;
    }
    let prompt = state.lobby.field(Field::RoomAssist).trim().to_owned();
    if prompt.is_empty() || state.starts.mask == 0 {
        return;
    }
    if state.starts.host_mode() && holds_a_password(state, &prompt) {
        state.starts.problem = Some(Phrase::RoomStepsPassword);
        return;
    }
    if stepped(state) {
        send_steps(state, prompt);
        return;
    }
    let Some(d) = state.lobby.room_draft() else {
        return;
    };
    let ask = match state.starts.mode {
        Mode::Host => Ask::Room(ai::RoomAsk {
            prompt: prompt.clone(),
            chairs: u8::try_from(d.chairs).unwrap_or_default(),
        }),
        Mode::Rules => Ask::Table(TableAsk {
            prompt: prompt.clone(),
            clocks: Vec::new(),
            levels: Vec::new(),
            loop_rules: false,
        }),
        Mode::Find => ai::search_ask(&prompt, ""),
        Mode::Cards => {
            let Some(ask) = ai::deck_ask(&prompt) else {
                return;
            };
            ask
        }
    };
    let task = state.starts.mode.task();
    if state.assist.send(task, ask) {
        state.starts.suggestion = None;
        state.starts.result_prompt = None;
        state.starts.problem = None;
        state.starts.preview = None;
        state.starts.found.clear();
        state.starts.request = Some(Request {
            prompt,
            task,
            #[cfg(not(target_arch = "wasm32"))]
            asked: AskedOf {
                revision: host::revision(state),
                before: d.setup.clone(),
                chairs: d.chairs,
                mask: state.starts.mask,
            },
        });
    }
}

/// Whether the host's words speak of a password or hold the room's. They
/// then stay here: no task of the assistant could set one anyway.
fn holds_a_password(state: &LobbyState, words: &str) -> bool {
    let typed = state.lobby.field(Field::RoomPassword);
    baylee_client_core::roomplan::speaks_of_a_password(words)
        || state.llm.told_in(words)
        || typed.chars().count() > 3 && words.contains(typed)
}

/// The host's words go out with the room in numbers.
fn send_steps(state: &mut LobbyState, prompt: String) {
    if !assist::send(state, &prompt) {
        return;
    }
    let Some(d) = state.lobby.room_draft() else {
        return;
    };
    state.starts.request = Some(Request {
        prompt,
        task: Task::RoomSteps,
        #[cfg(not(target_arch = "wasm32"))]
        asked: AskedOf {
            revision: host::revision(state),
            before: d.setup.clone(),
            chairs: d.chairs,
            mask: state.starts.mask,
        },
    });
}

fn search(state: &mut LobbyState, query: &str) -> bool {
    state.starts.found = state
        .lobby
        .starting_matches(query)
        .into_iter()
        .filter_map(|i| {
            state
                .lobby
                .builder()
                .card(i)
                .map(|c| (i, c.english_name.clone()))
        })
        .collect();
    !state.starts.found.is_empty()
}

pub(in crate::lobby) fn local(state: &mut LobbyState) {
    if !here(state) || pending(state) {
        return;
    }
    // These words have one way to go, and the sheet says where that is.
    if stepped(state) {
        send(state);
        return;
    }
    interrupt(state);
    let prompt = state.lobby.field(Field::RoomAssist).trim().to_owned();
    state.starts.result_prompt = Some(prompt.clone());
    let change = match state.starts.mode {
        Mode::Host => {
            state.starts.problem = Some(Phrase::HostHint);
            return;
        }
        Mode::Rules => prompt
            .parse::<i32>()
            .ok()
            .filter(|n| (1..=999).contains(n))
            .map(|life| StartChange::Rules {
                life: Some(life),
                mulligans: None,
                lands: false,
            }),
        Mode::Cards => state.lobby.starting_list(&prompt),
        Mode::Find => {
            if search(state, &prompt) {
                return;
            }
            None
        }
    };
    if let Some(change) = change {
        preview(state, &change);
    } else {
        state.starts.problem = Some(if state.starts.mode == Mode::Find {
            Phrase::StartNoResult
        } else {
            Phrase::StartLocalHint
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(in crate::lobby) fn land(state: &mut LobbyState, answer: &ai::Answer) {
    let Some(req) = state.starts.request.take() else {
        return;
    };
    if req.task == Task::RoomSteps {
        match answer {
            ai::Answer::RoomSteps(steps) if here(state) => assist::land(state, steps),
            _ => state.starts.problem = Some(Phrase::StartNoResult),
        }
        return;
    }
    if !here(state)
        || req.asked.mask != state.starts.mask
        || state.lobby.field(Field::RoomAssist).trim() != req.prompt
        || !state
            .lobby
            .room_draft()
            .is_some_and(|d| d.chairs == req.asked.chairs && d.setup == req.asked.before)
    {
        state.starts.problem = Some(Phrase::StartChanged);
        return;
    }
    state.starts.result_prompt = Some(req.prompt.clone());
    let change = match answer {
        ai::Answer::Room(plan) if req.task == Task::Room => {
            if host::revision(state) != req.asked.revision {
                state.starts.problem = Some(Phrase::StartChanged);
            } else if host::propose(state, plan).is_none() {
                state.starts.problem = Some(Phrase::HostUnavailable);
            }
            return;
        }
        ai::Answer::Table(plan) if req.task == Task::Table => {
            let lands = plan.template == Some(ai::TableTemplate::FiveLand);
            if plan.mulligans.is_some() && req.asked.mask != everyone(req.asked.chairs) {
                state.starts.problem = Some(Phrase::StartAllOnly);
                return;
            }
            (lands || plan.life.is_some() || plan.mulligans.is_some()).then_some(
                StartChange::Rules {
                    life: plan.life.map(i32::from),
                    mulligans: plan.mulligans,
                    lands,
                },
            )
        }
        ai::Answer::Deck(plan) if req.task == Task::Deck => {
            state.lobby.starting_cards(plan, &req.prompt)
        }
        ai::Answer::Search(plan) if req.task == Task::Search => {
            if let Some(query) = ai::filter(plan)
                && search(state, query)
            {
                return;
            }
            None
        }
        _ => None,
    };
    if let Some(change) = change {
        preview(state, &change);
    } else {
        state.starts.problem = Some(Phrase::StartNoResult);
    }
}

fn open(state: &mut LobbyState, action: Action, mailbox: &Mailbox, scroll: &mut Scrolled) {
    let Some(game) = host_game(state) else {
        return;
    };
    let n = game.seats.len();
    let all = everyone(n);
    let at = if let Action::Open(at) = action {
        at
    } else {
        None
    };
    let room = (game.id.clone(), state.lobby.session_serial());
    let roster = game.seats.clone();
    if at.is_some_and(|i| usize::from(i) >= n) {
        return;
    }
    interrupt(state);
    if state.starts.room.as_ref() != Some(&room) {
        state.starts = State::default();
    }
    state.starts.room = Some(room);
    state.starts.mode = if action == Action::Host {
        Mode::Host
    } else {
        Mode::Rules
    };
    state.starts.roster = roster;
    state.starts.mask = at.map_or(all, |i| 1 << i);
    state.place_picker = None;
    state.teams_edit = false;
    state.room_deck_seat = None;
    state.room_setup_seat = None;
    state.room_card_edit = None;
    state.lobby.park_caret();
    scroll.set(List::ChairSheet, 0.);
    let request = state.lobby.pool_for_the_table();
    dispatch(state, mailbox, request);
}

pub(in crate::lobby) fn handle(
    action: Action,
    state: &mut LobbyState,
    mailbox: &Mailbox,
    scroll: &mut Scrolled,
) {
    settle(state);
    let Some(game) = host_game(state) else {
        return;
    };
    let n = game.seats.len();
    let all = everyone(n);
    if let Action::Open(_) | Action::Host = action {
        open(state, action, mailbox, scroll);
        return;
    }
    if !here(state) {
        return;
    }
    match action {
        Action::Example(i) => {
            if state.starts.host_mode()
                && let Some((_, text, plan)) =
                    host::examples(state, game).into_iter().nth(usize::from(i))
            {
                interrupt(state);
                state.lobby.set_field(Field::RoomAssist, &text);
                state.lobby.focus_on(Field::RoomAssist);
                state.starts.result_prompt = Some(text);
                if host::propose(state, &plan).is_none() {
                    state.starts.problem = Some(Phrase::HostUnavailable);
                }
            }
        }
        Action::Close => close(state),
        Action::Local => local(state),
        Action::Send => send(state),
        Action::Take => stage(state, false),
        Action::Undo => stage(state, true),
        Action::Find(at) => {
            if let Some((slot, name)) = state.starts.found.get(at)
                && state
                    .lobby
                    .builder()
                    .card(*slot)
                    .is_some_and(|c| c.english_name == *name)
            {
                let add = StartChange::Add(vec![name.clone()]);
                preview(state, &add);
            }
        }
        _ => {
            let group = if let Action::Team(t) = action {
                game.seats
                    .iter()
                    .filter(|s| s.team == Some(t) && s.seat < 8)
                    .fold(0u8, |mask, s| mask | (1 << s.seat))
            } else {
                0
            };
            interrupt(state);
            match action {
                Action::All => state.starts.mask = all,
                Action::Target(at) if usize::from(at) < n => {
                    let mask = state.starts.mask;
                    let bit = 1 << at;
                    state.starts.mask = if mask == all || mask == bit {
                        bit
                    } else {
                        mask ^ bit
                    };
                }
                Action::Team(_) if group != 0 => state.starts.mask = group,
                Action::Mode(mode) => state.starts.mode = mode,
                Action::Life(life) => preview(
                    state,
                    &StartChange::Rules {
                        life: Some(life),
                        mulligans: None,
                        lands: false,
                    },
                ),
                Action::Lands => preview(
                    state,
                    &StartChange::Rules {
                        life: None,
                        mulligans: None,
                        lands: true,
                    },
                ),
                Action::Reset => preview(state, &StartChange::Reset),
                Action::Copy(i) => preview(state, &StartChange::Copy(usize::from(i))),
                _ => {}
            }
        }
    }
}
