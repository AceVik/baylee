//! The presses of an accepted proposal, one after the other.
//!
//! Each goes through the handler of the host's own press ([`RoomPress::act`])
//! or the very call that handler makes. After each the room has to be what
//! the plan said; where it is not, or the press was refused, nothing further
//! is pressed.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::roomplan::{Press as Step, Proposal, Stay, undo};
use baylee_protocol::seating::TeamNameCommand;

/// How long the room may take to show what a press did once its answer is
/// here: the list that shows it is another answer.
const PATIENCE: f64 = 6.0;

/// Presses under way.
pub(super) struct Run {
    presses: Vec<(Step, Table)>,
    at: usize,
    /// When the present one went out, on the app's clock.
    out: Option<f64>,
    /// It was refused.
    refused: bool,
    /// The host wants no further one.
    stopping: bool,
    /// The room as the last press left it, everybody named as in the plan.
    here: Table,
    /// The room before the first.
    before: Table,
    /// Whether this takes something back, and what it leaves.
    undoing: Option<Vec<Stay>>,
}

/// What came of them.
pub(super) struct Done {
    pub(super) made: usize,
    pub(super) of: usize,
    /// The press it stopped at, and why.
    pub(super) stopped: Option<(Option<Step>, Why)>,
    /// What an undo left as it was.
    pub(super) undone: Option<Vec<Stay>>,
    pub(super) here: Table,
    before: Table,
}

/// Why no further press was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// The server's words, where it had some.
    Refused(String),
    /// Somebody else changed the room.
    Changed,
    /// The host said stop.
    Host,
}

impl Run {
    pub(super) fn accept(proposal: &Proposal) -> Self {
        Self::new(proposal.presses().to_vec(), proposal.base().clone(), None)
    }

    fn new(presses: Vec<(Step, Table)>, now: Table, undoing: Option<Vec<Stay>>) -> Self {
        Self {
            presses,
            at: 0,
            out: None,
            refused: false,
            stopping: false,
            before: now.clone(),
            here: now,
            undoing,
        }
    }

    /// How many presses are made, and of how many.
    pub(super) fn count(&self) -> (usize, usize) {
        (self.at, self.presses.len())
    }

    /// The press that is next or out, with the room it is made in.
    pub(super) fn present(&self) -> Option<(&Step, &Table)> {
        self.presses
            .get(self.at)
            .map(|(press, _)| (press, &self.here))
    }

    pub(super) fn stopping(&self) -> bool {
        self.stopping
    }

    pub(super) fn undoing(&self) -> bool {
        self.undoing.is_some()
    }

    fn end(self, stopped: Option<Why>) -> Done {
        let press = self.presses.get(self.at).map(|(press, _)| press.clone());
        Done {
            made: self.at,
            of: self.presses.len(),
            stopped: stopped.map(|why| (press, why)),
            undone: self.undoing,
            here: self.here,
            before: self.before,
        }
    }
}

impl Done {
    /// Whether anything is left to take back.
    pub(super) fn can_go_back(&self, state: &LobbyState) -> bool {
        self.made > 0 && self.undone.is_none() && back(state, self).is_some()
    }
}

/// The presses that undo what was done, as far as the room still is what
/// they left.
pub(super) fn back(state: &LobbyState, done: &Done) -> Option<Run> {
    if state.lobby.room_dirty() {
        return None;
    }
    let now = table(state)?;
    if !done.here.agrees(&now) {
        return None;
    }
    let mut now = done.here.follow(now);
    // The decks given on the way are only known from the plan.
    for chair in &mut now.chairs {
        let given = done.here.chairs.iter().find(|c| c.who == chair.who);
        if let Some(given) = given.and_then(|chair| chair.decks.clone()) {
            chair.decks = Some(given);
        }
    }
    let lists = state.lobby.builder();
    let named = |name: &str| {
        let rows = lists.lists();
        rows.iter()
            .find(|row| {
                row.name == name
                    || row.format == name
                    || lists.list_name(row, state.lobby.lang()) == name
            })
            .map(|row| row.id.clone())
    };
    let (presses, stay) = undo(&now, &done.before, named)?;
    (!presses.is_empty()).then(|| Run::new(presses, now, Some(stay)))
}

/// No press after the one that is out: whether that one was made is only
/// known once the room shows it.
pub(in crate::lobby) fn stop(state: &mut LobbyState) {
    if let Stage::Running(run) = &mut state.room_steps.stage {
        run.stopping = true;
        if run.out.is_none() {
            finish(state, Some(Why::Host));
        }
    }
}

