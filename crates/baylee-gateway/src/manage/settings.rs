//! What is set at this gateway and may be set from the game client: `GET
//! /manage/settings`, and the orders that change it. What there is to set, and
//! what decides it, is in `crate::settings`; here it is only read out and the
//! orders are carried out.

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use baylee_protocol::seathost::ControlAction;
use serde::Serialize;
use time::OffsetDateTime;

use super::maintenance::ManageMaintenance;
use super::players::Hands;
use super::upkeep::ManageUpkeep;
use crate::admin::{Refusal, db_failed};
use crate::blocks::iso;
use crate::logdetail::{self, Part};
use crate::moderation::By;
use crate::seathost::Ask;
use crate::settings::{Limit, NotSet, Switch};
use crate::{Shared, err, store};

/// What only the operator sets and the page says no more of than whether it is
/// set. Never what it is: most of them are secrets.
const OPERATORS: [&str; 7] = [
    "BAYLEE_ADMIN_TOKEN",
    "BAYLEE_AGENT_TOKEN",
    "BAYLEE_SEATHOST_TOKEN",
    "BAYLEE_FEEDBACK_TOKEN",
    "BAYLEE_FEEDBACK_KEY",
    "BAYLEE_DIRECT_REPORT_KEY",
    "BAYLEE_BACKUP_STAMP",
];

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/settings", get(settings))
}

/// `GET /manage/settings`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageSettings {
    /// @description Player admission. The administrator's door is independent.
    sign_in: &'static str,
    /// @description The environment overrides a saved choice.
    sign_in_locked: bool,
    /// @description This gateway's clock when it answered.
    /// @openapi format: date-time
    at: String,
    /// @description The maintenance that is planned or under way, and what one
    /// would do to the games of this moment.
    maintenance: ManageMaintenance,
    /// @description The limits, in the order the page shows them.
    limits: Vec<ManageLimit>,
    /// @description What is on or off. How updates are taken is a switch too
    /// and stands in `GET /manage/server`.
    switches: Vec<ManageSwitch>,
    /// @description Tidying up the gateway's store.
    upkeep: ManageUpkeep,
    /// @description What of the log says more for a while.
    log: ManageLogDetail,
    /// @description The language models seat agents offer here, each at the
    /// agent that has it.
    models: Vec<ManageModel>,
    /// @description What only the operator sets, and whether it is set.
    operators: Vec<ManageOperators>,
}

/// A limit.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageLimit {
    /// @description Which: `tables` (rooms and games at once),
    /// `tables_a_player` (waiting rooms a player may host),
    /// `ai_seats_a_player` (AI players at the tables one hosts), `guests` (at
    /// once), `reports_an_hour` (bug reports a player may send),
    /// `reconnect_secs` (how long a lost player is waited for),
    /// `room_grace_secs` (how long a room keeps a lost player's chair),
    /// `relayed_calls` (calls whose ends do not reach each other, passed on
    /// here at once).
    key: &'static str,
    /// @description What it is; `null` for no bound, which only the operator
    /// can say.
    value: Option<u64>,
    /// @description What it is where nobody set it.
    usual: u32,
    /// @description The least it may be set to.
    least: u32,
    /// @description The most it may be set to.
    most: u32,
    /// @description The operator's variable decides it, and an order for it is
    /// refused.
    locked: bool,
    #[serde(flatten)]
    set: ManageSetBy,
    /// @description How many there are now, for the limits of the whole
    /// gateway; else `null`.
    now: Option<u64>,
}

/// Since when an administrator has something so, and who.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageSetBy {
    /// @description Since when, `null` where nobody set it from here.
    /// @openapi format: date-time
    since: Option<String>,
    /// @description Who, by their name here; `null` where nobody did, where
    /// this gateway cannot name them, and where they deleted their data here.
    by: Option<String>,
}

