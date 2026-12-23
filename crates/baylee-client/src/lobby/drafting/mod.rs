//! A draft stays private to one signed-in gateway session. A reply is
//! owned by its request, so late results can never reach a different pod.
use super::{DuelPhase, Hub, LobbyState, Mailbox, Screen, press::Cx};
use baylee_cards::draft::{DraftLobby, DraftRequest, DraftSource};
use baylee_client_core::{i18n::Phrase, lobby::draft::DraftDesk};
use baylee_core::ids::CardIndex;
use bevy::prelude::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

mod draw;
mod http;
#[cfg(test)]
mod tests;
pub(super) use draw::{draw, entry};

#[derive(Component)]
pub(super) struct DraftClock;

fn countdown(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

type Reply = Arc<Mutex<Option<Result<DraftLobby, String>>>>;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Source {
    #[default]
    Baylee,
    Edition,
    Cube,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Close,
    Refresh,
    Seats(usize),
    Source(Source),
    Page(usize),
    Select(usize),
    Paste,
    Create,
    Join(usize, u64),
    Start,
    Pick(u8, u8, usize),
    Adjust(CardIndex, bool),
    Reset,
    Submit,
    Play(usize),
    Leave,
    ConfirmLeave,
}

struct InFlight {
    reply: Reply,
    writing: bool,
    age: f32,
}

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // independent facts about one page
pub(super) struct Desk {
    open: bool,
    epoch: u64,
    session: u64,
    request: Option<InFlight>,
    interval: f32,
    data: DraftLobby,
    version: u64,
    edit: DraftDesk,
    seats: Option<usize>,
    source: Source,
    page: usize,
    selected: Option<usize>,
    selected_deck: Option<String>,
    cube: Vec<String>,
    paste: bool,
    error: String,
    /// The error is a background reading's, so the next one that arrives
    /// takes it back; a refused action's stands until the next press.
    unreached: bool,
    /// The match the draft has put this player into, as last heard: what
    /// follows it is the next round here.
    game: Option<String>,
    /// When the time the gateway last named runs out, by this device's
    /// clock: nobody asks the gateway while the page is closed.
    ends: Option<Instant>,
    /// The draft whose changed deck was sent as the time ran out: once,
    /// whatever came of it.
    in_time: Option<String>,
    confirm_leave: bool,
}

impl Desk {
    pub(super) fn visible(&self, state: &LobbyState) -> bool {
        self.open && self.current(state) && matches!(state.hub, Hub::Play | Hub::Tables)
    }

    /// Whether this desk is the signed-in session's own.
    fn current(&self, state: &LobbyState) -> bool {
        self.epoch == state.gateway_epoch
            && self.session == state.lobby.session_serial()
            && state.lobby.token().is_some()
            && !state.lobby.offline()
    }

    /// Whether the page is in front of the player and read on ([`update`]).
    fn read_on(&self, state: &LobbyState) -> bool {
        self.visible(state)
            && state.lobby.screen() == &Screen::Table
            && state.lobby.awaiting().is_none()
    }

    /// Whether `game` is this draft's own match: what follows it is the next
    /// round here, never another game at the same table.
    pub(super) fn plays(&self, game: &str) -> bool {
        self.game.as_deref() == Some(game)
    }

    /// The page closed. The deck being built stays: whoever looks into their
    /// library for a moment comes back to it as they left it. It is given to
    /// the same session alone ([`Self::reopened`]), and still goes out before
    /// the time is up ([`keep_time`]). What is being written is heard out.
    fn closed(self) -> Self {
        Self {
            edit: self.edit,
            game: self.game,
            ends: self.ends,
            in_time: self.in_time,
            request: self.request.filter(|r| r.writing),
            epoch: self.epoch,
            session: self.session,
            ..default()
        }
    }

    fn reopened(self, state: &LobbyState) -> Self {
        let (epoch, session) = (state.gateway_epoch, state.lobby.session_serial());
        let kept = if (self.epoch, self.session) == (epoch, session) {
            self
        } else {
            Self::default()
        };
        Self {
            open: true,
            edit: kept.edit,
            game: kept.game,
            ends: kept.ends,
            in_time: kept.in_time,
            epoch,
            session,
            ..default()
        }
    }

    /// Takes the time left and the match from an answer. The last match
    /// stays known when the next round has none yet: its end may still be on
    /// the screen.
    fn noted(&mut self, data: &DraftLobby) {
        let table = data.current.as_ref();
        self.ends = table
            .and_then(|table| table.seconds_left)
            .and_then(|left| Instant::now().checked_add(Duration::from_secs(left)));
        if let Some(game) = table.and_then(|table| table.game_id.as_ref()) {
            self.game = Some(game.clone());
        }
    }

    fn apply(&mut self, data: DraftLobby) {
        if self.data.rooms != data.rooms {
            self.version = self.version.wrapping_add(1);
        }
        if self.data.current.as_ref().map(|t| &t.room.id)
            != data.current.as_ref().map(|t| &t.room.id)
        {
            self.confirm_leave = false;
            self.cube.clear();
            self.selected = None;
            self.selected_deck = None;
            self.page = 0;
        }
        self.noted(&data);
        self.edit.sync(&data);
        self.data = data;
    }

    fn selected_source(&self, state: &LobbyState) -> Option<(DraftSource, String, Option<String>)> {
        let lang = state.lobby.lang();
        let name = |p: Phrase| p.text(lang).to_owned();
        Some(match self.source {
            Source::Baylee => {
                let set = match self.selected {
                    None => None,
                    Some(index) => Some(DraftSource::baylee_sets().nth(index)?.to_owned()),
                };
                let title = set.clone().unwrap_or_else(|| name(Phrase::DraftBaylee));
                (DraftSource::Baylee { set }, title, None)
            }
            Source::Edition => {
                let &(set, title) = DraftSource::EDITIONS.get(self.selected.unwrap_or(0))?;
                (DraftSource::Edition { set: set.into() }, title.into(), None)
            }
            Source::Cube => {
                let deck = self
                    .selected
                    .and_then(|i| state.lobby.decks().get(i))
                    .filter(|deck| self.selected_deck.as_ref() == Some(&deck.id));
                if deck.is_none() && self.cube.is_empty() {
                    return None;
                }
                (
                    DraftSource::Cube {
                        cards: self.cube.clone(),
                    },
                    name(Phrase::DraftCube),
                    deck.map(|d| d.id.clone()),
                )
            }
        })
    }
}

fn send(state: &mut LobbyState, request: Option<DraftRequest>, cube: Option<String>) {
    let reply = Reply::default();
    state.draft.request = Some(InFlight {
        reply: Arc::clone(&reply),
        writing: request.is_some(),
        age: 0.,
    });
    http::send(state, request, cube, reply);
}

fn enter(state: &mut LobbyState, mailbox: &Mailbox, id: &str) {
    if let Some(request) = state.lobby.draft_seat(id) {
        super::http::dispatch(state, mailbox, Some(request));
    }
}

impl Action {
    #[allow(clippy::too_many_lines)] // One dispatch table for all visible controls.
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let state = &mut **cx.state;
        if self == Self::Open && !state.lobby.offline() && state.lobby.token().is_some() {
            state.draft = std::mem::take(&mut state.draft).reopened(state);
            cx.scrolled.set(super::List::Draft, 0.);
            send(state, None, None);
            return;
        }
        if !state.draft.visible(state) {
            return;
        }
        if self == Self::Close {
            state.draft = std::mem::take(&mut state.draft).closed();
            return;
        }
        let desk = &mut state.draft;
        desk.error.clear();
        desk.unreached = false;
        desk.confirm_leave = self == Self::Leave;
        match self {
            Self::Seats(n) => desk.seats = Some(n),
            Self::Source(source) => {
                desk.source = source;
                desk.page = 0;
                desk.selected = None;
                desk.selected_deck = None;
                desk.cube.clear();
            }
            Self::Page(n) => desk.page = n,
            Self::Select(n) => {
                desk.selected = (n != usize::MAX).then_some(n);
                desk.selected_deck = if desk.source == Source::Cube {
                    state.lobby.decks().get(n).map(|d| d.id.clone())
                } else {
                    None
                };
                desk.cube.clear();
            }
            Self::Paste => desk.paste = true,
            Self::Adjust(card, true) => {
                desk.edit.add(card);
            }
            Self::Adjust(card, false) => {
                desk.edit.remove(card);
            }
            Self::Reset => desk.edit.reset(),
            Self::Leave | Self::Close | Self::Open => (),
            _ => {
                // A read may be replaced by a click. A mutation must finish first.
                if desk.request.as_ref().is_some_and(|r| r.writing) {
                    return;
                }
                let mut cube = None;
                let request = match self {
                    Self::Refresh => {
                        if desk.request.is_some() {
                            return;
                        }
                        send(state, None, None);
                        return;
                    }
                    Self::Create => {
                        let Some((source, name, id)) = state.draft.selected_source(state) else {
                            return;
                        };
                        cube = id;
                        DraftRequest::Create {
                            name,
                            seats: state.draft.seats.unwrap_or(8),
                            source,
                        }
                    }
                    Self::Join(index, version) if version == desk.version => {
                        let Some(room) = desk.data.rooms.get(index) else {
                            return;
                        };
                        DraftRequest::Join {
                            id: room.id.clone(),
                        }
                    }
                    _ => {
                        let Some(table) = desk.data.current.as_ref() else {
                            return;
                        };
                        let id = table.room.id.clone();
                        match self {
                            Self::Start => DraftRequest::Start { id },
                            Self::ConfirmLeave => DraftRequest::Leave { id },
                            Self::Pick(round, pick, index)
                                if table
                                    .view
                                    .as_ref()
                                    .is_some_and(|v| (v.round, v.pick) == (round, pick)) =>
                            {
                                let Some(request) = desk.edit.pick(index) else {
                                    return;
                                };
                                request
                            }
                            Self::Submit => {
                                let Some(request) = desk.edit.submit() else {
                                    return;
                                };
                                request
                            }
                            Self::Play(round) if round == table.round => {
                                if let Some(game) = table.game_id.clone() {
                                    enter(state, cx.mailbox, &game);
                                    return;
                                }
                                DraftRequest::Play { id, round }
                            }
                            _ => return,
                        }
                    }
                };
                send(state, Some(request), cube);
            }
        }
    }
}

