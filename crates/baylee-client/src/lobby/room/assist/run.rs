//! The presses of an accepted proposal, one after the other.
//!
//! Each goes through the handler of the host's own press ([`RoomPress::act`])
//! or the very call that handler makes. A press is made once the server has
//! answered it and the room is what the plan said; until then, and where it
//! is not so, nothing further is pressed.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::lobby::LobbyEvent;
use baylee_client_core::roomplan::{Listed, Press as Step, Presses, Proposal, Stay, undo};
use baylee_protocol::seating::TeamNameCommand;

/// How long the room may take to show what a press did once the server has
/// taken it: the list that shows it is another answer.
const PATIENCE: f64 = 8.0;

/// How long the server may take to answer a press.
const SILENCE: f64 = 30.0;

/// Presses under way.
pub(super) struct Run {
    presses: Presses,
    at: usize,
    /// When the present one went out, on the app's clock.
    out: Option<f64>,
    /// What the server said to it.
    answer: Option<Answer>,
    /// Since when it is taken and the room does not show it.
    unseen: Option<f64>,
    /// The host wants no further one.
    stopping: bool,
    /// The room as the last press left it, everybody named as in the plan.
    here: Table,
    /// The room before the first.
    before: Table,
    /// How many of the host's lines they stand for.
    lines: usize,
    /// Whether this takes something back, and what it leaves.
    undoing: Option<Vec<Stay>>,
}

/// What the server said to the press that is out.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Answer {
    Taken,
    /// With its words, where it had some.
    Refused(String),
    /// It could not be reached: the press may or may not have arrived.
    Lost,
}

/// What an event says to a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::lobby) enum Said {
    Taken,
    Refused,
    Lost,
}

/// What came of them.
pub(super) struct Done {
    pub(super) made: usize,
    pub(super) of: usize,
    /// How many of the host's lines they stood for.
    pub(super) lines: usize,
    /// The press it stopped at, and why.
    pub(super) stopped: Option<(Option<Step>, Why)>,
    /// What an undo left as it was.
    pub(super) undone: Option<Vec<Stay>>,
    pub(super) here: Table,
    /// The room if the press it stopped at was made after all.
    maybe: Option<Table>,
    before: Table,
}

/// Why no further press was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// The server's words, where it had some.
    Refused(String),
    /// The server could not be reached.
    Lost,
    /// The server did not answer, or the room does not show what it took.
    Unseen,
    /// Somebody else changed the room.
    Changed,
    /// The host has changes of their own that are not saved.
    Draft,
    /// The host said stop.
    Host,
}

impl Why {
    /// Whether the press it stopped at may have been made all the same.
    pub(super) const fn open(&self) -> bool {
        matches!(self, Self::Lost | Self::Unseen)
    }
}

impl Run {
    pub(super) fn accept(proposal: &Proposal) -> Self {
        let lines = proposal.lines.iter().filter(|line| line.counts());
        let base = proposal.base();
        Self {
            lines: lines.count(),
            ..Self::new(proposal.presses().to_vec(), base.clone(), base.clone())
        }
    }

    fn new(presses: Presses, now: Table, before: Table) -> Self {
        Self {
            presses,
            at: 0,
            out: None,
            answer: None,
            unseen: None,
            stopping: false,
            here: now,
            before,
            lines: 0,
            undoing: None,
        }
    }

