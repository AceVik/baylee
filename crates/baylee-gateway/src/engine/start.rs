//! Reserve and launch exactly one compatible engine.
use super::{Envelope, LobbyState, Shared, auth, execution, lifecycle, v1};
use crate::admin::TableKind;

/// Asks an agent to start the engine for a game.
///
/// Called once, when a game's seats are decided. The seat sockets do not wait
/// on this: they wait on the engine actually attaching, which is a different
/// and later thing.
///
/// # Errors
/// When no agent has room, or when the game is not one that needs an engine;
/// what [`crate::maintenance::refusal`] says while a deploy or a maintenance
/// holds new games, and [`crate::admission::UPDATING`] for a table that would
/// hold up a release that has waited long. The callers
/// mark the game playing before they call this, so a deploy that reads
/// `/health` after placing the hold counts every game this let through. A
/// game restored after a restart (`keep`) is not a new one and is not held:
/// it is ordered on the artifact its record names, and on nothing else.
pub fn start_engine(state: &Shared, game_id: &str) -> Result<(), &'static str> {
    start(state, game_id, None, None)
}

/// [`start_engine`] for a match of a draft, which looks like any table. The
/// caller holds the drafts, so nobody here may ask them.
///
/// # Errors
/// As [`start_engine`].
pub(crate) fn start_draft_match(state: &Shared, game_id: &str) -> Result<(), &'static str> {
    start(state, game_id, None, Some(TableKind::Draft))
}

pub(crate) fn start_replica(state: &Shared, game_id: &str, job: &str) -> Result<(), &'static str> {
    start(state, game_id, Some(job), None)
}

fn start(
    state: &Shared,
    game_id: &str,
    replica_job: Option<&str>,
    kind: Option<TableKind>,
) -> Result<(), &'static str> {
    let held = crate::maintenance::refusal(state);
    let closed = crate::keep::closed_to_new(state);
    let engine_token = auth::new_token();
    let agent_id = {
        // One short reservation critical section. No await and no hidden setup data.
        // All other users release either lock before acquiring the other one.
        let mut lobby = state.lobby.lock();
        let game = lobby.games.get_mut(game_id).ok_or("no such game")?;
        if let Some(why) = held
            && !game.restored()
        {
            return Err(why);
        }
        if closed && !game.restored() && crate::keep::holds_an_update_up(game) {
            return Err(crate::admission::UPDATING);
        }
        if game.ranked.is_some_and(|b| b.replica.is_some()) != replica_job.is_some() {
            return Err("ranked engine incarnation changed");
        }
        if game.state != LobbyState::Playing || game.agent_id.is_some() {
            return Err("game does not need an engine");
        }
        let preset = game.preset.as_ref().ok_or("no game preset")?;
        // Even a restored or pinned engine may predate the JSON field.
        baylee_core::preset::GameType::check_hosted(preset.house_rules.game_type.as_ref())?;
        if game.ranked.is_some() && !preset.house_rules.modes.is_none() {
            return Err("a ranked duel plays without table modes");
        }
        let variant = execution::standard_variant(preset.house_rules.loop_policy);
        let mut agents = state.agents.lock();
        let pinned = game.execution.as_ref().filter(|identity| {
            game.ranked.is_some()
                || game.restored()
                || identity.variant == baylee_protocol::execution::Variant::Tower
        });
        let (id, execution) = if let Some(required) = pinned {
            if game.ranked.is_some() && required.variant != variant {
                return Err("incompatible ranked rules");
            }
            // An older build an agent keeps is for the games it began and
            // goes on with, nothing else (`Identity::hostable`). A mirrored
            // match says itself which build it began on (`replicate`).
            if !required.valid() && !game.restored() && replica_job.is_none() {
                return Err("only a resumed game runs on an older engine build");
            }
            agents.pick_exact(required)
        } else {
            agents.pick_variant(variant, game.challenge_executor.as_deref())
        }
        .ok_or("no compatible engine capacity")?;
        if preset.house_rules.game_type.is_some()
            && (!execution.supports_game_types()
                || game.ranked.is_some()
                || game.challenge_executor.is_some()
                || game.lab.is_some())
        {
            return Err("this engine does not support that game type");
        }
        let agent = agents.connected.get_mut(&id).ok_or("the agent went away")?;
        let kind = kind.unwrap_or_else(|| TableKind::of(game));
        let order = Envelope {
            msg: Some(v1::envelope::Msg::StartEngine(v1::StartEngine {
                game_id: replica_job.unwrap_or(game_id).to_string(),
                engine_token: engine_token.clone(),
                gateway_url: state.engine_url.clone(),
                execution: execution.to_metadata(),
                kind: kind.key().to_owned(),
            })),
        };
        if agent.tx.send(order).is_err() {
            return Err("the agent went away");
        }
        agent.games.push(replica_job.unwrap_or(game_id).to_string());
        game.engine_job = replica_job.map(str::to_owned);
        game.engine_token_hash = Some(auth::token_hash(&engine_token));
        game.agent_id = Some(id.clone());
        game.engine_local = agent.local;
        game.execution = Some(execution);
        tracing::info!(game_id, agent_id = id, agent = agent.name, "engine ordered");
        id
    };
    lifecycle::watch_start(
        state.clone(),
        replica_job.unwrap_or(game_id).to_string(),
        agent_id,
    );
    Ok(())
}