fn finish(state: &mut LobbyState, stopped: Option<Why>) {
    if let Stage::Running(run) = std::mem::take(&mut state.room_steps.stage) {
        // A plan's rules that were not taken are no edit of the host's.
        if state.lobby.room_dirty() {
            state.lobby.drop_room_draft();
        }
        state.room_steps.stage = Stage::Done(Box::new(run.end(stopped)));
    }
}

/// The server refused what was last asked for.
pub(in crate::lobby) fn failed(state: &mut LobbyState) {
    // Decks a chair's AI had last time are given without a press.
    if state.ai_decks.quiet() {
        return;
    }
    if let Stage::Running(run) = &mut state.room_steps.stage
        && run.out.is_some()
    {
        run.refused = true;
    }
}

/// One frame of the assistant at the table: the lines are held to a room
/// that changed, what can be named is read, and the next press is made once
/// the last one shows.
pub(in crate::lobby) fn tend(
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    mut scroll: ResMut<Scrolled>,
    time: Res<Time>,
) {
    let running = state.room_steps.running();
    if !running && !state.is_changed() {
        return;
    }
    if state.room_steps.room.is_none() && !presets::here(&state) {
        return;
    }
    let quiet = state.bypass_change_detection();
    if !enter(quiet) {
        return;
    }
    if running {
        let moved = advance(quiet, time.elapsed_secs_f64());
        if let Some(press) = moved.press {
            make(press, &mut state, &mailbox, &mut scroll);
        }
        if moved.shown {
            state.set_changed();
        }
        return;
    }
    if !(presets::here(quiet) && quiet.starts.host_mode() && stepped(quiet)) {
        return;
    }
    if look_again(quiet) {
        state.set_changed();
        return;
    }
    let request = facts::read(quiet);
    if request.is_some() {
        dispatch(&mut state, &mailbox, request);
    }
}

/// Holds the lines to the room where it, or what is known, has changed.
fn look_again(state: &mut LobbyState) -> bool {
    let known = Known::of(state);
    let Some(proposal) = state.room_steps.proposal() else {
        return false;
    };
    let Some(now) = table(state) else {
        return false;
    };
    if proposal.base().agrees(&now) && state.room_steps.known == known {
        return false;
    }
    let facts = facts(state);
    state.room_steps.known = known;
    state.room_steps.facts = facts.clone();
    if let Stage::Review(proposal) = &mut state.room_steps.stage {
        state.room_steps.changed |= proposal.look_again(now, facts);
    }
    true
}

/// What a frame of a run came to.
#[derive(Default)]
struct Moved {
    /// To be made now.
    press: Option<Step>,
    /// Whether the card shows something else.
    shown: bool,
}

fn advance(state: &mut LobbyState, now: f64) -> Moved {
    let mut moved = Moved::default();
    // A request of ours, or one the lobby makes between ours; and decks an
    // older server is still to be given one of.
    if state.lobby.busy() || state.ai_decks.sending() {
        return moved;
    }
    let Some(seen) = table(state) else {
        return moved;
    };
    let said = state.lobby.status().to_owned();
    let missed = given_in_vain(state);
    let dirty = state.lobby.room_dirty();
    let Stage::Running(run) = &mut state.room_steps.stage else {
        return moved;
    };
    moved.shown = true;
    if run.refused || missed {
        finish(state, Some(Why::Refused(said)));
        return moved;
    }
    if let Some(since) = run.out {
        let Some((_, after)) = run.presses.get(run.at) else {
            return moved;
        };
        if !after.agrees(&seen) {
            if now - since < PATIENCE {
                moved.shown = false;
                return moved;
            }
            let why = if run.here.agrees(&seen) {
                Why::Refused(String::new())
            } else {
                Why::Changed
            };
            finish(state, Some(why));
            return moved;
        }
        run.here = after.clone();
        run.at += 1;
        run.out = None;
    }
    if run.at >= run.presses.len() {
        finish(state, None);
        return moved;
    }
    if run.stopping {
        finish(state, Some(Why::Host));
        return moved;
    }
    if dirty || !run.here.agrees(&seen) {
        finish(state, Some(Why::Changed));
        return moved;
    }
    run.out = Some(now);
    moved.press = Some(run.presses[run.at].0.clone());
    moved
}