    /// The press that is out is made.
    fn made(&mut self) {
        if let Some((_, after)) = self.presses.get(self.at) {
            self.here = after.clone();
            self.at += 1;
        }
        self.out = None;
        self.answer = None;
        self.unseen = None;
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

    fn end(self, stopped: Option<Why>) -> Done {
        let (press, after) = self.presses.get(self.at).cloned().unzip();
        Done {
            made: self.at,
            of: self.presses.len(),
            lines: self.lines,
            maybe: after.filter(|_| stopped.as_ref().is_some_and(Why::open)),
            stopped: stopped.map(|why| (press, why)),
            undone: self.undoing,
            here: self.here,
            before: self.before,
        }
    }
}

impl Done {
    /// Whether anything is left to take back. What stopped an undo halfway
    /// leaves the rest of it to be tried again.
    pub(super) fn can_go_back(&self, state: &LobbyState) -> bool {
        let any = if self.undone.is_some() {
            self.stopped.is_some()
        } else {
            self.made > 0 || self.maybe.is_some()
        };
        any && back(state, self).is_some()
    }
}

/// The presses that undo what was done, as far as the room still is what
/// they left.
pub(super) fn back(state: &LobbyState, done: &Done) -> Option<Run> {
    if state.lobby.room_dirty() {
        return None;
    }
    let now = table(state)?;
    let maybe = done.maybe.as_ref();
    let here = [Some(&done.here), maybe];
    let here = here.into_iter().flatten().find(|room| room.agrees(&now))?;
    let mut now = here.follow(now);
    // The decks given on the way are only known from the plan.
    for chair in &mut now.chairs {
        let given = here.chairs.iter().find(|c| c.who == chair.who);
        if let Some(given) = given.and_then(|chair| chair.decks.clone()) {
            chair.decks = Some(given);
        }
    }
    let lists = facts::lists(state);
    let named = |listed: &Listed| {
        let mut same = lists.iter().filter(|list| list.listed == *listed);
        let list = same.next()?;
        // Two own lists of one name read alike.
        same.next().is_none().then(|| list.clone())
    };
    let (presses, stay) = undo(&now, &done.before, named)?;
    (!presses.is_empty()).then(|| Run {
        undoing: Some(stay),
        ..Run::new(presses, now, done.before.clone())
    })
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
        let press = run.presses.get(run.at).map(|(press, _)| press);
        if press.is_some_and(|press| drafted(state, press)) {
            state.lobby.drop_room_draft();
        }
        state.room_steps.stage = Stage::Done(Box::new(run.end(stopped)));
    }
}

/// Whether the rules that wait to be saved are those of this press, and none
/// of the host's own.
fn drafted(state: &LobbyState, press: &Step) -> bool {
    let Step::Configure {
        chairs,
        name,
        setup,
    } = press
    else {
        return false;
    };
    let lobby = &state.lobby;
    lobby.room_dirty()
        && lobby
            .room_draft()
            .is_some_and(|draft| draft.chairs == *chairs && draft.setup == **setup)
        && lobby.field(Field::RoomName).trim() == name.trim()
        && lobby.field(Field::RoomPassword).is_empty()
}

/// What an event says to a press of the host's, none where it is about
/// something else. Every press the assistant makes is answered by one of
/// these; a list of tables, which also comes by itself, is none.
pub(in crate::lobby) const fn said(event: &LobbyEvent) -> Option<Said> {
    match event {
        LobbyEvent::Moved => Some(Said::Taken),
        LobbyEvent::Failed(_) | LobbyEvent::DeckRefused(_) => Some(Said::Refused),
        LobbyEvent::GatewayLost => Some(Said::Lost),
        _ => None,
    }
}

