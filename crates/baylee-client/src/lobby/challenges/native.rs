//! Network effects run on the Central account's existing bounded worker.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::challenges::{Work, api};

pub(super) struct Finished {
    work: Work,
    responses: Vec<api::Response>,
    failed: bool,
    refusal: Option<baylee_account::Error>,
    ordinary: bool,
    seat: Option<(
        api::Attempt,
        baylee_account::Admission,
        baylee_account::ChallengeSeat,
    )>,
}

#[cfg(any(test, feature = "dev-control"))]
impl Finished {
    /// What the rendering fixture answers a job with: Central's replies and
    /// no seat, since it has no host to seat anyone at.
    pub(super) fn answered(work: Work, responses: Vec<api::Response>) -> Self {
        Self {
            work,
            responses,
            failed: false,
            refusal: None,
            ordinary: false,
            seat: None,
        }
    }
}

/// Answers a job as the account's worker would, for a test that has none.
#[cfg(test)]
pub(in crate::lobby) fn answer_for_test(
    state: &LobbyState,
    work: Work,
    responses: Vec<api::Response>,
) {
    *state.challenges.inbox.lock().expect("the inbox") = Some(Finished::answered(work, responses));
}

fn session(state: &mut LobbyState) -> Option<central::Handle> {
    let handle = state.central_handle();
    let unchanged = match (&handle, &state.challenges.session) {
        (Some(a), Some(b)) => a.same_session(b),
        (None, None) => true,
        _ => false,
    };
    if !unchanged {
        // Old jobs retain the old mailbox, so they cannot populate this account's screen.
        state.challenges = Ui {
            session: handle.clone(),
            ..Ui::default()
        };
    }
    handle
}

/// Restore UI context only after the ordinary gateway reply passed its epoch check.
pub(in crate::lobby) fn seated(state: &mut LobbyState, event: &LobbyEvent) {
    match event {
        LobbyEvent::ChallengeSeated { seat, challenge } => {
            session(state);
            state.challenges.playing = Some((*challenge, seat.game_id.clone()));
        }
        LobbyEvent::Seated(_) | LobbyEvent::TowerSeated { .. } => state.challenges.playing = None,
        _ => {}
    }
}

pub(in crate::lobby) fn ask(state: &mut LobbyState, action: Action) {
    if !ready(state) {
        return;
    }
    let Some(handle) = session(state) else {
        return;
    };
    let action = if action == Action::Refresh {
        state
            .challenges
            .returning
            .map_or(action, |(_, game)| Action::Restore(game))
    } else {
        action
    };
    let Some(work) = state
        .challenges
        .model
        .act(action, *uuid::Uuid::now_v7().as_bytes())
    else {
        return;
    };
    let retry = work.clone();
    let inbox = Arc::clone(&state.challenges.inbox);
    #[cfg(feature = "dev-control")]
    if super::visual_fixture::answer(state, &work, &inbox) {
        return;
    }
    if !handle.submit(async move |account| {
        let mut finished = Finished {
            work,
            responses: Vec::new(),
            failed: false,
            refusal: None,
            ordinary: false,
            seat: None,
        };
        for request in &finished.work.requests {
            match account.challenges(request.clone()).await {
                Ok(response) => finished.responses.push(response),
                Err(baylee_account::Error::Rejected) if finished.work.restoring => {
                    finished.ordinary = true;
                    break;
                }
                Err(error) => {
                    finished.failed = true;
                    finished.refusal = Some(error);
                    break;
                }
            }
        }
        if finished.work.play && !finished.failed {
            let attempt = finished.work.resume.as_ref().or_else(|| {
                finished
                    .responses
                    .iter()
                    .find_map(|response| match response {
                        api::Response::Attempt { attempt } => Some(attempt),
                        api::Response::Tower { response } => match &**response {
                            baylee_client_core::tower::api::Response::Run { run } => {
                                run.attempt.as_ref()
                            }
                            _ => None,
                        },
                        _ => None,
                    })
            });
            match attempt.filter(|attempt| attempt.state.active()) {
                Some(attempt) => match account.play_challenge(attempt.id).await {
                    Ok(seat) => finished.seat = Some(seat),
                    Err(error) => {
                        finished.failed = true;
                        finished.refusal = Some(error);
                    }
                },
                None => finished.failed = true,
            }
        }
        if let Ok(mut slot) = inbox.lock() {
            *slot = Some(finished);
        }
    }) {
        state.challenges.model.receive(&retry, Vec::new(), true);
    }
}

