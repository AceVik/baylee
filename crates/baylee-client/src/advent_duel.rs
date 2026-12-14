//! Local engine Advent puzzle duels: launch real `baylee_advent`
//! preset matches on the decorated 3D Advent table, record player actions, handle
//! instant `<1s` restarts and clean returns, and submit winning action traces to
//! `POST /v1/advent/complete`.

use crate::{
    Duel, DuelCommand, DuelPhase, InstalledHost,
    feltmat::{ActiveTableTheme, TableTheme},
    lobby::{LobbyState, advent},
    settings::ClientSettings,
};
use baylee_account::advent::{DoorState, Id, Reward};
use baylee_advent::{AdventPuzzleMeta, LocalizedText, PuzzleDifficulty};
use baylee_client_core::{Lang, Phrase};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::PlayerAction;
use bevy::prelude::*;
use std::{
    sync::{Mutex, mpsc},
    time::Duration,
};

/// The puzzle's pill and its Victory/Defeat overlay over the table.
mod hud;

/// Timeout for the gateway puzzle-verification POST.
const COMPLETE_TIMEOUT: Duration = Duration::from_secs(12);

/// Localized badge phrase for an Advent puzzle difficulty tier.
#[must_use]
pub(crate) const fn difficulty_phrase(difficulty: PuzzleDifficulty) -> Phrase {
    match difficulty {
        PuzzleDifficulty::Beginner => Phrase::AdventDifficultyBeginner,
        PuzzleDifficulty::Keywords => Phrase::AdventDifficultyKeywords,
        PuzzleDifficulty::Synergy => Phrase::AdventDifficultySynergy,
        PuzzleDifficulty::Master => Phrase::AdventDifficultyMaster,
    }
}

/// Returns catalog metadata for Advent door `1..=24`.
#[must_use]
pub(crate) fn puzzle_meta(door: u8) -> Option<&'static AdventPuzzleMeta> {
    baylee_advent::meta(door)
}

/// Picks the German or English text from a catalog [`LocalizedText`].
#[must_use]
pub(crate) const fn pick_text(text: LocalizedText, lang: Lang) -> &'static str {
    text.pick(matches!(lang, Lang::De))
}

/// Where the player returns after leaving the Advent puzzle table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ReturnTarget {
    #[default]
    Calendar,
    Gallery,
    Item(Id),
    Equip(Id),
}

/// Final rules outcome of the current Advent puzzle attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PuzzleOutcome {
    Victory,
    Defeat,
}

/// Status of submitting a winning `Vec<PlayerAction>` to `POST /v1/advent/complete`.
///
/// The client never credits a door itself: only the official gateway's replay
/// and Central's answer do (`Unlocked`). Every other state says which link of
/// that chain did not answer, so the player knows whether sending again helps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum SubmissionState {
    #[default]
    Idle,
    Pending,
    Unlocked {
        door_state: Option<DoorState>,
        reward: Option<Box<Reward>>,
    },
    AlreadyClaimed,
    /// No signed session at the official gateway: none selected, a
    /// third-party host (403), or a host without the route (404/405).
    OfficialOnly,
    /// The gateway or Central did not answer usefully (network, timeout,
    /// 401, 429, 5xx). The winning trace stays in `recorded_actions`, so
    /// [`AdventCommand::Resubmit`] sends it again.
    Unavailable,
    /// Central refused the attested win: the door is not released or has
    /// closed, or the account cannot earn it (409).
    Closed,
    /// The gateway replayed the trace and found no win (`verified: false`, 400).
    Rejected,
}

impl SubmissionState {
    /// Whether sending the same winning trace again can change the answer.
    #[must_use]
    pub(crate) const fn can_resend(&self) -> bool {
        matches!(self, Self::Unavailable)
    }
}

/// Active state of an Advent puzzle match on the 3D table.
#[derive(Clone, Debug)]
pub(crate) struct ActivePuzzle {
    pub(crate) year: u16,
    pub(crate) door: u8,
    pub(crate) already_claimed: bool,
    pub(crate) meta: &'static AdventPuzzleMeta,
    pub(crate) recorded_actions: Vec<PlayerAction>,
    last_action_pending: bool,
    pub(crate) hints_revealed: u8,
    pub(crate) outcome: Option<PuzzleOutcome>,
    pub(crate) submission: SubmissionState,
    pub(crate) restarting: bool,
    pub(crate) return_to: ReturnTarget,
}