pub(super) fn update(
    mut state: ResMut<LobbyState>,
    time: Res<Time>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    mut pending: Local<Option<(u64, bevy::clipboard::ClipboardRead)>>,
    mailbox: Res<Mailbox>,
    mut clocks: Query<&mut Text, With<DraftClock>>,
) {
    if !state.draft.open {
        *pending = None;
        return;
    }
    if !state.draft.visible(&state) {
        state.draft = std::mem::take(&mut state.draft).closed();
        *pending = None;
        return;
    }
    if !state.draft.read_on(&state) {
        return;
    }
    if state.draft.paste {
        state.draft.paste = false;
        *pending = clipboard
            .as_mut()
            .map(|c| (state.gateway_epoch, c.fetch_text()));
        if pending.is_none() {
            state.draft.error = Phrase::DraftError.text(state.lobby.lang()).into();
        }
    }
    if let Some((epoch, read)) = pending.as_mut()
        && let Some(result) = read.poll_result()
    {
        if *epoch == state.gateway_epoch
            && state.draft.source == Source::Cube
            && state.draft.data.current.is_none()
        {
            let cards = result
                .ok()
                .filter(|s| s.len() <= 512_000)
                .unwrap_or_default();
            state.draft.cube = cards
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            state.draft.selected = None;
            state.draft.selected_deck = None;
            if state.draft.cube.is_empty() {
                state.draft.error = Phrase::DraftError.text(state.lobby.lang()).into();
            }
        }
        *pending = None;
    }
    poll(&mut state, time.delta_secs(), &mailbox, &mut clocks);
}