/// Something that is on or off.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageSwitch {
    /// @description Which: `chat` (friends and chat), `card_table` (the
    /// gateway reads the card table anew by itself), `ban_lists` (it reads the
    /// Highlander council's list by itself), `call_relay` (it passes calls on
    /// whose ends do not reach each other).
    key: &'static str,
    /// @description Whether it is on.
    on: bool,
    /// @description The operator's variable decides it, and an order for it is
    /// refused.
    locked: bool,
    #[serde(flatten)]
    set: ManageSetBy,
}

/// How much the log says.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageLogDetail {
    /// @description The parts that can say more: `gateway` (all of it), `play`
    /// (rooms, games, the Tower, the Adventure), `chat`, `central` (the link to
    /// Baylee Central and ranked games) and `models` (the seat agents).
    parts: Vec<&'static str>,
    /// @description The part that says more now, `null` for none.
    raised: Option<ManageLogRaised>,
}

/// The part of the log that says more now.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageLogRaised {
    /// @description Which.
    part: &'static str,
    /// @description Until when.
    /// @openapi format: date-time
    until: String,
}

/// A language model at a seat agent.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageModel {
    /// @description The seat agent.
    host: String,
    /// @description The profile's id.
    profile: String,
    /// @description What players see it called.
    name: String,
    /// @description How the agent says it stands.
    /// @openapi
    /// ```yaml
    /// enum: [available, busy, probing, exhausted, needs_login, failing, disabled]
    /// ```
    state: &'static str,
    /// @description Whether it may be seated.
    enabled: bool,
    /// @description Games it plays now.
    games: u32,
}

/// What only the operator sets.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageOperators {
    /// @description The variable.
    name: &'static str,
    /// @description Whether it is set. What it is set to is told to nobody.
    set: bool,
}

/// `GET /manage/settings`.
///
/// @route GET /manage/settings
/// @scope public
/// @operation-id `manage_settings`
/// @summary What is set at this gateway, for its administrator in the client
/// @description Its limits with what each may be and who decides it, its
/// switches, the language models that may be turned on and off, and which of
/// the operator's own settings are set. No secret and no part of one. Changed
/// with `POST /manage/orders`.
/// @tag Administration
/// @security bearer
/// @return 200: `$ManageSettings` "What is set"
/// @insert `ManageRefusals`
async fn settings(State(state): State<Shared>) -> Result<Json<ManageSettings>, Refusal> {
    let guests = store::guest_count(&state.db)
        .await
        .map_err(|e| crate::db_down(&e))?;
    let rows = baylee_db::manage::settings::all(&state.db)
        .await
        .map_err(|e| db_failed(&e))?;
    let upkeep = super::upkeep::stand(&state, &rows)
        .await
        .map_err(|e| db_failed(&e))?;
    let tables = {
        let lobby = state.lobby.lock();
        lobby.waiting().chain(lobby.running()).count() as u64
    };
    let hands = Hands::of(
        &state,
        rows.iter().filter_map(|r| r.changed_by.clone()).collect(),
    )
    .await?;
    let set = |key: &str, locked: bool| {
        let row = rows.iter().find(|row| !locked && row.key == key);
        ManageSetBy {
            since: row.map(|row| iso(row.changed_at)),
            by: row
                .and_then(|row| row.changed_by.as_deref())
                .and_then(|by| hands.named(by)),
        }
    };
    let limits = Limit::ALL.into_iter().map(|limit| {
        let (stands, range) = (state.settings.limit(limit), limit.range());
        ManageLimit {
            key: limit.key(),
            value: stands.is,
            usual: range.usual,
            least: range.least,
            most: range.most,
            locked: stands.locked,
            set: set(&limit.row(), stands.locked),
            now: match limit {
                Limit::Guests => Some(guests),
                Limit::Tables => Some(tables),
                Limit::RelayedCalls => Some(state.calls.sums().rooms as u64),
                _ => None,
            },
        }
    });
    let switches = Switch::ALL.into_iter().map(|switch| {
        let stands = state.settings.switch(switch);
        ManageSwitch {
            key: switch.key(),
            on: stands.is,
            locked: stands.locked,
            set: set(&switch.row(), stands.locked),
        }
    });
    Ok(Json(ManageSettings {
        sign_in: state.auth_mode().as_str(),
        sign_in_locked: state.auth_mode.source() == crate::authmode::Source::Environment,
        at: iso(OffsetDateTime::now_utc()),
        maintenance: super::maintenance::stand(&state),
        limits: limits.collect(),
        switches: switches.collect(),
        upkeep,
        log: ManageLogDetail {
            parts: Part::ALL.map(Part::key).into(),
            raised: state.log.raised().map(|raised| ManageLogRaised {
                part: raised.part.key(),
                until: iso(raised.until),
            }),
        },
        models: models(&state),
        operators: OPERATORS
            .into_iter()
            .map(|name| ManageOperators {
                name,
                set: std::env::var_os(name).is_some_and(|value| !value.is_empty()),
            })
            .collect(),
    }))
}

