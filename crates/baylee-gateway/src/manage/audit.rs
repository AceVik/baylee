//! `GET /manage/orders`: what this gateway's administrators ordered, from the
//! client and from the console, as the store's audit has it ([`crate::audit`]).
//! A line says who, what, to what and how it ended, never what was typed. An
//! account that deleted its data here is in none of them any more.

use axum::Router;
use axum::extract::{Query, State};
use axum::response::Json;
use axum::routing::get;
use baylee_db::manage::audit::{self, KEPT_DAYS, Line, Named};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::players::Hands;
use crate::Shared;
use crate::admin::{Refusal, db_failed};
use crate::blocks::iso;

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/orders", get(orders))
}

/// Which orders `GET /manage/orders` lists.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OrdersAsked {
    /// @description Display name, tag, or console name.
    who: Option<String>,
    /// @description Exact action.
    what: Option<String>,
    /// @description One order by id.
    id: Option<Uuid>,
    /// @description Unix seconds, inclusive.
    from: Option<i64>,
    /// @description Unix seconds, exclusive.
    until: Option<i64>,
    /// @description Orders about this player.
    player: Option<Uuid>,
    /// @description Older than this one: the `next` of the page before.
    /// @openapi format: uuid
    before: Option<Uuid>,
}

/// `GET /manage/orders`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageOrders {
    /// @description At most fifty, the newest first.
    orders: Vec<Ordered>,
    /// @description What the next page begins after (`before`); `null` on the
    /// last one.
    /// @openapi format: uuid
    next: Option<String>,
    /// @description How many days an order is kept here.
    kept_days: i64,
}

/// One order.
/// @openapi
#[derive(Serialize)]
pub(crate) struct Ordered {
    was: Option<String>,
    became: Option<String>,
    /// @description Its id.
    /// @openapi format: uuid
    id: String,
    /// @description When it was given.
    /// @openapi format: date-time
    at: String,
    /// @description Who gave it: `Name#Tag`, or the name the console's caller
    /// gave; `null` where this gateway cannot name them.
    by: Option<String>,
    /// @description Through which door: `client` or `console`.
    door: String,
    /// @description What, such as `limit.set` (`docs/protocol/orders.md`
    /// §"More of the administration from the client").
    action: String,
    /// @description To what: the id of a game, a card, a block or an
    /// announcement, or the name of a limit, a switch, a part, a task, a
    /// version or a model. `null` where it is about nothing in particular, and
    /// for an order about an account.
    object: Option<String>,
    /// @description The value it gives it, where there is one.
    value: Option<String>,
    /// @description The account it is about, unless that is deleted.
    player: Option<OrderedPlayer>,
    /// @description The name of the card it is about.
    card: Option<String>,
    /// @description Whether it was carried out; `null` where nobody wrote how
    /// it ended.
    done: Option<bool>,
}

/// The account an order is about.
/// @openapi
#[derive(Serialize)]
pub(crate) struct OrderedPlayer {
    /// @description Its id at this gateway.
    /// @openapi format: uuid
    id: String,
    /// @description `Name#Tag`.
    handle: String,
}

/// Where in a line the id of an account stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum About {
    /// The thing it is about.
    Object,
    /// The value: who was taken out of a room.
    Value,
    /// Nowhere.
    Nobody,
}

fn about(action: &str) -> About {
    match action {
        "table.remove" => About::Value,
        _ if action.starts_with("account.") => About::Object,
        _ => About::Nobody,
    }
}

fn shown(line: Line, hands: &Hands, named: &Named) -> Ordered {
    let who = about(&line.action);
    let id = match who {
        About::Object => line.object.as_ref(),
        About::Value => line.value.as_ref(),
        About::Nobody => None,
    };
    let player = id.and_then(|id| {
        named.accounts.get(id).map(|(name, tag)| OrderedPlayer {
            id: id.clone(),
            handle: crate::handle::handle(name, *tag),
        })
    });
    let object = line.object.as_deref().unwrap_or_default();
    let card = match &*line.action {
        "card.block" => object
            .parse()
            .ok()
            .and_then(crate::blocks::pool_name)
            .map(str::to_owned),
        "card.unblock" => named.blocks.get(object).map(|(card, name)| {
            u32::try_from(*card)
                .ok()
                .and_then(crate::blocks::pool_name)
                .map_or_else(|| name.clone(), str::to_owned)
        }),
        _ => None,
    };
    Ordered {
        was: line.was,
        became: line.became,
        id: line.id.to_string(),
        at: iso(line.at),
        by: hands.named(&line.admin),
        door: line.door,
        action: line.action,
        object: line.object.filter(|_| who != About::Object),
        value: line.value.filter(|_| who != About::Value),
        player,
        card,
        done: line.done,
    }
}

/// `GET /manage/orders`: what was ordered here, a page at a time.
///
/// @route GET /manage/orders
/// @scope public
/// @operation-id `manage_orders`
/// @summary What a gateway's administrators ordered, for one of them
/// @description The orders of the last year, the newest first, fifty a page:
/// who gave each, through which door, what it is about and how it ended. What
/// was typed beside one, a reason or a text, is in none. A read is not logged,
/// nor is following a game.
/// @tag Administration
/// @security bearer
/// @query-params `$OrdersAsked`
/// @return 200: `$ManageOrders` "The orders"
/// @return 400: `$ErrorBody` "No id, or an unknown field"
/// @insert `ManageRefusals`
async fn orders(
    State(state): State<Shared>,
    Query(asked): Query<OrdersAsked>,
) -> Result<Json<ManageOrders>, Refusal> {
    if asked.who.as_ref().is_some_and(|s| {
        s.trim().is_empty() || s.chars().count() > 100 || s.chars().any(char::is_control)
    }) || asked.what.as_ref().is_some_and(|s| {
        s.is_empty()
            || s.len() > 40
            || !s
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_'))
    }) || [asked.from, asked.until]
        .into_iter()
        .flatten()
        .any(|t| !(0..=253_402_300_799).contains(&t))
        || asked.from.zip(asked.until).is_some_and(|(a, b)| a >= b)
    {
        return Err(crate::err(
            axum::http::StatusCode::BAD_REQUEST,
            "invalid order filter",
        ));
    }
    let filter = audit::Filter {
        player: asked.player,
        who: asked.who,
        what: asked.what,
        from: asked.from,
        until: asked.until,
        id: asked.id,
    };
    let db = baylee_db::manage::players::searching(&state.db)
        .await
        .map_err(|e| db_failed(&e))?;
    let (lines, more) = audit::filtered(&db, asked.before, &filter)
        .await
        .map_err(|e| db_failed(&e))?;
    let ids = lines
        .iter()
        .filter_map(|line| match about(&line.action) {
            About::Value => line.value.as_deref(),
            About::Object => line.object.as_deref(),
            About::Nobody if line.action == "card.unblock" => line.object.as_deref(),
            About::Nobody => None,
        })
        .filter_map(|id| Uuid::parse_str(id).ok())
        .collect();
    let named = audit::named(&db, ids).await.map_err(|e| db_failed(&e))?;
    db.commit().await.map_err(|e| db_failed(&e))?;
    let hands = Hands::of(
        &state,
        lines.iter().map(|line| line.admin.clone()).collect(),
    )
    .await?;
    Ok(Json(ManageOrders {
        next: lines
            .last()
            .filter(|_| more)
            .map(|line| line.id.to_string()),
        orders: lines
            .into_iter()
            .map(|line| shown(line, &hands, &named))
            .collect(),
        kept_days: KEPT_DAYS,
    }))
}