impl ActivePuzzle {
    pub(crate) fn new(
        year: u16,
        door: u8,
        already_claimed: bool,
        meta: &'static AdventPuzzleMeta,
    ) -> Self {
        Self {
            year,
            door,
            already_claimed,
            meta,
            recorded_actions: Vec::new(),
            last_action_pending: false,
            hints_revealed: 0,
            outcome: None,
            submission: SubmissionState::Idle,
            restarting: false,
            return_to: ReturnTarget::Calendar,
        }
    }

    fn reset_attempt(&mut self) {
        self.recorded_actions.clear();
        self.last_action_pending = false;
        self.outcome = None;
        self.submission = SubmissionState::Idle;
    }

    /// Cycles hints cleanly: `0 -> 1 -> 2 -> 0`.
    pub(crate) fn toggle_hint(&mut self) {
        self.hints_revealed = (self.hints_revealed + 1) % 3;
    }
}

/// Commands emitted by the Advent calendar UI, in-table HUD pill, victory overlay,
/// or `dev-control` harness.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AdventCommand {
    /// Start a local preset puzzle match for door `1..=24` on the festive 3D table.
    Launch {
        year: u16,
        door: u8,
        already_claimed: bool,
    },
    /// Restart the current door preset in place (<1s) without returning to the lobby.
    Restart,
    /// Reveal Hint 1, then Hint 2, then hide hints.
    ToggleHint,
    /// Hide the currently visible hints banner.
    HideHints,
    /// Send the kept winning trace to the gateway again after it could not
    /// be credited (`SubmissionState::can_resend`).
    Resubmit,
    /// Leave the Advent puzzle table cleanly without gateway departure calls.
    Leave(ReturnTarget),
}

#[derive(Debug)]
enum CompletionReply {
    Verified {
        door_state: Option<DoorState>,
        reward: Option<Box<Reward>>,
    },
    Rejected,
    OfficialOnly,
    Closed,
    Unavailable,
}

#[derive(serde::Serialize)]
struct CompleteRequest<'a> {
    year: u16,
    door: u8,
    actions: &'a [PlayerAction],
}

#[derive(serde::Deserialize)]
struct CompleteResponse {
    verified: bool,
    #[serde(default)]
    door_state: Option<DoorState>,
    #[serde(default)]
    reward: Option<Reward>,
}

/// Coordinates active Advent puzzle play, action recording, and gateway unlock.
#[derive(Resource, Default)]
pub(crate) struct AdventDuel {
    pub(crate) active: Option<ActivePuzzle>,
    pub(crate) launch_error: Option<String>,
    pending_http: Option<Mutex<mpsc::Receiver<CompletionReply>>>,
    revision: u64,
}

impl AdventDuel {
    /// Whether the current duel is a local Advent puzzle table.
    #[must_use]
    pub(crate) const fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// Whether an instant puzzle restart is transitioning through `DuelPhase::Closed`.
    #[must_use]
    pub(crate) fn is_restarting(&self) -> bool {
        self.active.as_ref().is_some_and(|p| p.restarting)
    }

    /// Monotonic revision bumped on every HUD-relevant change.
    #[must_use]
    pub(crate) const fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// Records a player-submitted `PlayerAction` during an Advent puzzle match.
    ///
    /// Automation settings (`SetPriorityHold`, the account's ability yields)
    /// are recorded too: the engine passes for the seat while they stand, and
    /// the gateway's replay (`baylee_gamehost::advent_puzzles::verify_solution`)
    /// only reaches the same win when it applies them at the same place.
    pub(crate) fn record_submitted(&mut self, action: &PlayerAction) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if active.outcome.is_some() {
            return;
        }
        active.recorded_actions.push(action.clone());
        active.last_action_pending = true;
    }

    /// Drops the most recently recorded action if the engine refused it.
    pub(crate) fn on_refused(&mut self) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if active.last_action_pending {
            active.recorded_actions.pop();
            active.last_action_pending = false;
        }
    }

    /// Confirms the last submitted action after a new view or choice arrives.
    pub(crate) fn on_accepted(&mut self) {
        if let Some(active) = self.active.as_mut() {
            active.last_action_pending = false;
        }
    }

    /// Recorded actions for the current attempt (empty when not in an Advent puzzle).
    #[cfg(test)]
    #[must_use]
    pub(crate) fn recorded_actions(&self) -> &[PlayerAction] {
        self.active
            .as_ref()
            .map_or(&[], |active| active.recorded_actions.as_slice())
    }
}

