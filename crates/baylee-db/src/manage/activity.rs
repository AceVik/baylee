//! Finished play, without taking any account name from a ranked game.
use super::{PLAYED, SAT, players::searching, settled};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};
use uuid::Uuid;

/// Save the counters of a finished game in a single update.
///
/// # Errors
/// If the store cannot update the chairs.
pub async fn timed(
    db: &DatabaseConnection,
    game: &str,
    sums: &[(u64, u64)],
    partial: bool,
) -> Result<(), DbErr> {
    let count = |n| i64::try_from(n).unwrap_or(i64::MAX);
    let (n, t): (Vec<_>, Vec<_>) = sums.iter().map(|&(n, t)| (count(n), count(t))).unzip();
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "UPDATE game_record_seat s SET timed=x.n,answer_ns=x.t,timing_partial=$4
         FROM unnest($2::bigint[], $3::bigint[]) WITH ORDINALITY AS x(n,t,i)
         WHERE s.game_id=$1 AND s.seat=x.i-1",
        [game.into(), n.into(), t.into(), partial.into()],
    ))
    .await?;
    Ok(())
}

/// One group of chairs held by an account.
#[derive(FromQueryResult, Clone)]
pub struct Group {
    /// Category.
    pub by: String,
    /// Format, hour, commander or colours.
    pub label: Option<String>,
    /// Games played.
    pub games: i64,
    /// Wins.
    pub wins: i64,
    /// Lost connections.
    pub lost: Option<i64>,
    /// Timed responses.
    pub timed: Option<i64>,
    /// Response time together.
    pub answer_ns: Option<i64>,
}

/// Add the chairs once for all four breakdowns.
///
/// # Errors
/// When the bounded read fails.
pub async fn groups(
    db: &DatabaseConnection,
    id: Uuid,
    open: Vec<String>,
) -> Result<Vec<Group>, DbErr> {
    let read = searching(db).await?;
    let rows = Group::find_by_statement(Statement::from_sql_and_values(read.get_database_backend(),format!(
        "WITH chairs AS (
        SELECT p.format,s.commander::text AS commander,s.colours,extract(hour FROM p.started_at AT TIME ZONE 'UTC')::int::text AS hour,
        s.seat=ANY(p.winners) AS won,t.lost,r.timed,r.answer_ns,r.timing_partial
        FROM {SAT} s JOIN {PLAYED} p USING(game_id)
        LEFT JOIN game_tally_seat t USING(game_id,seat)
        LEFT JOIN game_record_seat r USING(game_id,seat)
        WHERE s.account_id=$1 AND p.kind<>'ranked' AND {})
        SELECT CASE grouping(format,commander,colours,hour)
        WHEN 7 THEN 'format' WHEN 11 THEN 'commander' WHEN 13 THEN 'colours' WHEN 14 THEN 'hour' ELSE 'all' END AS by,
        coalesce(format,commander,colours,hour) AS label,count(*) AS games,count(*) FILTER(WHERE won) AS wins,
        sum(lost) AS lost,
        CASE WHEN NOT bool_or(timing_partial) THEN sum(timed)::bigint END AS timed,
        CASE WHEN NOT bool_or(timing_partial) THEN sum(answer_ns)::bigint END AS answer_ns FROM chairs
        GROUP BY GROUPING SETS((),(format),(commander),(colours),(hour)) ORDER BY games DESC,1,2 LIMIT 2048", settled("$2")),
        [id.into(),open.into()])).all(&read).await?;
    read.commit().await?;
    Ok(rows)
}

/// Whether the account is still here.
///
/// # Errors
/// When the query fails.
pub async fn exists(db: &impl ConnectionTrait, id: Uuid) -> Result<bool, DbErr> {
    Ok(db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT 1 FROM account WHERE id=$1",
            [id.into()],
        ))
        .await?
        .is_some())
}