/// Whether the press that is out gave an AI decks the table did not take. An
/// older server may have been given one of them instead ([`aidecks`]).
fn given_in_vain(state: &LobbyState) -> bool {
    let Stage::Running(run) = &state.room_steps.stage else {
        return false;
    };
    let Some((Step::Decks { seat, decks }, _)) = run.presses.get(run.at) else {
        return false;
    };
    let seat = u32::from(*seat);
    run.out.is_some()
        && host_game(state).is_some_and(|game| {
            let chair = game.seats.iter().find(|chair| chair.seat == seat);
            !chair.is_some_and(|chair| chair.you) && !state.ai_decks.took(&game.id, seat, decks)
        })
}

/// Makes one press of the plan as the host would.
fn make(press: Step, state: &mut ResMut<LobbyState>, mailbox: &Mailbox, scroll: &mut Scrolled) {
    let Some((index, seats)) = room(state) else {
        return;
    };
    let act = match press {
        Step::Cancel { .. } | Step::Place { .. } | Step::Follow { .. } | Step::Fix { .. } => {
            // The revision is the room's own, now that it is as planned.
            table(state)
                .and_then(|table| table.command(&press))
                .map(|command| RoomPress::Places(places::Action::Submit(command)))
        }
        Step::Team { seat, team } => Some(RoomPress::SeatTeam(index, u32::from(seat), team)),
        Step::Open { seat } => Some(RoomPress::SeatKind(index, u32::from(seat), SeatKind::Human)),
        Step::House { seat, level } => Some(RoomPress::SeatAiOpen(index, u32::from(seat), level)),
        Step::Model { seat, profile } => state
            .lobby
            .hosted_offer(crate::lobby::parts::local_offset())
            .iter()
            .position(|row| row.id == profile && row.available)
            .map(|row| RoomPress::HostedOrder(index, u32::from(seat), row)),
        Step::Configure {
            chairs,
            name,
            setup,
        } => state
            .lobby
            .stage_room(chairs, &name, *setup)
            .then_some(RoomPress::SaveRoom(false)),
        Step::Decks { seat, decks } if seats.get(usize::from(seat)) == Some(&true) => decks
            .first()
            .and_then(|id| state.lobby.decks().iter().position(|deck| deck.id == *id))
            .map(|deck| RoomPress::RoomDeck(index, u32::from(seat), deck)),
        Step::Decks { seat, decks } => {
            aidecks::choose(state, mailbox, u32::from(seat), &decks);
            sent(state);
            return;
        }
        Step::BanList { list, .. } => match list {
            None => Some(RoomPress::ChooseList(index, None)),
            Some(id) => state
                .lobby
                .builder()
                .lists()
                .iter()
                .position(|row| row.id == id)
                .map(|row| RoomPress::ChooseList(index, Some(row))),
        },
        Step::TeamName { team, name } => {
            rename(state, mailbox, team, name);
            return;
        }
        Step::Invite => {
            RoomPress::CopyInvite(index).act(state, mailbox, scroll);
            return;
        }
        Step::Host { seat } => Some(RoomPress::HandOver(index, u32::from(seat))),
        Step::Begin => {
            let game = &state.lobby.games()[index];
            if let Some(why) = start_reason(state, game, state.lobby.lang()) {
                finish(state, Some(Why::Refused(why)));
                return;
            }
            Some(RoomPress::StartRoom(index))
        }
    };
    if let Some(act) = act {
        act.act(state, mailbox, scroll);
    }
    sent(state);
}

/// The room's place in the list, and for each seat whether it is the host's.
fn room(state: &LobbyState) -> Option<(usize, Vec<bool>)> {
    let game = host_game(state)?;
    let index = state.lobby.games().iter().position(|g| g.id == game.id)?;
    Some((index, game.seats.iter().map(|seat| seat.you).collect()))
}

fn rename(state: &mut LobbyState, mailbox: &Mailbox, team: u8, name: String) {
    let Some(game) = host_game(state) else {
        return;
    };
    let (id, shared) = (game.id.clone(), game.team_names.is_some());
    let command = TeamNameCommand {
        revision: game.team_name_book().map_or(0, |names| names.revision),
        team,
        name,
    };
    match state.lobby.rename_team(&id, shared, command) {
        Ok(request) => dispatch(state, mailbox, request),
        Err(_) => finish(state, Some(Why::Refused(String::new()))),
    }
}

/// A press the client itself did not let through asks for nothing: then the
/// room will never show it.
fn sent(state: &mut LobbyState) {
    if !state.lobby.busy() {
        finish(state, Some(Why::Refused(String::new())));
    }
}
