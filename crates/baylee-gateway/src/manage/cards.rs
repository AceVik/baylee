//! Cards, what blocks them and how far each set is: `GET /manage/cards`, `GET`
//! and `POST /manage/cards/blocks`, `POST /manage/cards/blocks/{id}/lift`, `GET
//! /manage/sets` and `GET /manage/sets/{code}`.

use std::sync::LazyLock;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::{get, post};
use baylee_cards_index::{ROWS, Row};
use baylee_db::card_blocks::{self, CardBlock};
use central_crypto::jwt::OrderClaim;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use zeroize::Zeroizing;

use super::orders::{Just, by, carried, id_of, read};
use super::players::{Hands, MAX_OFFSET, MAX_TEXT};
use super::secret;
use crate::admin::{Refusal, block_of, db_failed};
use crate::blocks::iso;
use crate::central::Administrator;
use crate::sets::{self, SetProgress};
use crate::{Shared, err};

/// The fewest characters a search takes: one letter finds a third of the pool.
const MIN_TEXT: usize = 2;
/// The most cards a search lists.
const FOUND: usize = 50;
/// The blocks on a page.
const PAGE: u32 = 50;

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/manage/cards", get(cards))
        .route("/manage/cards/blocks", get(blocks).post(block))
        .route("/manage/cards/blocks/{id}/lift", post(lift))
        .route("/manage/sets", get(all_sets))
        .route("/manage/sets/{code}", get(one_set))
}

/// Every card there is, under its name as a search compares it.
static NAMES: LazyLock<Vec<(String, &'static Row)>> = LazyLock::new(|| {
    ROWS.iter()
        .map(|row| (row.name.to_lowercase(), row))
        .collect()
});

/// Which cards `GET /manage/cards` lists.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CardsAsked {
    /// @description A part of an English name: 2 to 64 characters.
    q: String,
}

/// `GET /manage/cards`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageCards {
    /// @description At most fifty, those whose name begins with the text first.
    cards: Vec<CardShown>,
    /// @description How many it finds.
    total: usize,
}

/// One card.
/// @openapi
#[derive(Serialize)]
pub(crate) struct CardShown {
    /// @description Its `CardIndex`.
    card: u32,
    /// @description Its English name.
    name: &'static str,
    /// @description The set it was first printed in.
    set: &'static str,
    /// @description How far this gateway's build plays it.
    /// @openapi enum: [implemented, generated, partial, unimplemented, absent]
    coverage: &'static str,
    /// @description The block in force on it.
    block: Option<BlockShown>,
}

/// A card taken out of play on this gateway, now or once.
/// @openapi
#[derive(Serialize)]
pub(crate) struct BlockShown {
    /// @description Its id, which lifting it names.
    /// @openapi format: uuid
    id: String,
    /// @description The card's `CardIndex`.
    card: u32,
    /// @description The card's English name.
    name: String,
    /// @description Why, which players read.
    reason: String,
    /// @description Since when.
    /// @openapi format: date-time
    at: String,
    /// @description Until when; `null` for good.
    /// @openapi format: date-time
    until: Option<String>,
    /// @description Who ordered it: `Name#Tag`, or the name the console's caller
    /// gave; `null` where this gateway cannot name them.
    by: Option<String>,
    /// @description When it was lifted.
    /// @openapi format: date-time
    lifted_at: Option<String>,
    /// @description Who lifted it.
    lifted_by: Option<String>,
    /// @description Whether it is in force: not lifted, and its end is ahead.
    in_force: bool,
}

fn block_shown(row: &CardBlock, hands: &Hands, now: OffsetDateTime) -> BlockShown {
    BlockShown {
        id: row.id.to_string(),
        card: row.card_index,
        name: crate::blocks::pool_name(row.card_index)
            .map_or_else(|| row.card_name.clone(), str::to_owned),
        reason: row.reason.clone(),
        at: iso(row.created_at),
        until: row.until.map(iso),
        by: hands.named(&row.created_by),
        lifted_at: row.lifted_at.map(iso),
        lifted_by: row.lifted_by.as_deref().and_then(|who| hands.named(who)),
        in_force: row.in_force(now),
    }
}