/// Takes the first answer to the press that is out. What comes after it is
/// about the list the lobby then reads.
pub(in crate::lobby) fn heard(state: &mut LobbyState, said: Option<Said>) {
    let Some(said) = said else {
        return;
    };
    let words = state.lobby.status().to_owned();
    if let Stage::Running(run) = &mut state.room_steps.stage
        && run.out.is_some()
        && run.answer.is_none()
    {
        run.answer = Some(match said {
            Said::Taken => Answer::Taken,
            Said::Refused => Answer::Refused(words),
            Said::Lost => Answer::Lost,
        });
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
        // Nobody sees the card any more.
        if !presets::here(quiet) {
            stop(quiet);
        }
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
    let talks = state.lobby.busy() || state.ai_decks.sending();
    let in_vain = !talks && given_in_vain(state);
    let dirty = state.lobby.room_dirty();
    let seen = table(state);
    let Stage::Running(run) = &mut state.room_steps.stage else {
        return moved;
    };
    if let Some(out) = run.out
        && run.answer.is_none()
        && now - out > SILENCE
    {
        moved.shown = true;
        finish(state, Some(Why::Unseen));
        return moved;
    }
    let Some(seen) = seen.filter(|_| !talks) else {
        return moved;
    };
    if run.out.is_some() {
        let Some(after) = run.presses.get(run.at).map(|(_, after)| after) else {
            return moved;
        };
        let why = match &run.answer {
            Some(Answer::Refused(said)) => Why::Refused(said.clone()),
            Some(Answer::Lost) => Why::Lost,
            None if in_vain => Why::Refused(String::new()),
            None => return moved,
            Some(Answer::Taken) if after.agrees(&seen) => {
                run.made();
                return go_on(state, &seen, dirty, now);
            }
            Some(Answer::Taken) => {
                if now - *run.unseen.get_or_insert(now) < PATIENCE {
                    return moved;
                }
                if run.here.agrees(&seen) {
                    Why::Unseen
                } else {
                    // It was made, and somebody else did something as well.
                    run.made();
                    Why::Changed
                }
            }
        };
        moved.shown = true;
        finish(state, Some(why));
        return moved;
    }
    go_on(state, &seen, dirty, now)
}

/// The next press, where the last one is made and nothing stands against it.
fn go_on(state: &mut LobbyState, seen: &Table, dirty: bool, now: f64) -> Moved {
    let mut moved = Moved {
        press: None,
        shown: true,
    };
    let Stage::Running(run) = &mut state.room_steps.stage else {
        return moved;
    };
    let stopped = if run.at >= run.presses.len() {
        None
    } else if run.stopping {
        Some(Why::Host)
    } else if dirty {
        Some(Why::Draft)
    } else if !run.here.agrees(seen) {
        Some(Why::Changed)
    } else {
        run.out = Some(now);
        moved.press = Some(run.presses[run.at].0.clone());
        return moved;
    };
    finish(state, stopped);
    moved
}

/// Whether the press that is out gave an AI decks the table did not take. An
/// older server may have been given one of them instead ([`aidecks`]).
fn given_in_vain(state: &LobbyState) -> bool {
    let Stage::Running(run) = &state.room_steps.stage else {
        return false;
    };
    let Some((Step::Decks { seat, decks, .. }, _)) = run.presses.get(run.at) else {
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
        Step::Remove { seat, player } => {
            // The accepted line is the question the menu's own press asks.
            let game = state.lobby.games()[index].id.clone();
            let request = state.lobby.remove_player(&game, seat.into(), &player);
            dispatch(state, mailbox, request);
            sent(state);
            return;
        }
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
        Step::Decks { seat, decks, .. } if seats.get(usize::from(seat)) == Some(&true) => decks
            .first()
            .and_then(|id| state.lobby.decks().iter().position(|deck| deck.id == *id))
            .map(|deck| RoomPress::RoomDeck(index, u32::from(seat), deck)),
        Step::Decks { seat, decks, .. } => {
            aidecks::choose(state, mailbox, u32::from(seat), &decks);
            sent(state);
            return;
        }
        Step::BanList { list } => match list {
            None => Some(RoomPress::ChooseList(index, None)),
            Some(list) => state
                .lobby
                .builder()
                .lists()
                .iter()
                .position(|row| row.id == list.id)
                .map(|row| RoomPress::ChooseList(index, Some(row))),
        },
        Step::TeamName { team, name } => {
            rename(state, mailbox, team, name);
            return;
        }
        Step::Invite => {
            RoomPress::CopyInvite(index).act(state, mailbox, scroll);
            // The server has no part in it.
            heard(state, Some(Said::Taken));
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