/// Why something was not set, as the answer to its order.
fn not_set(why: NotSet) -> Refusal {
    match why {
        NotSet::Locked => err(
            StatusCode::CONFLICT,
            "this server's operator has set that, and it is not changed from here",
        ),
        NotSet::Range => err(
            StatusCode::BAD_REQUEST,
            "that is more or less than it may be",
        ),
        NotSet::Store(e) => db_failed(&e),
    }
}

/// Sets the limit called `limit`.
pub(super) async fn limit(state: &Shared, limit: &str, to: u32, by: &By) -> Result<(), Refusal> {
    let limit =
        Limit::of(limit).ok_or_else(|| err(StatusCode::NOT_FOUND, "there is no such limit"))?;
    let set = state.settings.set_limit(&state.db, limit, to, by);
    set.await.map_err(not_set)
}

/// Turns the switch called `switch`.
pub(super) async fn switch(state: &Shared, switch: &str, to: &str, by: &By) -> Result<(), Refusal> {
    let switch =
        Switch::of(switch).ok_or_else(|| err(StatusCode::NOT_FOUND, "there is no such switch"))?;
    let to = match to {
        "on" => true,
        "off" => false,
        _ => return Err(err(StatusCode::BAD_REQUEST, "a switch is `on` or `off`")),
    };
    let set = state.settings.set_switch(&state.db, switch, to, by);
    set.await.map_err(not_set)?;
    match switch {
        Switch::Chat => state.social.turn(to),
        // Read at the next look.
        Switch::CardTable | Switch::BanLists | Switch::CallRelay => {}
    }
    Ok(())
}

/// Has the part of the log called `part` say more for `minutes`.
pub(super) fn log(state: &Shared, part: &str, minutes: u16) -> Result<(), Refusal> {
    let part =
        Part::of(part).ok_or_else(|| err(StatusCode::NOT_FOUND, "the log has no such part"))?;
    if logdetail::raise(state, part, minutes) {
        Ok(())
    } else {
        Err(err(
            StatusCode::CONFLICT,
            "how much the log says cannot be changed now",
        ))
    }
}

/// Lets the model `profile` of the seat agent `host` be seated, or not. A game
/// it plays is played on; the agent keeps the word over a restart, and is told
/// no more of whose word it is than the door it came through.
pub(super) async fn profile(
    state: &Shared,
    host: &str,
    profile: &str,
    enabled: bool,
) -> Result<(), Refusal> {
    let known = models(state)
        .iter()
        .any(|model| model.host == host && model.profile == profile);
    if !known {
        return Err(err(
            StatusCode::NOT_FOUND,
            "no seat agent here has that model",
        ));
    }
    let action = if enabled {
        ControlAction::Enable
    } else {
        ControlAction::Disable
    };
    crate::seathost::ask(state, host, profile, By::CLIENT, Ask::Control(action)).await
}

/// Every model at every seat agent that is connected now.
fn models(state: &Shared) -> Vec<ManageModel> {
    let registry = state.seathosts.lock();
    let hosts = registry.hosts.iter();
    hosts
        .flat_map(|(host, agent)| {
            agent.profiles.iter().map(|model| ManageModel {
                host: host.clone(),
                profile: model.id.clone(),
                name: model.label.clone(),
                state: model.state.word(),
                enabled: model.enabled,
                games: model.games,
            })
        })
        .collect()
}