/// How long before the end of the building time an unsent deck is
/// registered: enough for a slow line, too little to be missed for building.
const LAST_SECONDS: Duration = Duration::from_secs(5);

/// The changed deck goes out before the time is up wherever the player is by
/// then: on the page, in the library, or in another game. [`update`] reads
/// only while the page is in front of them.
pub(super) fn keep_time(mut state: ResMut<LobbyState>, phase: Res<State<DuelPhase>>) {
    if !state.draft.current(&state) {
        return;
    }
    if (*phase.get() != DuelPhase::Closed || !state.draft.read_on(&state))
        && let Some((writing, answer)) = state.draft.request.as_ref().and_then(|request| {
            let answer = request.reply.lock().ok()?.take()?;
            Some((request.writing, answer))
        })
    {
        hear_away(&mut state, writing, answer);
    }
    if out_of_time(&state.draft) {
        register_in_time(&mut state);
    }
}

/// An answer that came while nobody looks at the page. What stands on the
/// page stays: it is compared with the next reading there, which leads into
/// a match that has begun.
fn hear_away(state: &mut LobbyState, writing: bool, answer: Result<DraftLobby, String>) {
    state.draft.request = None;
    match answer {
        Ok(data) => {
            let before = state.draft.game.clone();
            state.draft.noted(&data);
            state.draft.edit.sync(&data);
            // The end sheet may already offer another game at the table.
            if state.draft.game != before {
                state.replays.end_redraw = true;
            }
        }
        // Nobody asked for a reading here, and the page will read again.
        Err(error) if writing => state.lobby.say(error),
        Err(_) => (),
    }
}