/// Registers the Advent puzzle duel controller and its HUD.
pub(crate) fn install(app: &mut App) {
    app.init_resource::<AdventDuel>()
        .add_message::<AdventCommand>()
        .add_message::<crate::Sent>()
        .add_systems(
            Update,
            (
                handle_commands,
                drive_restart.run_if(in_state(DuelPhase::Closed)),
                // After the duel sent and heard this frame's actions, and
                // before the outcome sends the trace: a winning last action
                // is in the trace that goes.
                keep_the_trace.after(crate::DuelSet::Sync),
                sync_outcome.run_if(not(in_state(DuelPhase::Closed))),
                poll_completion,
            )
                .chain(),
        )
        .add_systems(OnEnter(DuelPhase::Closed), on_close_table);
    hud::install(app);
}

/// Keeps the active puzzle's trace from what became of the actions the duel
/// sent (`crate::Sent`), in the order it sent and heard them.
fn keep_the_trace(mut sent: MessageReader<crate::Sent>, mut advent_duel: ResMut<AdventDuel>) {
    for fate in sent.read() {
        match fate {
            crate::Sent::Submitted(action) => advent_duel.record_submitted(action),
            crate::Sent::Accepted => advent_duel.on_accepted(),
            crate::Sent::Refused => advent_duel.on_refused(),
        }
    }
}

fn spawn_puzzle_host(
    door: u8,
    lang: Lang,
) -> Result<(&'static AdventPuzzleMeta, InstalledHost), String> {
    let meta = baylee_advent::meta(door).ok_or_else(|| format!("unknown advent door {door}"))?;
    let preset = baylee_advent::preset(door).map_err(|err| err.to_string())?;
    let you = Phrase::AdventYou.text(lang);
    let opponent = pick_text(meta.opponent, lang);
    let host = crate::host::install(&preset, PlayerId::new(0), &[you, opponent])
        .ok_or_else(|| "failed to start local puzzle engine".to_owned())?;
    Ok((meta, host))
}

#[allow(clippy::too_many_arguments)]
fn handle_commands(
    mut commands: Commands,
    mut events: MessageReader<AdventCommand>,
    mut advent_duel: ResMut<AdventDuel>,
    mut book: Option<ResMut<advent::Book>>,
    mut theme: Option<ResMut<ActiveTableTheme>>,
    mut duel_cmds: MessageWriter<DuelCommand>,
    mut duel: Option<ResMut<Duel>>,
    phase: Option<Res<State<DuelPhase>>>,
    settings: Option<Res<ClientSettings>>,
    lobby: Option<Res<LobbyState>>,
) {
    let lang = settings.as_deref().map_or(Lang::En, |s| Lang::of(&s.lang));
    for event in events.read().copied() {
        match event {
            AdventCommand::Launch {
                year,
                door,
                already_claimed,
            } => {
                if phase
                    .as_deref()
                    .is_some_and(|p| *p.get() != DuelPhase::Closed)
                {
                    continue;
                }
                match spawn_puzzle_host(door, lang) {
                    Ok((meta, host)) => {
                        advent_duel.launch_error = None;
                        advent_duel.pending_http = None;
                        advent_duel.active =
                            Some(ActivePuzzle::new(year, door, already_claimed, meta));
                        advent_duel.touch();
                        if let Some(theme) = theme.as_deref_mut() {
                            theme.0 = TableTheme::Advent { door };
                        }
                        if let Some(book) = book.as_deref_mut() {
                            book.close_for_duel();
                        }
                        commands.insert_resource(host);
                        duel_cmds.write(DuelCommand::Open);
                    }
                    Err(why) => {
                        advent_duel.launch_error = Some(why);
                        advent_duel.touch();
                    }
                }
            }
            AdventCommand::Restart => {
                if let Some(active) = advent_duel.active.as_mut() {
                    active.reset_attempt();
                    active.restarting = true;
                    advent_duel.pending_http = None;
                    advent_duel.touch();
                    if let Some(duel) = duel.as_deref_mut() {
                        duel.departing = false;
                        duel.leave_asked = false;
                    }
                    duel_cmds.write(DuelCommand::Close);
                }
            }
            AdventCommand::ToggleHint => {
                if let Some(active) = advent_duel.active.as_mut() {
                    active.toggle_hint();
                    advent_duel.touch();
                }
            }
            AdventCommand::HideHints => {
                if let Some(active) = advent_duel.active.as_mut()
                    && active.hints_revealed != 0
                {
                    active.hints_revealed = 0;
                    advent_duel.touch();
                }
            }
            AdventCommand::Resubmit => {
                let resend = advent_duel.pending_http.is_none()
                    && advent_duel.active.as_ref().is_some_and(|active| {
                        active.outcome == Some(PuzzleOutcome::Victory)
                            && active.submission.can_resend()
                    });
                if resend {
                    submit(&mut advent_duel, lobby.as_deref());
                }
            }
            AdventCommand::Leave(target) => {
                if let Some(active) = advent_duel.active.as_mut() {
                    active.restarting = false;
                    active.return_to = target;
                    advent_duel.pending_http = None;
                    advent_duel.touch();
                    if let Some(duel) = duel.as_deref_mut() {
                        duel.departing = false;
                        duel.leave_asked = false;
                    }
                    duel_cmds.write(DuelCommand::Close);
                }
            }
        }
    }
}

