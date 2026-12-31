//! `POST /manage/orders`: the orders about the gateway itself, all through one
//! address. Each is one word of `OrderClaim` with everything it is about, and
//! the token says the same word for word, so the body has nothing that Central
//! did not sign. What they come to is written in the module each belongs to and
//! named in [`carry`] alone.
//!
//! The orders about play and people have addresses of their own, because each
//! says something beside its token: a reason, a text, an end.

use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::{Extension, Router, routing::post};
use baylee_companions::order::What;
use central_crypto::jwt::OrderClaim;
use serde::Deserialize;
use zeroize::Zeroizing;

use super::machine::orders as machine;
use super::orders::{about_play, by, carried, read};
use super::{maintenance, secret, settings, updates, upkeep};
use crate::admin::Refusal;
use crate::central::Administrator;
use crate::moderation::By;
use crate::{Shared, err};

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/orders", post(give))
}

/// What `POST /manage/orders` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    /// @description A token Baylee Central signed for exactly this order from
    /// this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    token: Zeroizing<String>,
    /// @description The order, as the token's own claim `order` has it: its
    /// word and everything it is about, `{"order": "set_limit", "limit": …,
    /// "to":
    /// …}` (`docs/protocol/orders.md` §"More of the administration from the
    /// client"). @openapi type: object
    order: OrderClaim,
}

/// `POST /manage/orders {token, order}`.
///
/// @route POST /manage/orders
/// @scope public
/// @operation-id `manage_order`
/// @summary Give an order about the gateway itself, as its administrator
/// @description Maintenance, limits, switches, log, upkeep, model profiles,
/// updates, restarts and backups: one word of a closed list, each with a
/// token Central signed at that moment for this order with these values. For
/// one that changes which programs run here, a limit or a switch, or that ends
/// games Central asks for a password entered within half an hour. Logged with
/// the administrator's account at Central.
/// @tag Administration
/// @security bearer
/// @body `$Given`
/// @return 204: "Carried out, or on its way"
/// @return 400: `$ErrorBody` "Not one of these orders (an unknown word or field included), or a value outside what it may be"
/// @return 404: `$ErrorBody` "This gateway has no such limit, switch, part, task or version, or nobody here who could do it"
/// @return 409: `$ErrorBody` "It is not possible as things are, or `BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn give(
    State(state): State<Shared>,
    Extension(admin): Extension<Administrator>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    const SHAPE: &str = "send {\"token\": \"…\", \"order\": {\"order\": \"…\", …}}";
    let Given { token, order } = read(&body, SHAPE)?;
    if about_play(&order) {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "that order has an address of its own",
        ));
    }
    let by = by(&admin);
    let work = carry(&state, &order, &by);
    carried(&state, &admin, &token, &order, work).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Carries `order` out. It was proven, and it is written down before the first
/// line of this runs and after the last ([`carried`]).
async fn carry(state: &Shared, order: &OrderClaim, by: &By) -> Result<(), Refusal> {
    match order {
        OrderClaim::BeginMaintenance {
            starts_in,
            minutes,
            end_games,
        } => maintenance::begin(state, *starts_in, *minutes, *end_games, by).await,
        OrderClaim::EndMaintenance {} => maintenance::end(state, by).await,
        OrderClaim::SetSwitch { switch, to } if switch.as_str() == updates::SWITCH => {
            updates::choose(state, to.as_str()).await
        }
        OrderClaim::SetSwitch { switch, to } => {
            settings::switch(state, switch.as_str(), to.as_str(), by).await
        }
        OrderClaim::SetLimit { limit, to } => settings::limit(state, limit.as_str(), *to, by).await,
        OrderClaim::Upkeep { task } => upkeep::begin(state, task.as_str()).await,
        OrderClaim::SetProfile {
            host,
            profile,
            enabled,
        } => settings::profile(state, host.as_str(), profile.as_str(), *enabled).await,
        OrderClaim::RaiseLog { part, minutes } => settings::log(state, part.as_str(), *minutes),
        OrderClaim::AgreeToUpdate { version } => updates::agree(state, version.as_str()).await,
        OrderClaim::LookForUpdate {} => machine::give(state, What::Look).await,
        OrderClaim::InstallUpdate { version } => {
            machine::version(state, version.as_str(), |version| What::Install { version }).await
        }
        OrderClaim::HoldUpdate { version } => {
            machine::version(state, version.as_str(), |version| What::Hold { version }).await
        }
        OrderClaim::GoBack { version } => {
            machine::version(state, version.as_str(), |version| What::Back { version }).await
        }
        OrderClaim::RestartPart { part } => machine::restart(state, part.as_str()).await,
        OrderClaim::StartBackup {} => machine::give(state, What::Backup).await,
        // Not yet.
        OrderClaim::SetThreshold { .. }
        // `give` lets none of these through.
        | OrderClaim::Ban { .. }
        | OrderClaim::LiftBan { .. }
        | OrderClaim::BlockCard { .. }
        | OrderClaim::LiftBlock { .. }
        | OrderClaim::Announce {}
        | OrderClaim::EndAnnouncement { .. }
        | OrderClaim::Say { .. }
        | OrderClaim::Remove { .. } => Err(err(
            StatusCode::NOT_FOUND,
            "nobody here can carry that out",
        )),
    }
}
