//! Two adjacent periods, using UTC throughout. No lists of people or decks.
use super::{players::searching, settled};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};
use time::Date;

mod daily;
pub use daily::step;

/// One statistic in either period.
#[derive(FromQueryResult, Debug, PartialEq)]
pub struct Row {
    /// True in the period requested.
    pub current: bool,
    /// What is counted.
    pub series: String,
    /// Day or week, where applicable.
    pub day: Option<String>,
    /// Category or group.
    pub label: String,
    /// Number of games, seats, accounts or decks.
    pub n: i64,
    /// Accounts eligible to return.
    pub eligible: Option<i64>,
    /// Average seconds for games that ended.
    pub seconds: Option<f64>,
    /// Average recorded turn.
    pub turns: Option<f64>,
}

/// Counts and means from the first and last day, both inclusive.
pub struct Comparison {
    /// Both periods.
    pub rows: Vec<Row>,
    /// The separate return counts could not be read.
    pub missing_returns: bool,
}

const TOTALS: &str = "
    combined AS (
        SELECT * FROM range_day WHERE day BETWEEN $1 AND $3
        UNION ALL SELECT * FROM figures
    ), measured AS (
        SELECT day>=$2 AS current,series,
            CASE WHEN series IN ('daily','format','kind','type') THEN day END AS stamp,
            label,sum(n)::bigint AS n,NULL::bigint AS eligible,
            sum(seconds)/nullif(sum(lengths)::float8,0) AS seconds,
            sum(turns)::float8/nullif(sum(known_turns)::float8,0) AS turns
        FROM (
            SELECT * FROM combined WHERE series NOT IN ('house','model','commander')
            UNION ALL SELECT day,'all',label,n,seconds,lengths,turns,known_turns
                FROM combined WHERE series='daily'
        ) games GROUP BY 1,2,3,4
    ), decks AS (
        SELECT day>=$2 AS current,signature,sum(plays)::bigint AS n FROM deck_day
        WHERE day BETWEEN $1 AND $3 AND plays >= $4 GROUP BY 1,2
    ), cards AS (
        SELECT card::text AS label, sum(decks) FILTER (WHERE day >= $2) AS recent,
               sum(decks) FILTER (WHERE day < $2) AS earlier
        FROM card_day WHERE day BETWEEN $1 AND $3 AND decks >= $4 GROUP BY card
    ), most AS (
        (SELECT true AS current,label,recent AS n FROM cards
         WHERE recent IS NOT NULL ORDER BY recent DESC,label LIMIT 50)
        UNION ALL
        (SELECT false,label,earlier FROM cards
         WHERE earlier IS NOT NULL ORDER BY earlier DESC,label LIMIT 50)
    ), ranks AS (
        SELECT day>=$2 AS current,series,label,sum(n)::bigint AS n FROM (
            SELECT day,series,label,sum(n)::bigint AS n FROM combined
            WHERE series IN ('house','model','commander') GROUP BY 1,2,3
        ) seats WHERE series <> 'commander' OR n >= $4 GROUP BY 1,2,3
        UNION ALL SELECT current,'deck',split_part(signature,'-',1)||' cards #'||
            dense_rank() OVER(ORDER BY signature),n FROM decks
        UNION ALL SELECT created_at >= $2::date::timestamp AT TIME ZONE 'UTC','created',
            CASE WHEN guest THEN 'guest' ELSE 'account' END,count(*) FROM account
            WHERE created_at >= $1::date::timestamp AT TIME ZONE 'UTC'
            AND created_at < ($3::date+1)::timestamp AT TIME ZONE 'UTC' GROUP BY 1,3
    ), top AS (
        SELECT *,row_number() OVER(PARTITION BY current,series ORDER BY n DESC,label) AS place FROM ranks
    )
    SELECT current,series,stamp::text AS day,label,n,eligible,seconds,turns FROM measured
    UNION ALL SELECT current,'card',NULL,label,n,NULL,NULL,NULL FROM most
    UNION ALL SELECT current,series,NULL,label,n,NULL,NULL,NULL FROM top WHERE place<=50
    ORDER BY 1 DESC,2,3,5 DESC,4 LIMIT 32001";