fn drive_restart(
    mut commands: Commands,
    mut advent_duel: ResMut<AdventDuel>,
    mut theme: Option<ResMut<ActiveTableTheme>>,
    mut duel_cmds: MessageWriter<DuelCommand>,
    settings: Option<Res<ClientSettings>>,
) {
    let Some(door) = advent_duel
        .active
        .as_ref()
        .filter(|p| p.restarting)
        .map(|p| p.door)
    else {
        return;
    };
    let lang = settings.as_deref().map_or(Lang::En, |s| Lang::of(&s.lang));
    match spawn_puzzle_host(door, lang) {
        Ok((meta, host)) => {
            if let Some(active) = advent_duel.active.as_mut() {
                active.meta = meta;
                active.restarting = false;
            }
            advent_duel.launch_error = None;
            advent_duel.touch();
            if let Some(theme) = theme.as_deref_mut() {
                theme.0 = TableTheme::Advent { door };
            }
            commands.insert_resource(host);
            duel_cmds.write(DuelCommand::Open);
        }
        Err(why) => {
            advent_duel.active = None;
            advent_duel.launch_error = Some(why);
            advent_duel.touch();
            if let Some(theme) = theme.as_deref_mut() {
                theme.0 = TableTheme::Standard;
            }
        }
    }
}

fn on_close_table(
    mut advent_duel: ResMut<AdventDuel>,
    mut book: Option<ResMut<advent::Book>>,
    mut theme: Option<ResMut<ActiveTableTheme>>,
    mut equip: Option<MessageWriter<crate::lobby::deck_appearance::EquipReward>>,
) {
    if advent_duel.is_restarting() {
        return;
    }
    let Some(finished) = advent_duel.active.take() else {
        return;
    };
    advent_duel.pending_http = None;
    advent_duel.touch();
    if let Some(theme) = theme.as_deref_mut() {
        theme.0 = TableTheme::Standard;
    }
    if let Some(book) = book.as_deref_mut() {
        book.reopen_after_duel(finished.return_to);
        // The appearance sheet belongs to the lobby. Dispatch only once
        // the table has closed so its opener can check the current session.
        if let ReturnTarget::Equip(item) = finished.return_to
            && book.inventory().iter().any(|entry| entry.id == item)
            && let Some(requests) = equip.as_mut()
        {
            requests.write(crate::lobby::deck_appearance::EquipReward { item });
        }
    }
}

