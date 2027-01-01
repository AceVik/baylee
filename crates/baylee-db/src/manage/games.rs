//! The finished games, and the Tower's fights as they end.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, QueryResult, Statement};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{END, PLAYED, SAT, iso, settled};

/// The most games a page holds.
pub const MAX_PAGE: u32 = 50;

/// Which finished games.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sought {
    /// Of this kind; `unknown` for those nothing says it of.
    pub kind: Option<String>,
    /// Of this format.
    pub format: Option<String>,
    /// That this account sat in.
    pub player: Option<Uuid>,
    /// Another player at the same table.
    pub against: Option<Uuid>,
    /// The player's result.
    pub result: Option<String>,
    /// Only games somebody reported.
    pub reported: bool,
    /// That somebody of this name sat in.
    pub named: Option<super::players::Sought>,
    /// Begun on this UTC day, `2026-12-24`.
    pub day: Option<String>,
    /// Older than this one.
    pub before: Option<String>,
}

/// One finished game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    /// Its id.
    pub id: String,
    /// What kind it was.
    pub kind: String,
    /// Its format.
    pub format: Option<String>,
    /// When it began, RFC 3339 in UTC.
    pub started_at: String,
    /// When it ended.
    pub ended_at: Option<String>,
    /// How long it took.
    pub length_secs: Option<i64>,
    /// Its turns.
    pub turns: Option<i32>,
    /// How it ended.
    pub end: String,
    /// The engine's build.
    pub build: Option<String>,
    /// Its chairs, in seat order.
    pub chairs: Vec<Chair>,
}

/// A chair of a finished game.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Chair {
    /// Which.
    pub seat: i16,
    /// `person`, `house`, `model`, or nothing says it.
    pub seated: Option<String>,
    /// Whose account sat there, while there is one.
    pub account: Option<Uuid>,
    /// Its display name.
    pub name: Option<String>,
    /// Its tag.
    pub tag: Option<i32>,
    /// Which level of the house AI or which model it was, where its record
    /// said so.
    pub mind: Option<String>,
    /// The deck's colours, `WUBRG`.
    pub colours: Option<String>,
    /// Its commander, a `CardIndex`.
    pub commander: Option<i32>,
    /// Whether it won.
    pub won: bool,
}

fn game(row: &QueryResult) -> Result<Game, DbErr> {
    let chairs: String = row.try_get("", "chairs")?;
    Ok(Game {
        id: row.try_get("", "game_id")?,
        kind: row.try_get("", "kind")?,
        format: row.try_get("", "format")?,
        started_at: row.try_get("", "started_at")?,
        ended_at: row.try_get("", "ended_at")?,
        length_secs: row.try_get("", "length_secs")?,
        turns: row.try_get("", "turn")?,
        end: row.try_get("", "ending")?,
        build: row.try_get("", "build")?,
        chairs: serde_json::from_str(&chairs)
            .map_err(|e| DbErr::Custom(format!("a game's chairs: {e}")))?,
    })
}

