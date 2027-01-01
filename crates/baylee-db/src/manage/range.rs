//! Two adjacent periods, using UTC throughout. No lists of people or decks.
use super::{END, PLAYED, SAT, players::searching, settled};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};
use time::Date;

/// One statistic in either period.
#[derive(FromQueryResult)]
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
///
/// # Errors
/// If the statement fails or exceeds the search timeout.
pub async fn compare(
    db: &DatabaseConnection,
    from: Date,
    until: Date,
    listed: i64,
    open: Vec<String>,
) -> Result<Vec<Row>, DbErr> {
    let read = searching(db).await?;
    let sql=format!("WITH bounds AS (
        SELECT $1::date-($2::date-$1::date+1) AS start,$1::date AS mid,$2::date AS stop
    ), games AS MATERIALIZED (
        SELECT p.game_id,(p.started_at AT TIME ZONE 'UTC')::date AS day,p.started_at AT TIME ZONE 'UTC' AS at,
            p.turn,extract(epoch FROM p.ended_at-p.started_at) AS secs,{END} AS ending,p.format,p.kind,
            coalesce(t.game_type,r.game_type,'unknown') AS rules
        FROM {PLAYED} p CROSS JOIN bounds
        LEFT JOIN game_tally t ON t.game_id=p.game_id LEFT JOIN player_replay r ON r.game_id=p.game_id
        WHERE p.started_at >= start::timestamp AT TIME ZONE 'UTC'
          AND p.started_at < (stop+1)::timestamp AT TIME ZONE 'UTC' AND {settled}
    ), measured AS (
        SELECT day>=$1 AS current, d.series,d.stamp::text AS day,d.label,count(*) AS n,NULL::bigint AS eligible,
            avg(secs)::float8 AS seconds,avg(turn)::float8 AS turns
        FROM games CROSS JOIN LATERAL (VALUES
            ('all',NULL::date,'all'),('daily',day,'all'),('format',day,coalesce(format,'unknown')),
            ('kind',day,kind),('type',day,rules),('hour',NULL,extract(hour FROM at)::int::text),
            ('weekday',NULL,extract(isodow FROM at)::int::text),
            ('left',NULL,CASE WHEN ending IN ('abandoned','given_up','cut_off') THEN ending||'/'||coalesce(turn::text,'unknown') END)
        ) AS d(series,stamp,label) WHERE d.label IS NOT NULL GROUP BY 1,2,3,4
    ), visits AS MATERIALIZED (
        SELECT DISTINCT s.account_id,(p.started_at AT TIME ZONE 'UTC')::date AS day
        FROM {SAT} s JOIN {PLAYED} p USING(game_id) WHERE s.account_id IS NOT NULL AND p.kind<>'ranked'
        AND {settled}
    ), first_visit AS (
        SELECT account_id,min(day) AS first_day FROM visits GROUP BY account_id
    ), cohorts AS (
        SELECT first_day>=$1 AS current, 'return_'||gap AS series,
            date_trunc('week',first_day::timestamp)::date::text AS day,'players' AS label,
            count(v.account_id) AS n,count(*) AS eligible,NULL::float8 AS seconds,NULL::float8 AS turns
        FROM first_visit f CROSS JOIN bounds CROSS JOIN unnest(ARRAY[1,7,30]) gap
        LEFT JOIN visits v ON v.account_id=f.account_id AND v.day=first_day+gap
        WHERE first_day BETWEEN start AND stop AND first_day+gap < (now() AT TIME ZONE 'UTC')::date GROUP BY 1,2,3
    ), chairs AS (
        SELECT g.day>=$1 AS current,coalesce(t.who,s.seated) AS who,coalesce(t.name,'unknown') AS name,s.commander
        FROM games g JOIN {SAT} s USING(game_id) LEFT JOIN game_tally_seat t USING(game_id,seat)
    ), decks AS (
        SELECT day>=$1 AS current,signature,sum(plays)::bigint AS n FROM deck_day CROSS JOIN bounds
        WHERE day BETWEEN start AND stop GROUP BY 1,2 HAVING sum(plays)>=$3::bigint
    ), ranks AS (
        SELECT current,'commander' AS series,commander::text AS label,count(*) AS n FROM chairs
        WHERE who='person' AND commander IS NOT NULL GROUP BY 1,3 HAVING count(*)>=$3
        UNION ALL SELECT current,who,name,count(*) FROM chairs WHERE who IN ('house','model') GROUP BY 1,2,3
        UNION ALL SELECT day>=$1,'card',card::text,sum(decks)::bigint FROM card_day CROSS JOIN bounds
        WHERE day BETWEEN start AND stop GROUP BY 1,3 HAVING sum(decks)>=$3
        UNION ALL SELECT current,'deck',split_part(signature,'-',1)||' cards #'||dense_rank() OVER(ORDER BY signature),n FROM decks
        UNION ALL SELECT (created_at AT TIME ZONE 'UTC')::date>=$1,'created',
             CASE WHEN guest THEN 'guest' ELSE 'account' END,count(*) FROM account CROSS JOIN bounds
        WHERE (created_at AT TIME ZONE 'UTC')::date BETWEEN start AND stop GROUP BY 1,3
    ), top AS (
        SELECT *,row_number() OVER(PARTITION BY current,series ORDER BY n DESC,label) AS place FROM ranks
    )
    SELECT * FROM measured UNION ALL SELECT * FROM cohorts
    UNION ALL SELECT current,series,NULL,label,n,NULL,NULL,NULL FROM top WHERE place<=50
    ORDER BY 1 DESC,2,3,5 DESC,4 LIMIT 32001",settled=settled("$4"));
    let rows = Row::find_by_statement(Statement::from_sql_and_values(
        read.get_database_backend(),
        sql,
        [from.into(), until.into(), listed.into(), open.into()],
    ))
    .all(&read)
    .await?;
    read.commit().await?;
    Ok(rows)
}