fn sync_outcome(
    duel: Option<Res<Duel>>,
    host: Option<Res<InstalledHost>>,
    mut advent_duel: ResMut<AdventDuel>,
    lobby: Option<Res<LobbyState>>,
) {
    let Some(result) = duel.as_deref().and_then(Duel::ending) else {
        return;
    };
    let duel = duel.as_deref().expect("duel checked above");
    let already_settled = advent_duel
        .active
        .as_ref()
        .is_none_or(|p| p.outcome.is_some());
    if already_settled {
        return;
    }
    let seat = duel
        .display_statics()
        .map_or(PlayerId::new(0), |s| s.your_seat);
    let team = duel.my_team();
    let won = baylee_client_core::interaction::outcome(result, seat, team)
        .won()
        .unwrap_or(false);
    let outcome = if won {
        PuzzleOutcome::Victory
    } else {
        PuzzleOutcome::Defeat
    };
    let Some(active) = advent_duel.active.as_mut() else {
        return;
    };
    active.outcome = Some(outcome);
    // A view acknowledges no particular click. Multiple submissions can share
    // one view, so prefer the actions the local engine actually applied. Keep
    // the event trace for hosts without a complete record at this point.
    if won
        && let Some(bytes) = host.as_deref().and_then(|host| host.0.local_record())
        && let Ok(preset) = baylee_advent::preset(active.door)
        && let Some(actions) =
            baylee_record::winning_inputs(bytes, &preset, 0, baylee_advent::MAX_SOLUTION_ACTIONS)
    {
        active.recorded_actions = actions;
        active.last_action_pending = false;
    }
    advent_duel.touch();
    if won {
        submit(&mut advent_duel, lobby.as_deref());
    }
}

/// The selected gateway and this account's bearer there, when the lobby holds
/// a signed gateway session at all.
fn gateway_session(lobby: Option<&LobbyState>) -> Option<(String, String)> {
    let state = lobby?;
    if state.offline.is_some() || state.central_without_gateway() || state.gateway.is_empty() {
        return None;
    }
    let token = state.lobby.token().filter(|token| !token.is_empty())?;
    Some((state.gateway.clone(), token.to_owned()))
}

/// Sends the active puzzle's winning trace to the selected gateway, which
/// replays it and, on the official host, has Central credit the door. Used
/// for the first send after the win and for every [`AdventCommand::Resubmit`].
fn submit(advent_duel: &mut AdventDuel, lobby: Option<&LobbyState>) {
    let Some(active) = advent_duel.active.as_mut() else {
        return;
    };
    let Some((gateway, token)) = gateway_session(lobby) else {
        active.submission = settle(active.already_claimed, CompletionReply::OfficialOnly);
        advent_duel.touch();
        return;
    };
    let Ok(body) = serde_json::to_vec(&CompleteRequest {
        year: active.year,
        door: active.door,
        actions: &active.recorded_actions,
    }) else {
        active.submission = settle(active.already_claimed, CompletionReply::Unavailable);
        advent_duel.touch();
        return;
    };
    active.submission = SubmissionState::Pending;
    advent_duel.touch();

    let request = completion_request(&gateway, &token, body);
    let (tx, rx) = mpsc::sync_channel(1);
    advent_duel.pending_http = Some(Mutex::new(rx));
    crate::transport::fetch(request, move |answer| {
        let reply = parse_completion_response(answer);
        let _ = tx.send(reply);
    });
}

/// The request that sends a winning trace, `body`, to `gateway` under `token`.
///
/// Its headers are set whole: `ehttp::Request::post` already says
/// `text/plain`, and `Headers::insert` adds a second `Content-Type` beside it
/// rather than replacing it. The gateway reads the first and refused every
/// door with `415` (04.12.2026), which the card could only call unavailable.
fn completion_request(gateway: &str, token: &str, body: Vec<u8>) -> ehttp::Request {
    let url = format!("{}/v1/advent/complete", gateway.trim_end_matches('/'));
    let bearer = format!("Bearer {token}");
    let mut request = ehttp::Request::post(url, body).with_timeout(Some(COMPLETE_TIMEOUT));
    request.headers = ehttp::Headers::new(&[
        ("Accept", "application/json"),
        ("Content-Type", "application/json"),
        ("Authorization", bearer.as_str()),
    ]);
    request
}

/// The state a reply leaves: a door already collected stays collected when
/// this attempt could not be credited, since nothing was lost.
fn settle(already_claimed: bool, reply: CompletionReply) -> SubmissionState {
    match reply {
        CompletionReply::Verified { door_state, reward } => {
            SubmissionState::Unlocked { door_state, reward }
        }
        CompletionReply::Rejected => SubmissionState::Rejected,
        _ if already_claimed => SubmissionState::AlreadyClaimed,
        CompletionReply::OfficialOnly => SubmissionState::OfficialOnly,
        CompletionReply::Closed => SubmissionState::Closed,
        CompletionReply::Unavailable => SubmissionState::Unavailable,
    }
}

