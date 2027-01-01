//! Sum a game once the background reader has finished with its seats.
//! Until then the page adds it directly, using the same expressions.
use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, Statement, TransactionTrait};

use super::super::END;

/// Each transaction takes at most this many rows of each source.
const BATCH: i64 = 500;

/// Rows of the two sources that have not joined the daily sums yet.
pub(super) fn games(records: &str, tower: &str, condition: &str) -> String {
    format!(
        "games AS MATERIALIZED (
            SELECT p.game_id, (p.started_at AT TIME ZONE 'UTC')::date AS day,
                extract(hour FROM p.started_at AT TIME ZONE 'UTC')::int AS hour, p.turn,
                extract(epoch FROM p.ended_at-p.started_at)::float8 AS secs,
                {END} AS ending, p.format, p.kind, p.account_id,
                coalesce(t.game_type,r.game_type,'unknown') AS rules
            FROM (
                SELECT game_id,started_at,ended_at,turn,winners,end_reason,format,
                       coalesce(kind,'unknown') AS kind,NULL::uuid AS account_id FROM {records}
                UNION ALL
                SELECT game_id,started_at,ended_at,turn,winners,end_reason,NULL,'tower',account_id
                FROM {tower}
            ) p
            LEFT JOIN game_tally t USING(game_id) LEFT JOIN player_replay r USING(game_id)
            WHERE {condition}
        )"
    )
}

/// Each figure that can be added from one game to the next. A missing
/// length or turn contributes neither to the sum nor to its denominator.
pub(super) const FIGURES: &str = "
    chairs AS MATERIALIZED (
        SELECT g.day,g.kind,s.account_id,coalesce(t.who,s.seated) AS who,
               coalesce(t.name,'unknown') AS name,s.commander
        FROM games g JOIN game_record_seat s USING(game_id)
        LEFT JOIN game_tally_seat t USING(game_id,seat)
        UNION ALL SELECT day,kind,account_id,'house','unknown',NULL FROM games WHERE kind='tower'
    ), figures AS (
        SELECT day,d.series,d.label,count(*) AS n,coalesce(sum(secs),0) AS seconds,
               count(secs) AS lengths,coalesce(sum(turn),0) AS turns,count(turn) AS known_turns
        FROM games CROSS JOIN LATERAL (VALUES
            ('daily','all'),('format',coalesce(format,'unknown')),('kind',kind),('type',rules),
            ('hour',hour::text),('weekday',extract(isodow FROM day)::int::text),
            ('left',CASE WHEN ending IN ('abandoned','given_up','cut_off')
                        THEN ending||'/'||coalesce(turn::text,'unknown') END)
        ) AS d(series,label) WHERE d.label IS NOT NULL GROUP BY 1,2,3
        UNION ALL
        SELECT day,CASE WHEN who='person' THEN 'commander' ELSE who END,
               CASE WHEN who='person' THEN commander::text ELSE name END,count(*),0,0,0,0
        FROM chairs WHERE who IN ('house','model') OR (who='person' AND commander IS NOT NULL)
        GROUP BY 1,2,3
    )";

/// Only the first 31 days can affect the three return counts. Keep one
/// bit per day so an older batch can move the origin back without losing
/// the returns that still fall within those days. Cap shifts before
/// applying them, since a machine shift by 32 can act like a shift by 0.
pub(super) const VISITS: &str = "
    visits AS (
        SELECT account_id,day,min(day) OVER (PARTITION BY account_id) AS first_day
        FROM played WHERE account_id IS NOT NULL
    ), first_days AS (
        SELECT account_id,first_day,bit_or(1 << (day-first_day)) AS days
        FROM visits WHERE day <= first_day+30 GROUP BY account_id,first_day
    )";

/// Run one bounded background transaction. A rollback leaves all the
/// selected games available to the next pass.
///
/// # Errors
/// If the batch could not be read or stored.
pub async fn step(db: &DatabaseConnection) -> Result<bool, DbErr> {
    let tx = db.begin().await?;
    tx.execute_unprepared("SET LOCAL statement_timeout = '3s'; SET LOCAL jit = off")
        .await?;
    let games = games("records", "fights", "true");
    let sql = format!(
        "WITH records AS (
            UPDATE game_record SET summed=true WHERE game_id IN (
                SELECT game_id FROM game_record WHERE tallied AND NOT summed
                ORDER BY game_id LIMIT $1 FOR UPDATE SKIP LOCKED
            ) RETURNING *
        ), fights AS (
            UPDATE tower_game SET summed=true WHERE game_id IN (
                SELECT game_id FROM tower_game WHERE NOT summed
                ORDER BY game_id LIMIT $1 FOR UPDATE SKIP LOCKED
            ) RETURNING *
        ), {games}, {FIGURES},
        played AS (SELECT account_id,day FROM chairs WHERE kind<>'ranked'), {VISITS},
        kept AS (
            INSERT INTO first_play AS f (account_id,first_day,days)
            SELECT account_id, first_day, days FROM first_days ORDER BY account_id
            ON CONFLICT (account_id) DO UPDATE SET
                first_day=least(f.first_day,excluded.first_day),
                days=((f.days << least(31,greatest(0,f.first_day-excluded.first_day))) |
                      (excluded.days << least(31,greatest(0,excluded.first_day-f.first_day))))
                     & 2147483647
        )
        INSERT INTO range_day AS d SELECT * FROM figures ORDER BY day,series,label
        ON CONFLICT (day,series,label) DO UPDATE SET
            n=d.n+excluded.n, seconds=d.seconds+excluded.seconds, lengths=d.lengths+excluded.lengths,
            turns=d.turns+excluded.turns, known_turns=d.known_turns+excluded.known_turns"
    );
    let wrote = tx
        .execute_raw(Statement::from_sql_and_values(
            tx.get_database_backend(),
            sql,
            [BATCH.into()],
        ))
        .await?;
    tx.commit().await?;
    Ok(wrote.rows_affected() != 0)
}