/// Everybody who made one of `rows` or lifted it.
fn ordering(rows: &[CardBlock]) -> Vec<String> {
    let mut hands = Vec::new();
    for row in rows {
        hands.push(row.created_by.clone());
        hands.extend(row.lifted_by.clone());
    }
    hands
}

/// The cards whose name has `text` in it, those that begin with it first, and
/// how many there are.
pub(super) fn found(text: &str) -> (Vec<&'static Row>, usize) {
    let text = text.to_lowercase();
    let mut begin = Vec::new();
    let mut hold = Vec::new();
    for (name, row) in NAMES.iter() {
        match name.find(&text) {
            Some(0) => begin.push(*row),
            Some(_) => hold.push(*row),
            None => {}
        }
    }
    begin.sort_unstable_by_key(|row| (row.name.len(), row.name));
    hold.sort_unstable_by_key(|row| row.name);
    begin.append(&mut hold);
    let total = begin.len();
    begin.truncate(FOUND);
    (begin, total)
}

/// `GET /manage/cards`: the cards a name finds.
///
/// @route GET /manage/cards
/// @scope public
/// @operation-id `manage_cards`
/// @summary Cards by name, for a gateway's administrator
/// @description The cards whose English name has the text in it, at most fifty:
/// how far this gateway plays each, and the block in force on it. A read is not
/// logged.
/// @tag Administration
/// @security bearer
/// @query-params `$CardsAsked`
/// @return 400: `$ErrorBody` "Under 2 characters, or over 64"
/// @insert `ManageRefusals`
async fn cards(
    State(state): State<Shared>,
    Query(asked): Query<CardsAsked>,
) -> Result<Json<ManageCards>, Refusal> {
    let text = asked.q.trim();
    if !(MIN_TEXT..=MAX_TEXT).contains(&text.chars().count()) {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "a card is looked for by 2 to 64 characters of its name",
        ));
    }
    let (rows, total) = found(text);
    let now = OffsetDateTime::now_utc();
    let blocks = card_blocks::in_force(&state.db, now)
        .await
        .map_err(|e| db_failed(&e))?;
    let hands = Hands::of(&state, ordering(&blocks)).await?;
    let cards = rows
        .into_iter()
        .map(|row| {
            let card = row.index.get();
            CardShown {
                card,
                name: row.name,
                set: row.set,
                coverage: sets::coverage(card),
                block: blocks
                    .iter()
                    .find(|block| block.card_index == card)
                    .map(|block| block_shown(block, &hands, now)),
            }
        })
        .collect();
    Ok(Json(ManageCards { cards, total }))
}

/// Which blocks `GET /manage/cards/blocks` lists.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BlocksAsked {
    /// @description How many to skip: at most 100000.
    #[serde(default)]
    offset: u32,
}

/// `GET /manage/cards/blocks`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageBlocks {
    /// @description At most fifty, those in force first and then the newest
    /// first.
    blocks: Vec<BlockShown>,
    /// @description How many there are.
    total: i64,
}

/// `GET /manage/cards/blocks`: the blocked cards, and those that were.
///
/// @route GET /manage/cards/blocks
/// @scope public
/// @operation-id `manage_blocks`
/// @summary A gateway's card blocks and their history, for its administrator
/// @description Every block ever made here, fifty a page: which card, why, by
/// whom, until when, and when it was lifted. A read is not logged.
/// @tag Administration
/// @security bearer
/// @query-params `$BlocksAsked`
/// @return 400: `$ErrorBody` "An offset over 100000"
/// @insert `ManageRefusals`
async fn blocks(
    State(state): State<Shared>,
    Query(asked): Query<BlocksAsked>,
) -> Result<Json<ManageBlocks>, Refusal> {
    if asked.offset > MAX_OFFSET {
        return Err(err(StatusCode::BAD_REQUEST, "not a page"));
    }
    let now = OffsetDateTime::now_utc();
    let (rows, total) = card_blocks::page(&state.db, now, asked.offset, PAGE)
        .await
        .map_err(|e| db_failed(&e))?;
    let hands = Hands::of(&state, ordering(&rows)).await?;
    Ok(Json(ManageBlocks {
        blocks: rows
            .iter()
            .map(|row| block_shown(row, &hands, now))
            .collect(),
        total,
    }))
}