/// How long a blocking request may be out before its controls say so
/// (`State::slow`). An answer that comes sooner never greys a button for the
/// blink in between: the press is refused meanwhile, and nothing shows it.
const SLOW_SECS: f64 = 0.6;

/// Whether a task's page stands on screen with everything it shows read:
/// the one place a re-read passes unseen, since nothing of the Tower or of
/// the calendar is drawn there.
fn standing(state: &LobbyState) -> bool {
    let model = &state.challenges.model;
    state.hub == Hub::Challenges
        && !state.echoes.opened
        && !model.tower.opened
        && model.selected.is_some()
        && model.loaded
        && !model.failed
}

/// Takes the answer to a standing page's re-read in without the lobby
/// noticing, and says the page has changed only if what it shows has.
fn take_in_unseen(state: &mut ResMut<LobbyState>, reply: Finished) {
    let before = state.challenges.model.sight();
    let unseen = state.bypass_change_detection();
    unseen
        .challenges
        .model
        .receive(&reply.work, reply.responses, false);
    let settled = unseen.challenges.pending_result && !pending_result(unseen);
    if settled {
        unseen.challenges.pending_result = false;
    }
    if settled || unseen.challenges.model.sight() != before {
        state.set_changed();
    }
}

#[allow(clippy::too_many_lines)] // one reply's whole way in, then the re-read clock
pub(in crate::lobby) fn tick(
    time: Res<Time>,
    mut state: ResMut<LobbyState>,
    mut clock: Local<(f64, bool)>,
    mut waited: Local<Option<f64>>,
) {
    // Avoid marking the entire lobby changed on idle frames.
    let changed_session = match (state.central_handle(), &state.challenges.session) {
        (Some(a), Some(b)) => !a.same_session(b),
        (None, None) => false,
        _ => true,
    };
    if changed_session {
        session(&mut state);
    }
    let mut reply = state
        .challenges
        .inbox
        .lock()
        .ok()
        .and_then(|mut slot| slot.take());
    // The minute's re-read of a page that stands is taken in unseen, and the
    // page is drawn again only if what it shows has changed. Twice a minute
    // (every ten seconds beside an open attempt) the whole tree was torn
    // down and built again to show the same scores.
    let quiet = reply.as_ref().is_some_and(|reply| {
        reply.refusal.is_none() && !reply.failed && !reply.work.restoring && reply.seat.is_none()
    }) && state.challenges.model.rereading()
        && standing(&state);
    if let Some(reply) = reply.take_if(|_| quiet) {
        take_in_unseen(&mut state, reply);
        clock.0 = time.elapsed_secs_f64();
    }
    if let Some(reply) = reply {
        // A reservation Central refuses with `Conflict` is held by another
        // open attempt of the same cadence: the page names it once the
        // account's progress is read again (`State::holder`).
        let held = reply.refusal == Some(baylee_account::Error::Conflict)
            && reply.work.play
            && reply.work.resume.is_none();
        if let Some(error) = reply.refusal {
            if error == baylee_account::Error::TermsRequired {
                central::require_terms(&mut state);
            }
            state.challenges.model.tower.refused(error);
        }
        state
            .challenges
            .model
            .receive(&reply.work, reply.responses, reply.failed);
        clock.0 = time.elapsed_secs_f64();
        if held {
            state.challenges.model.begin_held();
            ask(&mut state, Action::Refresh);
            return;
        }
        if reply.work.restoring && !reply.failed {
            let returning = state.challenges.returning.take();
            if reply.ordinary
                && let Some((task, _)) = returning
            {
                ask(&mut state, Action::Select(task));
            } else {
                ask(&mut state, Action::Refresh);
            }
            return;
        }
        if state.challenges.pending_result && !pending_result(&state) {
            state.challenges.pending_result = false;
        }
        if let Some((attempt, admission, seat)) = reply.seat {
            enter(&mut state, attempt, admission, seat);
            return;
        }
    }
    // The Play screen's Daily and Weekly tiles read the calendar wherever the
    // hub draws them, the Gateways tab Central's sign-in lands on included.
    let showing = (state.showing_play() || state.hub == Hub::Challenges && !state.echoes.opened)
        && ready(&state)
        && (state.hub == Hub::Challenges || state.can_play_online());
    let opened = showing && !clock.1;
    clock.1 = showing;
    if showing
        && !state.challenges.model.busy
        && state.challenges.model.confirmation.is_none()
        && !state.challenges.model.tower.abandoning
        && state.challenges.model.tower.upgrade.is_none()
        && (opened
            || (!state.challenges.model.loaded && !state.challenges.model.failed)
            || time.elapsed_secs_f64() - clock.0
                >= if state.challenges.model.active.is_empty()
                    && !state
                        .challenges
                        .model
                        .tower
                        .run
                        .as_ref()
                        .is_some_and(|run| run.progress.phase.active())
                {
                    60.0
                } else {
                    10.0
                })
    {
        clock.0 = time.elapsed_secs_f64();
        if standing(&state) && state.challenges.returning.is_none() {
            // Asking changes nothing a standing page shows.
            ask(state.bypass_change_detection(), Action::Refresh);
            if !state.challenges.model.rereading() {
                state.set_changed();
            }
        } else {
            ask(&mut state, Action::Refresh);
        }
    }
    // A wait that has grown long says so on the controls it holds.
    if state.challenges.model.blocking() {
        let since = *waited.get_or_insert(time.elapsed_secs_f64());
        if !state.challenges.model.slow && time.elapsed_secs_f64() - since >= SLOW_SECS {
            state.challenges.model.slow = true;
        }
    } else if waited.is_some() {
        *waited = None;
    }
}

