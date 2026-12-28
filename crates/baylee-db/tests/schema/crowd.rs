//! A gateway's store after a long time: accounts, finished games and what they
//! add up to, in the numbers and the shape an old gateway has. All of it is made
//! up inside PostgreSQL, the same for the same numbers (`setseed`), so a hundred
//! thousand games take seconds.
//!
//! The tests of this crate ask the sums of a small one. `cargo run -p baylee-db
//! --example crowd` fills a database a gateway can then be started on.

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, TransactionTrait};
use time::OffsetDateTime;

/// How large.
#[derive(Clone, Copy, Debug)]
pub struct Crowd {
    /// The games on record.
    pub games: u32,
    /// The accounts that played them.
    pub accounts: u32,
    /// How many days they are spread over. More of them are of the last days than
    /// of the first, as at a gateway that grows.
    pub days: u32,
    /// The different cards of a day.
    pub cards: u32,
}

/// Fills the empty database behind `db`, whose games ended before `now`.
///
/// # Errors
///
/// When a statement fails; nothing is in the database then.
#[allow(clippy::too_many_lines)] // the statements, one after the other
pub async fn fill(db: &DatabaseConnection, now: OffsetDateTime, crowd: Crowd) -> Result<(), DbErr> {
    let Crowd {
        games,
        accounts,
        days,
        cards,
    } = crowd;
    let now = format!("to_timestamp({})", now.unix_timestamp());
    let statements = [
        "SELECT setseed(0.42)".to_owned(),
        format!(
            "INSERT INTO account (id, display_name, tag, guest, central_only, created_at, last_here) \
             SELECT uuidv7(), 'Crowd ' || n, n % 65536, n % 5 = 0, n % 5 <> 0, \
                 {now} - random() * interval '{days} days', \
                 ({now} - random() * random() * interval '{days} days')::date \
             FROM generate_series(1, {accounts}) n"
        ),
        // Of a hundred games seventy are of two AIs, ranked; the others are of
        // people.
        format!(
            "INSERT INTO game_record \
                 (game_id, kind, format, started_at, ended_at, turn, winners, end_reason, build, \
                  tallied) \
             SELECT id, kind, format, at, \
                 CASE WHEN fate < 0.97 THEN at + (120 + random() * 3000) * interval '1 second' END, \
                 CASE WHEN fate < 0.97 THEN 3 + (random() * random() * 40)::integer END, \
                 CASE WHEN fate < 0.90 THEN ARRAY[(random() < 0.5)::integer::smallint] \
                      WHEN fate < 0.97 THEN ARRAY[]::smallint[] END, \
                 CASE WHEN fate < 0.60 THEN 'LastPlayerStanding' WHEN fate < 0.90 THEN 'Conceded' \
                      WHEN fate < 0.92 THEN 'Draw' WHEN fate < 0.95 THEN 'nobody is left' \
                      WHEN fate < 0.97 THEN 'closed by an admin' END, \
                 '0.5.' || (n % 5), true \
             FROM (SELECT n, uuidv7()::text AS id, random() AS fate, \
                     {now} - interval '2 hours' \
                         - (random() * random()) * interval '{days} days' AS at, \
                     CASE WHEN n % 100 < 70 THEN 'ranked' WHEN n % 100 < 82 THEN 'room' \
                          WHEN n % 100 < 86 THEN 'challenge' WHEN n % 100 < 89 THEN 'adventure' \
                          WHEN n % 100 < 92 THEN 'lab' WHEN n % 100 < 93 THEN 'draft' END AS kind, \
                     CASE WHEN n % 100 < 93 THEN \
                          (ARRAY['commander', 'standard', 'modern', 'pauper'])[1 + n % 4] END \
                          AS format \
                 FROM generate_series(1, {games}) n) g"
        ),
        // Two chairs, sometimes one or four.
        format!(
            "INSERT INTO game_record_seat (game_id, seat, account_id, seated, colours, commander) \
             SELECT g.game_id, s.seat, \
                 CASE WHEN g.person AND s.seat = 0 THEN a.ids[1 + (g.n * 7919) % {accounts}] \
                      WHEN g.person AND g.n % 3 = 0 AND s.seat = 1 \
                          THEN a.ids[1 + (g.n * 104729) % {accounts}] END, \
                 CASE WHEN g.person AND (s.seat = 0 OR (g.n % 3 = 0 AND s.seat = 1)) THEN 'person' \
                      WHEN g.n % 4 = 0 THEN 'model' ELSE 'house' END, \
                 (ARRAY['W', 'U', 'B', 'R', 'G', 'WU', 'UB', 'BR', 'RG', 'WG', 'WUBRG', ''])\
                     [1 + ((g.n * 31 + s.seat * 17) % 12)], \
                 CASE WHEN g.format = 'commander' THEN ((g.n * 13 + s.seat * 5) % 60)::integer END \
             FROM (SELECT game_id, format, kind IS DISTINCT FROM 'ranked' \
                          OR row_number() OVER (ORDER BY game_id) % 10 = 0 AS person, \
                      row_number() OVER (ORDER BY game_id) AS n FROM game_record) g, \
                 LATERAL generate_series(0, CASE WHEN g.n % 25 = 0 THEN 3 WHEN g.n % 6 = 0 THEN 0 \
                     ELSE 1 END) AS s(seat), \
                 (SELECT array_agg(id) AS ids FROM account) a"
        ),
        "INSERT INTO game_tally (game_id, began) \
             SELECT game_id, CASE WHEN random() < 0.6 THEN (random() < 0.5)::integer::smallint END \
             FROM game_record"
            .to_owned(),
        "INSERT INTO game_tally_seat (game_id, seat, who, name, cards, answers, stood_in, clocks, \
             lost, back, sat_down, away) \
             SELECT s.game_id, s.seat, s.seated, \
                 CASE s.seated WHEN 'house' THEN 'expert' WHEN 'model' THEN 'model-' || (s.seat % 7) \
                     END, \
                 CASE WHEN s.commander IS NULL THEN 60 + (random() * 3)::integer ELSE 100 END, \
                 (20 + random() * 200)::integer, (random() < 0.02)::integer, \
                 (random() < 0.05)::integer, (random() < 0.05)::integer, (random() < 0.03)::integer, \
                 (random() < 0.02)::integer, random() < 0.02 \
             FROM game_record_seat s"
            .to_owned(),
        format!(
            "INSERT INTO card_day \
                 (day, card, decks, decided, won, cast_times, used, cut_off, reported) \
             SELECT day, card, decks, decks, (decks * random())::integer, decks * 2, decks, 0, 0 \
             FROM (SELECT ({now} AT TIME ZONE 'UTC')::date - d AS day, (c * 5 + d % 5) AS card, \
                     (random() * 9)::integer AS decks \
                 FROM generate_series(0, {days} - 1) d, generate_series(0, {cards} - 1) c) x"
        ),
        format!(
            "INSERT INTO answer_hour (hour, step, answers) \
             SELECT date_trunc('hour', {now}, 'UTC') - h * interval '1 hour', s, \
                 1 + (random() * 400)::bigint \
             FROM generate_series(0, {days} * 24 - 1) h, generate_series(3, 28) s"
        ),
        format!(
            "INSERT INTO people_day (day, back) \
             SELECT ({now} AT TIME ZONE 'UTC')::date - d, 1 + d % 4 \
             FROM generate_series(0, {days} - 1) d"
        ),
        "INSERT INTO counted_since (what, since) SELECT 'acts', min(started_at) FROM game_record \
             HAVING count(*) > 0 ON CONFLICT DO NOTHING"
            .to_owned(),
    ];
    // One connection for all: the seed is its own.
    let made = db.begin().await?;
    for statement in statements {
        made.execute_unprepared(&statement).await?;
    }
    made.commit().await?;
    // As autovacuum has long done where the games came one by one.
    db.execute_unprepared("ANALYZE").await.map(drop)
}