/// Reads the gateway's answer (`docs/api/gateway.openapi.yaml`,
/// `complete_advent_puzzle`) by its status: 403 and a missing route mean this
/// host does not credit doors, 409 that Central refused the door, 400 that the
/// trace is no valid submission, and everything else that nobody answered.
fn parse_completion_response(answer: ehttp::Result<ehttp::Response>) -> CompletionReply {
    let response = match answer {
        Ok(response) => response,
        Err(why) => {
            bevy::log::warn!(%why, "advent: the gateway could not be asked to credit the door");
            return CompletionReply::Unavailable;
        }
    };
    if response.status != 200 {
        // The gateway's refusal is one sentence of its own (`ErrorBody`), no
        // secret; the player's card says less, so the log keeps it.
        bevy::log::warn!(
            status = response.status,
            said = %refusal(&response.bytes),
            "advent: the gateway did not credit the door"
        );
    }
    match response.status {
        200 => {}
        400 => return CompletionReply::Rejected,
        403..=405 => return CompletionReply::OfficialOnly,
        409 => return CompletionReply::Closed,
        _ => return CompletionReply::Unavailable,
    }
    let parsed = match serde_json::from_slice::<CompleteResponse>(&response.bytes) {
        Ok(parsed) => parsed,
        Err(why) => {
            bevy::log::warn!(%why, "advent: the gateway's credit could not be read");
            return CompletionReply::Unavailable;
        }
    };
    if parsed.verified {
        CompletionReply::Verified {
            door_state: parsed.door_state,
            reward: parsed.reward.map(Box::new),
        }
    } else {
        CompletionReply::Rejected
    }
}

/// What a refusing gateway said: its `ErrorBody` sentence, else the first
/// bytes of whatever answered in its place (a proxy's page), cut short.
fn refusal(bytes: &[u8]) -> String {
    #[derive(serde::Deserialize)]
    struct Said {
        error: String,
    }
    serde_json::from_slice::<Said>(bytes).map_or_else(
        |_| String::from_utf8_lossy(&bytes[..bytes.len().min(160)]).into_owned(),
        |said| said.error,
    )
}