/// The way out of a draft's own match leads to its page, opened again where
/// this client had none open.
pub(super) fn back(state: &mut LobbyState) {
    let ours = matches!(state.lobby.screen(), Screen::Seated(handover)
        if state.draft.current(state) && state.draft.plays(&handover.game_id));
    if !ours {
        return;
    }
    state.hub = Hub::Play;
    if !state.draft.open {
        state.draft = std::mem::take(&mut state.draft).reopened(state);
        // Read at once, not after the first interval.
        state.draft.interval = f32::MAX;
    }
}

/// A client started again in the middle of a draft's match has not read the
/// draft, and its end sheet offered another game at a table that has none.
/// Asked once for each hosted game this player sits in.
pub(super) fn know_the_match(mut state: ResMut<LobbyState>, mut asked: Local<String>) {
    let Screen::Seated(handover) = state.lobby.screen() else {
        return;
    };
    if handover.local || handover.watching() || *asked == handover.game_id {
        return;
    }
    asked.clone_from(&handover.game_id);
    if state.draft.plays(&asked) || state.lobby.offline() || state.lobby.token().is_none() {
        return;
    }
    if !state.draft.current(&state) {
        state.draft = Desk {
            epoch: state.gateway_epoch,
            session: state.lobby.session_serial(),
            ..default()
        };
    }
    if state.draft.request.is_none() {
        send(&mut state, None, None);
    }
}

/// Whether the player's own deck would be lost with the next few seconds.
/// Once they are over the gateway has registered its suggestion.
fn out_of_time(desk: &Desk) -> bool {
    // A reading may be replaced, as by a press; a write must finish first.
    desk.request.as_ref().is_none_or(|r| !r.writing)
        && desk
            .ends
            .and_then(|ends| ends.checked_duration_since(Instant::now()))
            .is_some_and(|left| left <= LAST_SECONDS)
        && desk.in_time.as_deref() != Some(desk.edit.room())
        && desk.edit.changed()
}

/// Registers the deck as the player left it. When the time ran out, the
/// server registered its own suggestion, and a whole draft was played with a
/// deck the player had changed for ten minutes. One that is too small to be
/// registered still goes that way.
fn register_in_time(state: &mut LobbyState) {
    let Some(request) = state.draft.edit.submit() else {
        return;
    };
    state.draft.in_time = Some(state.draft.edit.room().to_owned());
    send(state, Some(request), None);
    let note = Phrase::DraftInTime.text(state.lobby.lang());
    state.lobby.note_said(note);
}

fn poll(
    state: &mut ResMut<LobbyState>,
    delta: f32,
    mailbox: &Mailbox,
    clocks: &mut Query<&mut Text, With<DraftClock>>,
) {
    let raw = state.bypass_change_detection();
    if let Some(request) = raw.draft.request.as_mut() {
        request.age += delta;
        let reply = request.reply.lock().ok().and_then(|mut slot| slot.take());
        if reply.is_none() && request.age < 30. {
            return;
        }
        let writing = request.writing;
        raw.draft.request = None;
        raw.draft.interval = 0.;
        match reply.unwrap_or_else(|| Err(Phrase::DraftError.text(raw.lobby.lang()).into())) {
            Ok(data) => {
                // A ticking countdown must not tear down the pack under a
                // pointer or reset a card preview. Structural changes still
                // invalidate the lobby as usual.
                if let Some(after) = data.current.as_ref().and_then(|t| t.seconds_left)
                    && let Some(before) = raw
                        .draft
                        .data
                        .current
                        .as_mut()
                        .and_then(|t| t.seconds_left.as_mut())
                    && *before != after
                    && let Ok(mut clock) = clocks.single_mut()
                {
                    *before = after;
                    clock.0 = countdown(after);
                    raw.draft.noted(&data);
                }
                let heard = writing || raw.draft.unreached;
                if raw.draft.data != data {
                    let game = data.current.as_ref().and_then(|t| t.game_id.clone());
                    let new_match = game
                        != raw
                            .draft
                            .data
                            .current
                            .as_ref()
                            .and_then(|t| t.game_id.clone());
                    state.draft.apply(data);
                    if new_match && let Some(game) = game {
                        enter(state, mailbox, &game);
                    }
                }
                if heard {
                    state.draft.unreached = false;
                    state.draft.error.clear();
                }
            }
            Err(error) => {
                // A refusal the player has not read yet outranks a reading
                // that failed behind it.
                if writing || raw.draft.unreached || raw.draft.error.is_empty() {
                    raw.draft.unreached = !writing;
                    if raw.draft.error != error {
                        state.draft.error = error;
                    }
                }
            }
        }
    } else {
        raw.draft.interval += delta;
        if raw.draft.interval
            >= if raw.draft.data.current.is_some() {
                1.
            } else {
                4.
            }
        {
            send(raw, None, None);
        }
    }
}