/// Acceptance may still be finishing the account migration after its sheet closes.
fn ready(state: &LobbyState) -> bool {
    state.can_enter_challenges()
        && !state.central_terms_pending()
        && state.terms_subject != crate::lobby::front::terms::Subject::Central
}

fn pending_result(state: &LobbyState) -> bool {
    let ui = &state.challenges;
    ui.model.busy
        || ui.model.failed
        || ui
            .model
            .active
            .iter()
            .any(|attempt| Some(attempt.challenge) == ui.pending_task)
        || ui.model.tower.run.as_ref().is_some_and(|run| {
            run.progress.phase == baylee_client_core::tower::api::Phase::Playing
                && Some(run.encounter.id) == ui.pending_task
        })
}

fn enter(
    state: &mut LobbyState,
    attempt: api::Attempt,
    mut admission: baylee_account::Admission,
    mut seat: baylee_account::ChallengeSeat,
) {
    state.challenges.playing = Some((attempt.challenge, seat.game_id.clone()));
    let lang = state.lobby.lang();
    state.gateway_epoch = state.gateway_epoch.wrapping_add(1);
    state.gateway = attempt.host;
    state.gateway_selected = true;
    state.art_cache = false;
    state.offline = None;
    state.local_decks = None;
    state.connected = false;
    state.room_away = false;
    state.lobby = Lobby::new();
    state.lobby.set_lang(lang);
    state.lobby.set_gateway_ready(true);
    let _ = state.lobby.apply(LobbyEvent::LoggedIn {
        token: std::mem::take(&mut admission.token),
        username: admission.username.take(),
    });
    state.lobby.set_central_bound(true);
    if let Some(renew_in) = admission.renew_in {
        let token = state.lobby.token().unwrap_or_default().to_string();
        let _ = state
            .lobby
            .apply(LobbyEvent::BearerRenewed { token, renew_in });
    }
    state
        .lobby
        .enter_challenge(client_core::lobby::SeatHandover {
            game_id: seat.game_id,
            seat: seat.seat,
            seat_token: std::mem::take(&mut *seat.seat_token),
            local: false,
        });
}

pub(in crate::lobby) fn returned(mut state: ResMut<LobbyState>, duel: Option<Res<crate::Duel>>) {
    if matches!(state.lobby.screen(), Screen::Replay(_)) {
        return;
    }
    let Some((task, game)) = state.challenges.playing.as_ref() else {
        return;
    };
    let task = *task;
    let game = uuid::Uuid::parse_str(game)
        .ok()
        .map(|game| *game.as_bytes());
    state.challenges.playing = None;
    state.challenges.pending_result = duel.as_deref().is_some_and(|duel| duel.ending().is_some());
    state.challenges.pending_task = Some(task);
    state.challenges.returning = game.map(|game| (task, game));
    state.hub = Hub::Challenges;
    if state
        .challenges
        .model
        .tower
        .run
        .as_ref()
        .is_some_and(|run| run.encounter.id == task)
    {
        state.challenges.model.tower.opened = true;
        state.challenges.model.selected = None;
    } else {
        state.challenges.model.selected = Some(task);
    }
    ask(&mut state, Action::Refresh);
}