fn poll_completion(
    mut advent_duel: ResMut<AdventDuel>,
    mut book: Option<ResMut<advent::Book>>,
    mut sounds: Option<MessageWriter<crate::sound::tower::TowerSound>>,
) {
    let reply = match advent_duel
        .pending_http
        .as_mut()
        .and_then(|rx| rx.get_mut().ok())
        .map(|rx| rx.try_recv())
    {
        Some(Ok(reply)) => Some(reply),
        Some(Err(mpsc::TryRecvError::Empty)) | None => None,
        Some(Err(mpsc::TryRecvError::Disconnected)) => Some(CompletionReply::Unavailable),
    };
    let Some(reply) = reply else {
        return;
    };
    advent_duel.pending_http = None;
    let Some(active) = advent_duel.active.as_mut() else {
        return;
    };
    if let CompletionReply::Verified { door_state, reward } = &reply
        && let Some(book) = book.as_deref_mut()
    {
        if reward.is_some()
            && !active.already_claimed
            && let Some(cues) = sounds.as_mut()
        {
            cues.write(crate::sound::tower::TowerSound::RewardReveal);
        }
        book.record_engine_completion(
            active.year,
            active.door,
            *door_state,
            reward.as_deref().cloned(),
        );
    }
    active.submission = settle(active.already_claimed, reply);
    advent_duel.touch();
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_engine::choice::PriorityHold;

    /// The trace is kept from what the duel says became of its actions, in
    /// the order it says it: a refused last action leaves, an accepted one
    /// stays.
    #[test]
    fn the_trace_follows_what_became_of_the_sent_actions() {
        let mut app = App::new();
        app.init_resource::<AdventDuel>()
            .add_message::<crate::Sent>()
            .add_systems(Update, keep_the_trace);
        let meta = puzzle_meta(1).expect("door 1 meta");
        app.world_mut().resource_mut::<AdventDuel>().active =
            Some(ActivePuzzle::new(2026, 1, false, meta));
        for fate in [
            crate::Sent::Submitted(PlayerAction::PassPriority),
            crate::Sent::Accepted,
            crate::Sent::Submitted(PlayerAction::Concede),
            crate::Sent::Refused,
        ] {
            app.world_mut().write_message(fate);
        }
        app.update();
        assert_eq!(
            app.world().resource::<AdventDuel>().recorded_actions(),
            &[PlayerAction::PassPriority]
        );
    }

    #[test]
    fn action_recorder_captures_rules_actions_and_holds_and_pops_refused() {
        let mut duel = AdventDuel::default();
        // Inactive duel records nothing.
        duel.record_submitted(&PlayerAction::PassPriority);
        assert!(duel.recorded_actions().is_empty());

        let meta = puzzle_meta(1).expect("door 1 meta");
        duel.active = Some(ActivePuzzle::new(2026, 1, false, meta));

        let hold = PlayerAction::SetPriorityHold(PriorityHold::UntilStackEmpty { depth: 1 });
        duel.record_submitted(&hold);
        duel.on_accepted();
        assert_eq!(
            duel.recorded_actions(),
            std::slice::from_ref(&hold),
            "a hold passes for the seat, so the replay needs it"
        );

        duel.record_submitted(&PlayerAction::PassPriority);
        duel.on_accepted();
        duel.record_submitted(&PlayerAction::Concede);
        duel.on_refused();
        assert_eq!(
            duel.recorded_actions(),
            &[hold.clone(), PlayerAction::PassPriority]
        );

        // Second refusal after already popped does not pop accepted action.
        duel.on_refused();
        assert_eq!(duel.recorded_actions(), &[hold, PlayerAction::PassPriority]);
    }

    #[test]
    fn hints_cycle_through_zero_one_two_and_back_to_hidden() {
        let meta = puzzle_meta(5).expect("door 5 meta");
        let mut puzzle = ActivePuzzle::new(2026, 5, false, meta);
        assert_eq!(puzzle.hints_revealed, 0);
        puzzle.toggle_hint();
        assert_eq!(puzzle.hints_revealed, 1);
        puzzle.toggle_hint();
        assert_eq!(puzzle.hints_revealed, 2);
        puzzle.toggle_hint();
        assert_eq!(puzzle.hints_revealed, 0);
    }

    /// What the client makes of the gateway answering `status` with `body`.
    fn reply(status: u16, body: &[u8]) -> CompletionReply {
        parse_completion_response(Ok(ehttp::Response {
            url: "http://127.0.0.1/v1/advent/complete".into(),
            ok: status == 200,
            status,
            status_text: String::new(),
            bytes: body.to_vec(),
            headers: ehttp::Headers::default(),
        }))
    }

    /// The official gateway's answer for door 2 on 04.12.2026, a framed
    /// playmat, reads as a credit.
    #[test]
    fn a_live_playmat_credit_reads_as_unlocked() {
        let live = br#"{"verified":true,"door_state":"claimed","reward":{"id":[1,162,28,142,179,43,115,67,163,56,13,56,241,115,145,191],"kind":"playmat","title":{"de":"Tavernenlaterne","en":"Tavern Lantern"},"asset":{"mat_framing":{"duel":{"focus":[2643,4190],"safe":[1500,1810,3232,5714]},"variants":[{"seats":4,"allies":2,"sides":2,"framing":{"focus":[2661,4190],"safe":[2107,2730,3161,5683]}}]},"tier":"standard","digest":[195,245,173,193,149,116,76,76,227,117,51,4,137,172,116,77,209,71,19,37,133,169,144,142,150,93,18,215,242,150,99,238],"size":1711292,"mime":"image/webp","width":1672,"height":941},"year":2026,"door":2,"earned_at":1796376045}}"#;
        assert!(matches!(
            reply(200, live),
            CompletionReply::Verified {
                door_state: Some(DoorState::Claimed),
                reward: Some(_)
            }
        ));
    }

    /// One `Content-Type`, JSON's: with a second one (`text/plain`, which
    /// `ehttp::Request::post` sets) the gateway answered every door `415`.
    #[test]
    fn a_trace_goes_out_as_json_and_only_as_json() {
        let request = completion_request("https://gateway.example/", "t0k3n", b"{}".to_vec());
        assert_eq!(request.url, "https://gateway.example/v1/advent/complete");
        let named = |name: &str| {
            request
                .headers
                .headers
                .iter()
                .filter(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(named("content-type"), ["application/json"]);
        assert_eq!(named("authorization"), ["Bearer t0k3n"]);
        assert_eq!(request.timeout, Some(COMPLETE_TIMEOUT));
    }

    #[test]
    fn a_refusal_is_logged_as_the_gateway_said_it() {
        assert_eq!(
            refusal(br#"{"error":"missing session"}"#),
            "missing session"
        );
        assert_eq!(refusal(b"<html>502</html>"), "<html>502</html>");
        assert_eq!(refusal(&[b'x'; 400]).len(), 160);
    }

    #[test]
    fn completion_response_parser_handles_verified_rejected_and_missing_route_gracefully() {
        assert!(matches!(
            reply(
                200,
                br#"{"verified":true,"door_state":"claimed","reward":null}"#
            ),
            CompletionReply::Verified {
                door_state: Some(DoorState::Claimed),
                reward: None
            }
        ));
        assert!(matches!(
            reply(
                200,
                br#"{"verified":false,"door_state":null,"reward":null}"#
            ),
            CompletionReply::Rejected
        ));
        // An old or third-party host without the route credits no door.
        assert!(matches!(reply(404, b""), CompletionReply::OfficialOnly));
        assert!(matches!(
            parse_completion_response(Err("offline".into())),
            CompletionReply::Unavailable
        ));
    }

    /// Each gateway refusal (`routes/advent.rs`) names its own link of the
    /// chain; only the transient ones offer a resend.
    #[test]
    fn every_gateway_refusal_maps_to_the_state_that_names_it() {
        for (status, expected) in [
            (400, SubmissionState::Rejected),
            (401, SubmissionState::Unavailable),
            (403, SubmissionState::OfficialOnly),
            (404, SubmissionState::OfficialOnly),
            (405, SubmissionState::OfficialOnly),
            (409, SubmissionState::Closed),
            (429, SubmissionState::Unavailable),
            (500, SubmissionState::Unavailable),
            (503, SubmissionState::Unavailable),
        ] {
            let state = settle(false, reply(status, br#"{"error":"refused"}"#));
            assert_eq!(state, expected, "status {status}");
            assert_eq!(state.can_resend(), status == 401 || status >= 429);
        }
        // A 200 that is not the documented body is no credit.
        assert_eq!(
            settle(false, reply(200, b"<html>")),
            SubmissionState::Unavailable
        );
    }

    #[test]
    fn a_collected_door_stays_collected_when_this_send_fails() {
        for reply in [
            CompletionReply::OfficialOnly,
            CompletionReply::Closed,
            CompletionReply::Unavailable,
        ] {
            assert_eq!(settle(true, reply), SubmissionState::AlreadyClaimed);
        }
        assert_eq!(
            settle(true, CompletionReply::Rejected),
            SubmissionState::Rejected
        );
    }

    #[test]
    fn without_a_gateway_session_the_win_is_not_credited_and_not_sent() {
        let mut duel = AdventDuel::default();
        let meta = puzzle_meta(1).expect("door 1 meta");
        let mut active = ActivePuzzle::new(2026, 1, false, meta);
        active.outcome = Some(PuzzleOutcome::Victory);
        active.recorded_actions.push(PlayerAction::PassPriority);
        duel.active = Some(active);
        submit(&mut duel, None);
        let active = duel.active.as_ref().unwrap();
        assert_eq!(active.submission, SubmissionState::OfficialOnly);
        assert!(duel.pending_http.is_none(), "nothing was sent");
        assert_eq!(
            active.recorded_actions,
            [PlayerAction::PassPriority],
            "the trace is kept"
        );
    }

    #[test]
    fn real_engine_catalog_covers_all_24_doors_and_presets_build() {
        assert!(puzzle_meta(0).is_none());
        assert!(puzzle_meta(25).is_none());
        for door in 1..=24 {
            let meta = puzzle_meta(door).expect("every door 1..=24 has metadata");
            assert_eq!(meta.door, door);
            assert!(!meta.title.de.is_empty());
            assert!(!meta.title.en.is_empty());
            assert!(!meta.goal.de.is_empty());
            assert!(!meta.goal.en.is_empty());
            assert!(meta.max_turns >= 1);
            let preset = baylee_advent::preset(door).expect("preset builds cleanly");
            assert!(preset.validate().is_ok(), "door {door} preset validates");
        }
    }
}