/// The indexed first days in the two periods, adjusted for records that
/// have not reached the background reader yet. This query has its own
/// budget, so a busy store can still serve all the other series.
async fn returns(
    read: &impl ConnectionTrait,
    start: Date,
    from: Date,
    until: Date,
    open: Vec<String>,
) -> Result<Vec<Row>, DbErr> {
    read.execute_unprepared("SET LOCAL statement_timeout = '150ms'")
        .await?;
    let sql = format!(
        "WITH played AS (
            SELECT s.account_id,(p.started_at AT TIME ZONE 'UTC')::date AS day
            FROM game_record p JOIN game_record_seat s USING(game_id)
            WHERE NOT p.summed AND p.kind IS DISTINCT FROM 'ranked' AND {}
              AND p.started_at < ($3::date+31)::timestamp AT TIME ZONE 'UTC'
            UNION ALL SELECT account_id,(started_at AT TIME ZONE 'UTC')::date
            FROM tower_game WHERE NOT summed AND started_at < ($3::date+31)::timestamp AT TIME ZONE 'UTC'
        ), {}, starters AS (
            SELECT f.first_day, f.days FROM first_play f WHERE first_day BETWEEN $1 AND $3
                AND NOT EXISTS (SELECT FROM first_days v WHERE v.account_id=f.account_id)
            UNION ALL SELECT least(f.first_day,v.first_day),
                (coalesce(f.days,0) << least(31,greatest(0,f.first_day-v.first_day))) |
                (v.days << least(31,greatest(0,v.first_day-f.first_day)))
            FROM first_days v LEFT JOIN first_play f USING(account_id)
        )
        SELECT first_day>=$2 AS current,'return_'||gap AS series,
            date_trunc('week',first_day::timestamp)::date::text AS day,'players' AS label,
            count(*) FILTER (WHERE days & (1 << gap) <> 0) AS n,count(*) AS eligible,
            NULL::float8 AS seconds,NULL::float8 AS turns
        FROM starters CROSS JOIN unnest(ARRAY[1,7,30]) gap
        WHERE first_day BETWEEN $1 AND $3 AND first_day+gap < (now() AT TIME ZONE 'UTC')::date
        GROUP BY 1,2,3 ORDER BY 1 DESC,2,3",
        settled("$4"),
        daily::VISITS
    );
    Row::find_by_statement(Statement::from_sql_and_values(
        read.get_database_backend(),
        sql,
        [start.into(), from.into(), until.into(), open.into()],
    ))
    .all(read)
    .await
}

/// Add finished games to the daily sums, applying the privacy minimum
/// before combining days. A shortfall on Tuesday stays hidden even when
/// Monday's count alone clears the threshold.
///
/// # Errors
/// If the main statement fails or exceeds the search timeout.
pub async fn compare(
    db: &DatabaseConnection,
    from: Date,
    until: Date,
    listed: i64,
    open: Vec<String>,
) -> Result<Comparison, DbErr> {
    let start = from - (until - from) - time::Duration::DAY;
    let read = searching(db).await?;
    read.execute_unprepared(
        "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ;
         SET LOCAL jit = off; SET LOCAL work_mem = '32MB'",
    )
    .await?;
    let games = daily::games(
        "(SELECT * FROM game_record WHERE NOT summed) recent",
        "(SELECT * FROM tower_game WHERE NOT summed) recent",
        &format!(
            "p.started_at >= $1::date::timestamp AT TIME ZONE 'UTC'
             AND p.started_at < ($3::date+1)::timestamp AT TIME ZONE 'UTC' AND {}",
            settled("$5")
        ),
    );
    let sql = format!("WITH {games}, {}, {TOTALS}", daily::FIGURES);
    // The main statement can return tens of thousands of rows. Read
    // in the order of TOTALS without looking up eight names per row.
    let mut rows = read
        .query_all_raw(Statement::from_sql_and_values(
            read.get_database_backend(),
            sql,
            [
                start.into(),
                from.into(),
                until.into(),
                listed.into(),
                open.clone().into(),
            ],
        ))
        .await?
        .into_iter()
        .map(|r| {
            Ok(Row {
                current: r.try_get_by_index(0)?,
                series: r.try_get_by_index(1)?,
                day: r.try_get_by_index(2)?,
                label: r.try_get_by_index(3)?,
                n: r.try_get_by_index(4)?,
                eligible: r.try_get_by_index(5)?,
                seconds: r.try_get_by_index(6)?,
                turns: r.try_get_by_index(7)?,
            })
        })
        .collect::<Result<Vec<_>, DbErr>>()?;
    // Both statements see the same records. The main rows are already
    // in memory when the last statement can time out.
    let cohorts = returns(&read, start, from, until, open).await;
    let missing_returns = cohorts.is_err();
    match cohorts {
        Ok(mut extra) => {
            read.commit().await?;
            rows.append(&mut extra);
        }
        Err(e) => {
            tracing::warn!("could not read return counts: {e}");
            let _ = read.rollback().await;
        }
    }
    Ok(Comparison {
        rows,
        missing_returns,
    })
}