/// The finished games `sought` finds, the newest first, at most `limit` of
/// them ([`MAX_PAGE`]). One that has no end is finished too unless it is among
/// `unsettled`, the games being played here and those whose end is still being
/// written: its engine or the gateway stopped.
///
/// # Errors
///
/// When the query fails.
pub async fn finished(
    db: &DatabaseConnection,
    sought: &Sought,
    unsettled: &[String],
    limit: u32,
) -> Result<Vec<Game>, DbErr> {
    let limit = i64::from(limit.clamp(1, MAX_PAGE));
    let db = super::players::searching(db).await?;
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            format!(
                "SELECT p.game_id, p.kind, p.format, {started} AS started_at, {ended} AS ended_at, \
                 greatest(0, extract(epoch FROM p.ended_at - p.started_at))::bigint AS length_secs, \
                 p.turn, {END} AS ending, p.build, \
                 (SELECT coalesce(json_agg(json_build_object( \
                    'seat', x.seat, 'seated', x.seated, 'account', o.id, \
                    'name', o.display_name, 'tag', o.tag, 'mind', t.name, \
                    'colours', x.colours, 'commander', x.commander, \
                    'won', coalesce(x.seat = ANY(p.winners), false)) ORDER BY x.seat), '[]'::json)::text \
                  FROM {SAT} x LEFT JOIN account o ON o.id = x.account_id AND p.kind <> 'ranked' \
                  LEFT JOIN game_tally_seat t ON t.game_id = x.game_id AND t.seat = x.seat \
                  WHERE x.game_id = p.game_id) AS chairs \
                 FROM {PLAYED} p \
                 WHERE {settled} \
                 AND ($2::text IS NULL OR p.kind = $2) \
                 AND ($3::text IS NULL OR p.format = $3) \
                 AND ($4::uuid IS NULL OR (p.kind <> 'ranked' AND p.game_id IN \
                    (SELECT s.game_id FROM {SAT} s WHERE s.account_id = $4))) \
                 AND ($10::text IS NULL OR EXISTS \
                    (SELECT FROM {SAT} s WHERE s.account_id = $4 AND s.game_id = p.game_id \
                     AND CASE $10::text WHEN 'won' THEN s.seat = ANY(p.winners) \
                     WHEN 'lost' THEN cardinality(p.winners)>0 AND s.seat <> ALL(p.winners) \
                     WHEN 'drawn' THEN p.end_reason='Draw' WHEN 'unfinished' THEN p.ended_at IS NULL \
                     ELSE false END)) \
                 AND ($11::uuid IS NULL OR p.game_id IN (SELECT game_id FROM {SAT} WHERE account_id=$11)) \
                 AND (NOT $12 OR p.game_id IN (SELECT game_id FROM game_reported)) \
                 AND ($5::date IS NULL OR (p.started_at >= $5::date::timestamp AT TIME ZONE 'UTC' \
                    AND p.started_at < ($5::date + 1)::timestamp AT TIME ZONE 'UTC')) \
                 AND ($6::text IS NULL OR (p.started_at, p.game_id) < \
                    (SELECT b.started_at, b.game_id FROM {PLAYED} b WHERE b.game_id = $6)) \
                 AND ($8::text IS NULL OR p.kind <> 'ranked' AND p.game_id IN \
                    (SELECT s.game_id FROM {SAT} s JOIN account a ON a.id = s.account_id \
                     WHERE {named})) \
                 ORDER BY p.started_at DESC, p.game_id DESC LIMIT $7",
                settled = settled("$1"),
                named = super::players::of_name("$8", "$9"),
                started = iso!("p.started_at"),
                ended = iso!("p.ended_at"),
            ),
            [
                unsettled.to_vec().into(),
                sought.kind.clone().into(),
                sought.format.clone().into(),
                sought.player.into(),
                sought.day.clone().into(),
                sought.before.clone().into(),
                limit.into(),
                sought.named.as_ref().map(|sought| sought.name.clone()).into(),
                sought.named.as_ref().and_then(|sought| sought.tag).into(),
                sought.result.clone().into(),
                sought.against.into(),
                sought.reported.into(),
            ],
        ))
        .await?;
    db.commit().await?;
    rows.iter().map(game).collect()
}

/// A finished fight of the Tower.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerGame {
    /// The id its table had here.
    pub id: String,
    /// Who played it.
    pub account: Option<Uuid>,
    /// When its table was made: a fight that was interrupted goes on at
    /// another, and is counted once, with that one's beginning.
    pub started_at: OffsetDateTime,
    /// The engine's build.
    pub build: Option<String>,
    /// The seats that won.
    pub winners: Vec<u8>,
    /// Its last turn.
    pub turn: Option<u32>,
    /// How it ended, in the engine's word.
    pub reason: String,
}

/// Notes a fight of the Tower that just ended, once.
///
/// # Errors
///
/// When the statement fails.
pub async fn tower_ended(db: &impl ConnectionTrait, game: TowerGame) -> Result<(), DbErr> {
    let winners: Vec<i16> = game.winners.iter().map(|&w| i16::from(w)).collect();
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO tower_game \
             (game_id, account_id, started_at, build, winners, turn, end_reason) \
         SELECT $1, (SELECT id FROM account WHERE id = $2), $3, $4, $5, $6, $7 \
         ON CONFLICT DO NOTHING",
        [
            game.id.into(),
            game.account.into(),
            game.started_at.into(),
            game.build.into(),
            winners.into(),
            game.turn.and_then(|turn| i32::try_from(turn).ok()).into(),
            game.reason.into(),
        ],
    ))
    .await?;
    Ok(())
}
