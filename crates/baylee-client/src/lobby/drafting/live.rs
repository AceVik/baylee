//! What comes back from the gateway, and the clock that runs meanwhile.
use super::act::{close_question, enter, send};
use super::desk::{Desk, SetCode, Side, Tab, What};
use super::http::{self, Fault};
use super::kept;
use crate::DuelPhase;
use crate::hud::palette;
use crate::lobby::{Hub, LobbyState, Mailbox, Screen};
use crate::shellkit::InputClass;
use baylee_cards::draft::{DraftLobby, DraftPhase, DraftRequest, DraftStandings};
use baylee_client_core::{i18n::Phrase, lobby::draft::SetShelf, social::Door};
use bevy::prelude::*;
use std::time::Duration;
use web_time::Instant;

/// The clock's words.
#[derive(Component)]
pub(in crate::lobby) struct DraftClock;

/// The clock's bar, as long as the time that is left.
#[derive(Component)]
pub(in crate::lobby) struct ClockBar;

/// Seconds between two readings while the page stands open: of a draft that
/// runs, of the list of open pods, and of a draft nobody looks at.
const RUNNING: f32 = 1.;
const WAITING: f32 = 4.;
const AWAY: f32 = 10.;
/// Readings in a row that may fail before the player is offered a button.
pub(super) const PATIENCE: u8 = 3;

pub(super) fn countdown(seconds: f32) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a timer
    let seconds = seconds.max(0.).ceil() as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The clock's ink: a word of warning at ten seconds, another at five.
pub(super) fn urgency(seconds: f32) -> Color {
    if seconds <= 5. {
        palette::DANGER
    } else if seconds <= 10. {
        palette::ACTIVE
    } else {
        crate::shellkit::tokens::INK
    }
}

type Clocks<'w, 's> = Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<DraftClock>>;
type Bars<'w, 's> =
    Query<'w, 's, (&'static mut Node, &'static mut BackgroundColor), With<ClockBar>>;

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(in crate::lobby) fn update(
    mut state: ResMut<LobbyState>,
    time: Res<Time>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    mut pending: Local<Option<(u64, bevy::clipboard::ClipboardRead)>>,
    touch: Option<Res<crate::ui_button::TouchHelp>>,
    pinned: Option<Res<crate::shellkit::size::PinnedInput>>,
    windows: Query<&Window>,
    mailbox: Res<Mailbox>,
    mut clocks: Clocks,
    mut bars: Bars,
) {
    if state.draft.open && !state.draft.visible(&state) && !super::builds(&state) {
        state.draft = std::mem::take(&mut state.draft).closed(&state);
    }
    if !Desk::reachable(&state) {
        *pending = None;
        return;
    }
    if !at_home(&state) {
        return;
    }
    let delta = time.delta_secs();
    {
        let raw = state.bypass_change_detection();
        if (raw.draft.epoch, raw.draft.session) != (raw.gateway_epoch, raw.lobby.session_serial()) {
            raw.draft = Desk {
                epoch: raw.gateway_epoch,
                session: raw.lobby.session_serial(),
                ..default()
            };
        }
        raw.draft.touch = pinned.is_some_and(|input| input.0 == InputClass::Touch)
            || touch
                .as_deref()
                .is_some_and(crate::ui_button::TouchHelp::active);
        raw.draft.since += delta;
        if let Some(window) = windows.iter().next() {
            raw.draft.window = window.size();
        }
        if let Some(clock) = &mut raw.draft.clock {
            *clock = (*clock - delta).max(0.);
        }
    }
    if state.is_changed() {
        super::build::sync(state.bypass_change_detection());
    }
    let undone = state
        .bypass_change_detection()
        .draft
        .undo
        .as_mut()
        .is_some_and(|undo| {
            undo.1 -= delta;
            undo.1 <= 0.
        });
    if undone {
        state.draft.undo = None;
    }
    paste(&mut state, clipboard.as_deref_mut(), &mut pending);
    poll(&mut state, delta, &mailbox);
    lists(&mut state, delta);
    wind(&state.draft, &mut clocks, &mut bars);
}