/// What `POST /manage/cards/blocks` takes.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManageBlock {
    /// @description A token Baylee Central signed for blocking exactly this card
    /// from this session within the last 30 seconds, not used before.
    /// @openapi type: string
    #[serde(deserialize_with = "secret")]
    token: Zeroizing<String>,
    /// @description The card's `CardIndex`, from this gateway's pool.
    card: u32,
    /// @description Why, which players read: 1 to 200 characters after trimming,
    /// one line.
    reason: String,
    /// @description When the block ends, an RFC 3339 moment at most ten years
    /// ahead; absent or `null` for good.
    /// @openapi format: date-time
    #[serde(default)]
    until: Option<String>,
}

/// `POST /manage/cards/blocks`: takes a card out of play on this gateway.
///
/// @route POST /manage/cards/blocks
/// @scope public
/// @operation-id `manage_block`
/// @summary Block a card, as its gateway's administrator
/// @description Blocks a card the way `POST /admin/cards/blocks` does: a deck
/// holding it does not sit down at a table here, and its players are told the
/// reason. A game already running is not touched. Asked for with a token Central
/// signed at that moment for this card. Logged with the administrator's account
/// at Central, without the reason.
/// @tag Administration
/// @security bearer
/// @body `$ManageBlock`
/// @return 204: "Blocked"
/// @return 400: `$ErrorBody` "Not a block (an unknown field included), a reason outside 1 to 200 characters or of two lines, or an end that is not RFC 3339, has passed or is over ten years ahead"
/// @return 404: `$ErrorBody` "No card of this pool has that index"
/// @return 409: `$ErrorBody` "The card has a block in force already, or `BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn block(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    let order: ManageBlock = read(&body, "send {\"token\", \"card\", \"reason\", \"until\"?}")?;
    let block = block_of(&order.reason, order.until.as_deref())?;
    let card = order.card;
    let work = async {
        crate::admin::block(&state, card, block, &by(&admin)).await?;
        Ok(StatusCode::NO_CONTENT)
    };
    let claim = OrderClaim::BlockCard { card };
    carried(&state, &admin, &order.token, &claim, work).await
}

/// `POST /manage/cards/blocks/{id}/lift`: puts a card back into play.
///
/// @route POST /manage/cards/blocks/{id}/lift
/// @scope public
/// @operation-id `manage_lift_block`
/// @summary Lift a card's block, as its gateway's administrator
/// @description Lifts a block the way `DELETE /admin/cards/blocks/{id}` does; it
/// stays in the history. Asked for with a token Central signed at that moment
/// for this block. Logged with the administrator's account at Central.
/// @tag Administration
/// @security bearer
/// @path-param id: String format=uuid "The block's id"
/// @body `$Just`
/// @return 204: "Lifted"
/// @return 400: `$ErrorBody` "Not an order (an unknown field included)"
/// @return 404: `$ErrorBody` "No such block is in force"
/// @return 409: `$ErrorBody` "`BAYLEE_ADMIN_ORDERS` leaves this order out"
/// @insert `ManageOrderRefusals`
async fn lift(
    State(state): State<Shared>,
    axum::Extension(admin): axum::Extension<Administrator>,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<StatusCode, Refusal> {
    let order: Just = read(&body, "send {\"token\": \"…\"}")?;
    let id = id_of(&id, "no such block is in force")?;
    let block = id.into_bytes();
    let work = async {
        crate::admin::lift_block(&state, id, &by(&admin)).await?;
        Ok(StatusCode::NO_CONTENT)
    };
    let claim = OrderClaim::LiftBlock { block };
    carried(&state, &admin, &order.token, &claim, work).await
}

/// How far a set's cards play.
/// @openapi
#[derive(Clone, Copy, Serialize)]
pub(crate) struct SetLine {
    /// @description Scryfall's set code; empty for all cards together.
    code: &'static str,
    /// @description The cards first printed there.
    total: usize,
    /// @description Played in full, and tested.
    implemented: usize,
    /// @description Played in full, read from the card's text, untested.
    generated: usize,
    /// @description Played in part.
    partial: usize,
    /// @description Stubs.
    unimplemented: usize,
    /// @description Nothing there.
    absent: usize,
}

impl From<&SetProgress> for SetLine {
    fn from(set: &SetProgress) -> Self {
        Self {
            code: set.code,
            total: set.total,
            implemented: set.implemented,
            generated: set.generated,
            partial: set.partial,
            unimplemented: set.unimplemented,
            absent: set.absent,
        }
    }
}

/// `GET /manage/sets`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageSets {
    /// @description All cards together.
    pool: SetLine,
    /// @description The sets in the order of their release, the oldest first.
    sets: Vec<SetLine>,
}

