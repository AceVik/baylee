//! Local engine Advent puzzle duels: launch real `baylee_gamehost::advent_puzzles`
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
use baylee_client_core::{Lang, Phrase};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::PlayerAction;
use baylee_gamehost::advent_puzzles::{self, AdventPuzzleMeta, PuzzleDifficulty};
use bevy::prelude::*;
use std::{
    sync::{Mutex, mpsc},
    time::Duration,
};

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
    advent_puzzles::meta(door)
}

/// Picks the German or English text from a catalog [`advent_puzzles::LocalizedText`].
#[must_use]
pub(crate) const fn pick_text(text: advent_puzzles::LocalizedText, lang: Lang) -> &'static str {
    text.pick(matches!(lang, Lang::De))
}

/// Where the player returns after leaving the Advent puzzle table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ReturnTarget {
    #[default]
    Calendar,
    Gallery,
    Item(Id),
}

/// Final rules outcome of the current Advent puzzle attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PuzzleOutcome {
    Victory,
    Defeat,
}

/// Status of submitting a winning `Vec<PlayerAction>` to `POST /v1/advent/complete`.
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
    OfflineLocal,
    Rejected,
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
    /// Leave the Advent puzzle table cleanly without gateway departure calls.
    Leave(ReturnTarget),
}

enum CompletionReply {
    Verified {
        door_state: Option<DoorState>,
        reward: Option<Box<Reward>>,
    },
    Rejected,
    OfflineLocal,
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
    /// Automation settings (`SetPriorityHold`, etc.) are omitted so the action
    /// log matches deterministic rules-only verification cleanly.
    pub(crate) fn record_submitted(&mut self, action: &PlayerAction) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if active.outcome.is_some() || action.is_automation_setting() {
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
        .add_systems(
            Update,
            (
                handle_commands,
                drive_restart.run_if(in_state(DuelPhase::Closed)),
                sync_outcome.run_if(not(in_state(DuelPhase::Closed))),
                poll_completion,
            )
                .chain(),
        )
        .add_systems(OnEnter(DuelPhase::Closed), on_close_table);
    crate::hud::advent::install(app);
}

fn spawn_puzzle_host(
    door: u8,
    lang: Lang,
) -> Result<(&'static AdventPuzzleMeta, InstalledHost), String> {
    let meta = advent_puzzles::meta(door).ok_or_else(|| format!("unknown advent door {door}"))?;
    let preset = advent_puzzles::preset(door).map_err(|err| err.to_string())?;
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
    }
}

fn sync_outcome(
    duel: Option<Res<Duel>>,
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
    let submit_payload = {
        let Some(active) = advent_duel.active.as_mut() else {
            return;
        };
        active.outcome = Some(outcome);
        if won {
            Some((
                active.year,
                active.door,
                active.already_claimed,
                active.recorded_actions.clone(),
            ))
        } else {
            None
        }
    };
    advent_duel.touch();

    let Some((year, door, already_claimed, actions)) = submit_payload else {
        return;
    };
    let gateway_auth = lobby.as_deref().and_then(|state| {
        if state.offline.is_some() || state.central_without_gateway() || state.gateway.is_empty() {
            return None;
        }
        let token = state.lobby.token()?;
        if token.is_empty() {
            return None;
        }
        Some((state.gateway.clone(), token.to_owned()))
    });

    let Some((gateway, token)) = gateway_auth else {
        if let Some(active) = advent_duel.active.as_mut() {
            active.submission = if already_claimed {
                SubmissionState::AlreadyClaimed
            } else {
                SubmissionState::OfflineLocal
            };
        }
        advent_duel.touch();
        return;
    };

    if let Some(active) = advent_duel.active.as_mut() {
        active.submission = SubmissionState::Pending;
    }
    advent_duel.touch();

    let Ok(body) = serde_json::to_vec(&CompleteRequest {
        year,
        door,
        actions: &actions,
    }) else {
        if let Some(active) = advent_duel.active.as_mut() {
            active.submission = SubmissionState::OfflineLocal;
        }
        advent_duel.touch();
        return;
    };

    let url = format!("{}/v1/advent/complete", gateway.trim_end_matches('/'));
    let mut request = ehttp::Request::post(url, body).with_timeout(Some(COMPLETE_TIMEOUT));
    request.headers.insert("Content-Type", "application/json");
    request
        .headers
        .insert("Authorization", format!("Bearer {token}"));

    let (tx, rx) = mpsc::sync_channel(1);
    advent_duel.pending_http = Some(Mutex::new(rx));
    crate::transport::fetch(request, move |answer| {
        let reply = parse_completion_response(answer);
        let _ = tx.send(reply);
    });
}