/// Whether the player is in the lobby, where the draft is read on.
fn at_home(state: &LobbyState) -> bool {
    matches!(state.lobby.screen(), Screen::Table | Screen::Build)
        && state.lobby.awaiting().is_none()
}

/// The changed deck goes out before the time is up wherever the player is by
/// then: on the page, in the library, or in another game. [`update`] reads
/// only while they are in the lobby.
pub(in crate::lobby) fn keep_time(mut state: ResMut<LobbyState>, phase: Res<State<DuelPhase>>) {
    if !state.draft.owned(&state) || !Desk::reachable(&state) {
        return;
    }
    let away = *phase.get() != DuelPhase::Closed || !at_home(&state);
    if away || !state.draft.visible(&state) {
        state.bypass_change_detection().draft.turned_away = true;
    }
    if away
        && let Some((what, answer)) = state.draft.request.as_ref().and_then(|request| {
            let answer = request.reply.lock().ok()?.take()?;
            Some((request.what.clone(), answer))
        })
    {
        hear_away(&mut state, &what, answer);
    }
    if out_of_time(&state.draft) {
        register_in_time(&mut state);
    }
}

/// An answer that came while the player is at a table. What the page knows
/// stays: it is compared with the next reading there, which leads into a match
/// that has begun.
fn hear_away(state: &mut LobbyState, what: &What, answer: Result<DraftLobby, Fault>) {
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
        Err(fault) if *what != What::Read => {
            let said = told(state, what, fault);
            state.lobby.say(said);
        }
        Err(_) => (),
    }
}

/// How a refusal is told where its button is not in sight.
fn told(state: &LobbyState, what: &What, fault: Fault) -> String {
    match what {
        What::Deck => Phrase::DraftNotHandedIn.fill(state.lobby.lang(), &[&fault.text]),
        What::Join(_) if fault.many => Phrase::DraftAskInvite.text(state.lobby.lang()).into(),
        _ => fault.text,
    }
}

/// The pod whose password is asked for took the player, or went away.
fn settle_the_question(state: &mut LobbyState) {
    let data = &state.draft.data;
    if data.current.is_some() {
        close_question(state);
    } else if let Some((id, _)) = &state.draft.door.asks
        && !data.rooms.iter().any(|room| room.id == *id)
    {
        close_question(state);
        state.draft.vanished = Some(Phrase::DraftPodClosed);
    }
}