/// `GET /manage/sets`: how complete each set is.
///
/// @route GET /manage/sets
/// @scope public
/// @operation-id `manage_sets`
/// @summary How complete each set is, for a gateway's administrator
/// @description For every set, how many of the cards first printed there this
/// gateway's build plays in full, in part or not at all. A read is not logged.
/// @tag Administration
/// @security bearer
/// @insert `ManageRefusals`
async fn all_sets() -> Json<ManageSets> {
    Json(ManageSets {
        pool: (&sets::pool_totals()).into(),
        sets: sets::all().iter().map(SetLine::from).collect(),
    })
}

/// `GET /manage/sets/{code}`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ManageSet {
    /// @description The set.
    set: SetLine,
    /// @description Its cards, in the order of their index.
    cards: Vec<SetCardShown>,
}

/// One card of a set.
/// @openapi
#[derive(Serialize)]
pub(crate) struct SetCardShown {
    /// @description Its `CardIndex`.
    card: u32,
    /// @description Its English name.
    name: &'static str,
    /// @description How far it plays.
    /// @openapi enum: [implemented, generated, partial, unimplemented, absent]
    coverage: &'static str,
    /// @description What a partial card lacks, in its author's words.
    note: Option<&'static str>,
}

/// `GET /manage/sets/{code}`: one set, card by card.
///
/// @route GET /manage/sets/{code}
/// @scope public
/// @operation-id `manage_set`
/// @summary One set card by card, for a gateway's administrator
/// @description The cards first printed in a set and how far this gateway's
/// build plays each. A read is not logged.
/// @tag Administration
/// @security bearer
/// @path-param code: String "Scryfall's set code"
/// @return 404: `$ErrorBody` "No such set"
/// @insert `ManageRefusals`
async fn one_set(Path(code): Path<String>) -> Result<Json<ManageSet>, Refusal> {
    let set = sets::one(&code).ok_or_else(|| err(StatusCode::NOT_FOUND, "no such set"))?;
    Ok(Json(ManageSet {
        set: set.into(),
        cards: sets::cards(set)
            .into_iter()
            .map(|card| SetCardShown {
                card: card.index,
                name: card.name,
                coverage: card.coverage,
                note: card.note,
            })
            .collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_found_by_a_part_of_it_and_first_where_it_begins() {
        let (rows, total) = found("LIGHTNING B");
        assert!(total >= 2, "{total}");
        assert!(rows.iter().any(|row| row.name == "Lightning Bolt"));
        let (rows, total) = found("bolt");
        assert_eq!(rows.len(), FOUND.min(total));
        let begins = |row: &&&Row| row.name.to_lowercase().starts_with("bolt");
        let first = rows.iter().take_while(begins).count();
        assert_eq!(first, rows.iter().filter(begins).count());
        assert!(first > 0 && first < rows.len());
        assert_eq!(found("no card is called so").1, 0);
    }
}