fn parse_completion_response(answer: ehttp::Result<ehttp::Response>) -> CompletionReply {
    let Ok(response) = answer else {
        return CompletionReply::OfflineLocal;
    };
    if response.status != 200 {
        return CompletionReply::OfflineLocal;
    }
    let Ok(parsed) = serde_json::from_slice::<CompleteResponse>(&response.bytes) else {
        return CompletionReply::OfflineLocal;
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

fn poll_completion(mut advent_duel: ResMut<AdventDuel>, mut book: Option<ResMut<advent::Book>>) {
    let reply = match advent_duel
        .pending_http
        .as_mut()
        .and_then(|rx| rx.get_mut().ok())
        .map(|rx| rx.try_recv())
    {
        Some(Ok(reply)) => Some(reply),
        Some(Err(mpsc::TryRecvError::Empty)) | None => None,
        Some(Err(mpsc::TryRecvError::Disconnected)) => Some(CompletionReply::OfflineLocal),
    };
    let Some(reply) = reply else {
        return;
    };
    advent_duel.pending_http = None;
    let Some(active) = advent_duel.active.as_mut() else {
        return;
    };
    match reply {
        CompletionReply::Verified { door_state, reward } => {
            if let Some(book) = book.as_deref_mut() {
                book.record_engine_completion(
                    active.year,
                    active.door,
                    door_state,
                    reward.as_deref().cloned(),
                );
            }
            active.submission = SubmissionState::Unlocked { door_state, reward };
        }
        CompletionReply::Rejected => {
            active.submission = SubmissionState::Rejected;
        }
        CompletionReply::OfflineLocal => {
            active.submission = if active.already_claimed {
                SubmissionState::AlreadyClaimed
            } else {
                SubmissionState::OfflineLocal
            };
        }
    }
    advent_duel.touch();
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_engine::choice::PriorityHold;

    #[test]
    fn action_recorder_captures_rules_actions_skips_automation_and_pops_refused() {
        let mut duel = AdventDuel::default();
        // Inactive duel records nothing.
        duel.record_submitted(&PlayerAction::PassPriority);
        assert!(duel.recorded_actions().is_empty());

        let meta = puzzle_meta(1).expect("door 1 meta");
        duel.active = Some(ActivePuzzle::new(2026, 1, false, meta));

        duel.record_submitted(&PlayerAction::SetPriorityHold(PriorityHold::Always));
        assert!(
            duel.recorded_actions().is_empty(),
            "automation settings must not enter verified action sequence"
        );

        duel.record_submitted(&PlayerAction::PassPriority);
        duel.on_accepted();
        duel.record_submitted(&PlayerAction::Concede);
        duel.on_refused();
        assert_eq!(duel.recorded_actions(), &[PlayerAction::PassPriority]);

        // Second refusal after already popped does not pop accepted action.
        duel.on_refused();
        assert_eq!(duel.recorded_actions(), &[PlayerAction::PassPriority]);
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

    #[test]
    fn completion_response_parser_handles_verified_rejected_and_missing_route_gracefully() {
        let ok = ehttp::Response {
            url: "http://127.0.0.1/v1/advent/complete".into(),
            ok: true,
            status: 200,
            status_text: "OK".into(),
            bytes: br#"{"verified":true,"door_state":"claimed","reward":null}"#.to_vec(),
            headers: ehttp::Headers::default(),
        };
        assert!(matches!(
            parse_completion_response(Ok(ok)),
            CompletionReply::Verified {
                door_state: Some(DoorState::Claimed),
                reward: None
            }
        ));

        let rejected = ehttp::Response {
            url: "http://127.0.0.1/v1/advent/complete".into(),
            ok: true,
            status: 200,
            status_text: "OK".into(),
            bytes: br#"{"verified":false,"door_state":null,"reward":null}"#.to_vec(),
            headers: ehttp::Headers::default(),
        };
        assert!(matches!(
            parse_completion_response(Ok(rejected)),
            CompletionReply::Rejected
        ));

        let not_found = ehttp::Response {
            url: "http://127.0.0.1/v1/advent/complete".into(),
            ok: false,
            status: 404,
            status_text: "Not Found".into(),
            bytes: Vec::new(),
            headers: ehttp::Headers::default(),
        };
        assert!(matches!(
            parse_completion_response(Ok(not_found)),
            CompletionReply::OfflineLocal
        ));

        assert!(matches!(
            parse_completion_response(Err("offline".into())),
            CompletionReply::OfflineLocal
        ));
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
            let preset = advent_puzzles::preset(door).expect("preset builds cleanly");
            assert!(preset.validate().is_ok(), "door {door} preset validates");
        }
    }
}