/// The way out of a draft's own match leads to its page, opened again where
/// this client had none open.
pub(in crate::lobby) fn back(state: &mut LobbyState) {
    let ours = matches!(state.lobby.screen(), Screen::Seated(handover)
        if state.draft.owned(state) && state.draft.plays(&handover.game_id));
    if !ours || !Desk::reachable(state) {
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
pub(in crate::lobby) fn know_the_match(mut state: ResMut<LobbyState>, mut asked: Local<String>) {
    let Screen::Seated(handover) = state.lobby.screen() else {
        return;
    };
    if handover.local || handover.watching() || *asked == handover.game_id {
        return;
    }
    asked.clone_from(&handover.game_id);
    if !Desk::reachable(&state) || state.draft.absent {
        return;
    }
    if !state.draft.owned(&state) {
        state.draft = Desk {
            epoch: state.gateway_epoch,
            session: state.lobby.session_serial(),
            ..default()
        };
    }
    if !state.draft.plays(&asked) && state.draft.request.is_none() {
        send(&mut state, None, None, What::Read);
    }
}

/// Writes the seconds where they stand: a ticking clock must not tear down
/// the pack under a pointer.
fn wind(desk: &Desk, clocks: &mut Clocks, bars: &mut Bars) {
    let Some(left) = desk.clock else { return };
    let (words, ink) = (countdown(left), urgency(left));
    for (mut text, mut color) in clocks {
        if text.0 != words {
            text.0.clone_from(&words);
        }
        color.set_if_neq(TextColor(ink));
    }
    let width = share(left, desk.full_time());
    for (mut node, mut color) in bars {
        if node.width != width {
            node.width = width;
        }
        color.set_if_neq(BackgroundColor(ink));
    }
}

/// How much of the bar is left, in steps a pixel wide.
pub(super) fn share(left: f32, full: f32) -> Val {
    Val::Percent(((left / full.max(1.)).clamp(0., 1.) * 120.).ceil() / 1.2)
}

fn paste(
    state: &mut ResMut<LobbyState>,
    clipboard: Option<&mut bevy::clipboard::Clipboard>,
    pending: &mut Option<(u64, bevy::clipboard::ClipboardRead)>,
) {
    let unread = |state: &mut LobbyState| {
        state.draft.error = Phrase::DraftError.text(state.lobby.lang()).into();
    };
    if state.draft.paste {
        state.draft.paste = false;
        *pending = clipboard.map(|c| (state.gateway_epoch, c.fetch_text()));
        if pending.is_none() {
            unread(state);
        }
    }
    let Some((epoch, read)) = pending.as_mut() else {
        return;
    };
    let Some(result) = read.poll_result() else {
        return;
    };
    if *epoch == state.gateway_epoch
        && state.draft.door.tab == Tab::Cube
        && state.draft.data.current.is_none()
    {
        let cards = result
            .ok()
            .filter(|s| s.len() <= 512_000)
            .unwrap_or_default();
        let door = &mut state.draft.door;
        door.cube = cards
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        door.deck = None;
        if door.cube.is_empty() {
            unread(state);
        }
    }
    *pending = None;
}

/// Seconds before the end of the building time in which an unsent deck is
/// registered: enough for a slow line, too little to be missed for building.
const LAST_SECONDS: Duration = Duration::from_secs(5);

/// Whether the player's own deck would be lost with the next few seconds.
/// Once they are over the gateway has registered its suggestion.
fn out_of_time(desk: &Desk) -> bool {
    !desk.sending()
        && desk.in_time.as_deref() != Some(desk.edit.room())
        && desk.view().is_some_and(|v| v.phase == DraftPhase::Building)
        && desk
            .ends
            .and_then(|ends| ends.checked_duration_since(Instant::now()))
            .is_some_and(|left| left <= LAST_SECONDS)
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
    send(state, Some(request), None, What::Deck);
    let note = Phrase::DraftInTime.text(state.lobby.lang());
    state.lobby.note_said(note);
}

fn pause(desk: &Desk) -> f32 {
    if desk.absent {
        return f32::INFINITY;
    }
    match (desk.open, desk.data.current.is_some()) {
        (true, true) => RUNNING,
        (true, false) => WAITING,
        (false, true) => AWAY,
        (false, false) => f32::INFINITY,
    }
}

fn poll(state: &mut ResMut<LobbyState>, delta: f32, mailbox: &Mailbox) {
    let raw = state.bypass_change_detection();
    let Some(request) = raw.draft.request.as_mut() else {
        if let Some((id, door)) = raw.draft.invited.take() {
            let what = What::Join(id.clone());
            let (password, invite) = match door {
                Door::Invite(invite) => (None, Some(invite)),
                Door::Key(key) => (Some(key.password().to_owned()), None),
                Door::Open | Door::Ask(_) => (None, None),
            };
            let request = DraftRequest::Join {
                id,
                password,
                invite,
            };
            send(state, Some(request), None, what);
            return;
        }
        raw.draft.interval += delta;
        // Whether a draft of this account still runs is asked once, so that
        // the lobby can lead back into it.
        let first = !raw.draft.asked;
        if first || raw.draft.interval >= pause(&raw.draft) {
            raw.draft.asked = true;
            send(raw, None, None, What::Read);
        }
        return;
    };
    request.age += delta;
    let reply = request.reply.lock().ok().and_then(|mut slot| slot.take());
    if reply.is_none() && request.age < 30. {
        return;
    }
    let what = request.what.clone();
    raw.draft.request = None;
    raw.draft.interval = 0.;
    let silent = || Fault::silent(Phrase::GatewayUnreachable.text(raw.lobby.lang()).into());
    match reply.unwrap_or_else(|| Err(silent())) {
        Ok(data) => arrived(state, data, &what, mailbox),
        Err(fault) => failed(state, fault, &what),
    }
}

fn arrived(state: &mut ResMut<LobbyState>, mut data: DraftLobby, what: &What, mailbox: &Mailbox) {
    let raw = state.bypass_change_detection();
    raw.draft.noted(&data);
    let left = data.current.as_mut().and_then(|t| t.seconds_left.take());
    if raw.draft.absent {
        state.draft.absent = false;
    }
    let raw = state.bypass_change_detection();
    let heard = *what != What::Read || raw.draft.unreached || raw.draft.failures > 0;
    let game = |data: &DraftLobby| data.current.as_ref().and_then(|t| t.game_id.clone());
    let room = |data: &DraftLobby| data.current.as_ref().map(|t| t.room.id.clone());
    let at = room(&data);
    raw.draft.key = match raw.draft.key_asked.take_if(|_| *what != What::Read) {
        Some(key) => at.map(|id| (id, key)),
        None => raw
            .draft
            .key
            .take()
            .filter(|(id, _)| at.as_ref() == Some(id)),
    };
    if raw.draft.data != data {
        // A match that starts while the player looks on is taken up; one that
        // was running when they came back waits for their press.
        let started = game(&data).filter(|new| {
            game(&raw.draft.data).as_ref() != Some(new)
                && raw.draft.open
                && (*what != What::Read || room(&raw.draft.data) == room(&data))
        });
        let first = room(&raw.draft.data) != room(&data);
        let known = first.then(kept::known).flatten();
        state.draft.apply(data, known);
        if first {
            super::build::take_up(state);
        }
        if *what == What::Leave {
            // Who left knows why it is gone.
            state.draft.vanished = None;
        }
        settle_the_question(state);
        if let Some((id, seen)) = state.draft.journey.seen() {
            kept::keep(id, seen);
        }
        super::build::follow(state);
        if let Some(game) = started {
            enter(state, mailbox, &game);
        }
    }
    let bare = state.draft.clock.is_none() != left.is_none();
    let raw = state.bypass_change_detection();
    raw.draft.turned_away = false;
    raw.draft.wind(left);
    if heard || bare {
        state.draft.failures = 0;
        if *what != What::Read || state.draft.unreached {
            state.draft.unreached = false;
            state.draft.error.clear();
        }
    }
}

fn failed(state: &mut ResMut<LobbyState>, fault: Fault, what: &What) {
    if *what != What::Read {
        state.bypass_change_detection().draft.key_asked = None;
    }
    if fault.absent {
        state.draft.absent = true;
        state.draft.data = DraftLobby::default();
        return;
    }
    let raw = state.bypass_change_detection();
    if !raw.draft.open {
        // The page is closed, so the lobby says it: a deck that went out in
        // the last seconds and was refused is lost otherwise unheard.
        if *what != What::Read {
            let said = told(state, what, fault);
            state.lobby.say(said);
        }
        return;
    }
    if fault.line || *what == What::Read {
        // Drawn again only while the line says something new.
        if raw.draft.failures < PATIENCE {
            state.draft.failures += 1;
        }
        if state.draft.data.current.is_some() {
            return;
        }
    }
    match what {
        What::Pick => {
            state.draft.journey.refused();
            state.draft.moved = true;
            state.draft.card = None;
            // The pack that is there now is asked for at once.
            state.draft.interval = f32::MAX;
            return;
        }
        What::Join(id) => {
            state.draft.interval = f32::MAX;
            let door = &state.draft.data;
            // A pod that is on no list, an invite's most of all, has no line
            // to say it in.
            if door.current.is_none() && door.rooms.iter().any(|room| room.id == *id) {
                if state.draft.door.asks.is_some() {
                    state.lobby.select_all();
                }
                state.draft.door.refused = Some((id.clone(), told(state, what, fault)));
                return;
            }
        }
        _ => {}
    }
    // A refusal the player has not read yet outranks a reading that failed
    // behind it.
    let said = told(state, what, fault);
    let raw = state.bypass_change_detection();
    let writing = *what != What::Read;
    if writing || raw.draft.unreached || raw.draft.error.is_empty() {
        raw.draft.unreached = !writing;
        if raw.draft.error != said {
            state.draft.error = said;
        }
    }
}

/// Seconds an answer to a plain question may take.
const LATE: f32 = 30.;

/// No answer came to a plain question.
struct Lost;

/// What came back for `side`: none while it is on its way.
fn heard(side: &mut Side, delta: f32) -> Option<Result<(u16, Vec<u8>), Lost>> {
    let reply = side.reply.as_ref()?;
    side.age += delta;
    let answer = reply.lock().ok().and_then(|mut slot| slot.take());
    let answer = match answer {
        None if side.age < LATE => return None,
        answer => answer.flatten(),
    };
    side.reply = None;
    side.age = 0.;
    Some(answer.ok_or(Lost))
}

/// The sets to choose from, and the results once the matches run. The page
/// that opens a table asks for the sets too: they say which packs it offers.
fn lists(state: &mut ResMut<LobbyState>, delta: f32) {
    let raw = state.bypass_change_detection();
    let asked = raw.draft.open || raw.play.sheet.is_some() && raw.draft.offered(raw);
    if !asked || raw.draft.absent {
        return;
    }
    if let Some(answer) = heard(&mut raw.draft.shelf_side, delta) {
        let desk = &mut state.draft;
        match answer {
            Ok((200, bytes)) => desk.shelf_side.failed = !desk.shelf.answered(&bytes),
            Ok((404, _)) => desk.shelf.older_gateway(),
            _ => desk.shelf_side.failed = true,
        }
        let [complete, _] = desk.shelf.search("");
        desk.newest = complete.first().and_then(|set| SetCode::of(&set.code));
    } else if raw.draft.shelf.is_empty()
        && raw.draft.shelf_side.reply.is_none()
        && !raw.draft.shelf_side.failed
    {
        raw.draft.shelf_side.reply = Some(http::read(raw, SetShelf::PATH));
    }
    let raw = state.bypass_change_detection();
    let id = raw
        .draft
        .data
        .current
        .as_ref()
        .filter(|t| {
            t.view
                .as_ref()
                .is_some_and(|v| v.phase == DraftPhase::Complete)
        })
        .map(|t| t.room.id.clone());
    let Some(id) = id.filter(|_| !raw.draft.board.missing) else {
        return;
    };
    if let Some(answer) = heard(&mut raw.draft.board.side, delta) {
        match answer {
            Ok((200, bytes)) => {
                if let Some(rows) = board(&bytes)
                    && rows != raw.draft.board.rows
                {
                    state.draft.board.rows = rows;
                }
            }
            Ok((404, _)) => state.draft.board.missing = true,
            _ => {}
        }
        return;
    }
    let side = &mut raw.draft.board.side;
    if side.reply.is_some() {
        return;
    }
    side.age += delta;
    if raw.draft.board.rows.rows.is_empty() || side.age >= WAITING {
        side.age = 0.;
        let path = format!("/lobby/draft/{id}/standings");
        raw.draft.board.side.reply = Some(http::read(raw, &path));
    }
}

/// Bounds every chair of the results before one becomes an index.
fn board(bytes: &[u8]) -> Option<DraftStandings> {
    if bytes.len() > 64 * 1024 {
        return None;
    }
    let board: DraftStandings = serde_json::from_slice(bytes).ok()?;
    let fits = board.rows.len() <= 8
        && board.rows.iter().all(|row| {
            row.seat < 8
                && row.matches.len() <= 8
                && row.matches.iter().all(|played| played.opponent < 8)
        });
    fits.then_some(board)
}
