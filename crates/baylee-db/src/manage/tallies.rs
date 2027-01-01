//! Adding up finished games one by one, in the background: the next record to
//! read ([`next`], [`record`]), what it adds up to ([`keep`]), the games
//! somebody reported ([`reported`]), and the counts that have no record
//! ([`answered`]).

use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement, TransactionTrait, Value,
};
use time::OffsetDateTime;

use super::settled;

/// A game without an end that began this long ago and does not run is over: its
/// engine or the gateway stopped.
const CUT_OFF_AFTER: time::Duration = time::Duration::hours(24);

/// The longest name of what sat at a chair, in characters.
pub const MAX_NAME: usize = 80;

/// A finished game to add up.
#[derive(Clone, Debug, PartialEq, Eq, FromQueryResult)]
pub struct Untallied {
    /// Its id.
    pub game_id: String,
    /// The bytes of its record, compressed.
    pub bytes: i64,
    /// Whether somebody won or lost it: not a drawn, closed or abandoned one.
    pub decided: bool,
    /// Whether it stopped without an end.
    pub cut_off: bool,
    /// The winning seats.
    pub winners: Vec<i16>,
    /// For each chair in seat order what sat there: `person`, `house`, `model`,
    /// or nothing where the store does not say.
    pub seated: Vec<String>,
}

/// The columns of [`Untallied`] over `game_record p`.
fn untallied() -> String {
    format!(
        "SELECT p.game_id, coalesce(p.winners, '{{}}') AS winners, p.ended_at IS NULL AS cut_off, \
             {} IN ('won', 'given_up') AS decided, \
             coalesce((SELECT sum(octet_length(c.data)) FROM game_record_chunk c \
                 WHERE c.game_id = p.game_id), 0)::bigint AS bytes, \
             ARRAY(SELECT coalesce(s.seated, '') FROM game_record_seat s \
                 WHERE s.game_id = p.game_id ORDER BY s.seat) AS seated \
         FROM game_record p",
        super::END
    )
}

/// The newest finished game that is not added up yet, `unsettled` being those
/// that are still played and those whose end is still being written: a game is
/// added up once, so not before it says who won.
///
/// # Errors
///
/// When the query fails.
pub async fn next(
    db: &impl ConnectionTrait,
    now: OffsetDateTime,
    unsettled: &[String],
) -> Result<Option<Untallied>, DbErr> {
    let sql = format!(
        "{} WHERE NOT p.tallied AND {} AND (p.ended_at IS NOT NULL OR p.started_at < $1) \
         ORDER BY p.started_at DESC LIMIT 1",
        untallied(),
        settled("$2")
    );
    let values: [Value; 2] = [(now - CUT_OFF_AFTER).into(), unsettled.to_vec().into()];
    Untallied::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        sql,
        values,
    ))
    .one(db)
    .await
}

/// The game `game`, which may be added up already.
///
/// # Errors
///
/// When the query fails.
pub async fn tallied(db: &impl ConnectionTrait, game: &str) -> Result<Option<Untallied>, DbErr> {
    Untallied::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!("{} WHERE p.game_id = $1", untallied()),
        [game.into()],
    ))
    .one(db)
    .await
}

/// How many finished games are not added up yet.
///
/// # Errors
///
/// When the query fails.
pub async fn waiting(
    db: &impl ConnectionTrait,
    now: OffsetDateTime,
    unsettled: &[String],
) -> Result<i64, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!(
            "SELECT count(*) AS n FROM game_record p WHERE NOT p.tallied AND {} \
                 AND (p.ended_at IS NOT NULL OR p.started_at < $1)",
            settled("$2")
        ),
        [(now - CUT_OFF_AFTER).into(), unsettled.to_vec().into()],
    ))
    .await?
    .map_or(Ok(0), |row| row.try_get("", "n"))
}

/// The pieces of `game`'s record, one gzip member each, in their order.
///
/// # Errors
///
/// When the query fails.
pub async fn record(db: &impl ConnectionTrait, game: &str) -> Result<Vec<Vec<u8>>, DbErr> {
    db.query_all_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT data FROM game_record_chunk WHERE game_id = $1 ORDER BY seq",
        [game.into()],
    ))
    .await?
    .iter()
    .map(|row| row.try_get("", "data"))
    .collect()
}

/// What a game adds up to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// The table rules resolved from the preset.
    pub game_type: Option<String>,
    /// Decks to count for the day, without the seat that played them.
    pub decks: Vec<String>,
    /// The seat whose turn was the first, where its record says it.
    pub began: Option<i16>,
    /// Whether its record says what its cards did.
    pub acts: bool,
    /// Its chairs, in seat order.
    pub seats: Vec<SeatTally>,
    /// Its cards, each once.
    pub cards: Vec<CardTally>,
}

/// What one chair adds up to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeatTally {
    /// `person`, `house` or `model`.
    pub who: &'static str,
    /// Which house level or model, at most [`MAX_NAME`] characters.
    pub name: Option<String>,
    /// The cards of its deck.
    pub cards: i32,
    /// The inputs made for it.
    pub answers: i32,
    /// Those the house made because its player was gone.
    pub stood_in: i32,
    /// Those its clock made.
    pub clocks: i32,
    /// How often its connection was lost.
    pub lost: i32,
    /// How often its player was back in time.
    pub back: i32,
    /// How often the house sat down after a loss.
    pub sat_down: i32,
    /// Whether the house still sat there at the end.
    pub away: bool,
}

/// What a game adds to one card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardTally {
    /// Its `CardIndex`.
    pub card: i32,
    /// People's decks with it.
    pub decks: i32,
    /// Those of them that won or lost.
    pub decided: i32,
    /// Those that won.
    pub won: i32,
    /// How often it was cast or played as a land, by anybody.
    pub cast: i32,
    /// How often an ability of it went on the stack.
    pub used: i32,
}

/// Keeps what `game` adds up to, once: a game that is added up already is left
/// alone. `None` marks one whose record says nothing.
///
/// # Errors
///
/// When a statement fails; nothing is kept then.
pub async fn keep(db: &DatabaseConnection, game: &str, tally: Option<&Tally>) -> Result<(), DbErr> {
    let read = db.begin().await?;
    let backend = read.get_database_backend();
    let taken = read
        .execute_raw(Statement::from_sql_and_values(
            backend,
            "UPDATE game_record SET tallied = true WHERE game_id = $1 AND NOT tallied",
            [game.into()],
        ))
        .await?;
    let Some(tally) = tally.filter(|_| taken.rows_affected() == 1) else {
        return read.commit().await;
    };
    read.execute_raw(Statement::from_sql_and_values(
        backend,
        "INSERT INTO game_tally (game_id, began,game_type) VALUES ($1, $2,$3)",
        [
            game.into(),
            tally.began.into(),
            tally.game_type.clone().into(),
        ],
    ))
    .await?;
    if !tally.decks.is_empty() {
        read.execute_raw(Statement::from_sql_and_values(backend,
            "INSERT INTO deck_day(day,signature,plays)
             SELECT (started_at AT TIME ZONE 'UTC')::date, d, count(*) FROM game_record CROSS JOIN unnest($2::text[]) d
             WHERE game_id=$1 GROUP BY 1,2 ORDER BY 1,2
             ON CONFLICT(day,signature) DO UPDATE SET plays=deck_day.plays+excluded.plays",
             [game.into(),tally.decks.clone().into()])).await?;
    }
    for (seat, of) in (0_i16..).zip(&tally.seats) {
        read.execute_raw(Statement::from_sql_and_values(
            backend,
            "INSERT INTO game_tally_seat (game_id, seat, who, name, cards, answers, stood_in, \
                 clocks, lost, back, sat_down, away) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
            [
                game.into(),
                seat.into(),
                of.who.into(),
                of.name.clone().into(),
                of.cards.into(),
                of.answers.into(),
                of.stood_in.into(),
                of.clocks.into(),
                of.lost.into(),
                of.back.into(),
                of.sat_down.into(),
                of.away.into(),
            ],
        ))
        .await?;
    }
    if !tally.cards.is_empty() {
        let column = |of: fn(&CardTally) -> i32| -> Value {
            tally.cards.iter().map(of).collect::<Vec<i32>>().into()
        };
        read.execute_raw(Statement::from_sql_and_values(
            backend,
            "INSERT INTO card_day (day, card, decks, decided, won, cast_times, used, cut_off, reported) \
             SELECT (r.started_at AT TIME ZONE 'UTC')::date, c.card, c.decks, c.decided, c.won, \
                 c.cast_times, c.used, CASE WHEN r.ended_at IS NULL THEN 1 ELSE 0 END, 0 \
             FROM game_record r, unnest($2::integer[], $3::integer[], $4::integer[], $5::integer[], \
                 $6::integer[], $7::integer[]) AS c(card, decks, decided, won, cast_times, used) \
             WHERE r.game_id = $1 \
             ON CONFLICT (day, card) DO UPDATE SET decks = card_day.decks + EXCLUDED.decks, \
                 decided = card_day.decided + EXCLUDED.decided, won = card_day.won + EXCLUDED.won, \
                 cast_times = card_day.cast_times + EXCLUDED.cast_times, \
                 used = card_day.used + EXCLUDED.used, cut_off = card_day.cut_off + EXCLUDED.cut_off",
            [
                game.into(),
                column(|of| of.card),
                column(|of| of.decks),
                column(|of| of.decided),
                column(|of| of.won),
                column(|of| of.cast),
                column(|of| of.used),
            ],
        ))
        .await?;
    }
    if tally.acts {
        read.execute_raw(Statement::from_sql_and_values(
            backend,
            "INSERT INTO counted_since (what, since) \
             SELECT 'acts', started_at FROM game_record WHERE game_id = $1 \
             ON CONFLICT (what) DO UPDATE SET since = least(counted_since.since, EXCLUDED.since)",
            [game.into()],
        ))
        .await?;
    }
    read.commit().await
}

/// Notes that somebody reported a fault about `game`, once for each game.
///
/// # Errors
///
/// When the statement fails.
pub async fn reported(db: &impl ConnectionTrait, game: &str) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO game_reported (game_id) SELECT game_id FROM game_record WHERE game_id = $1 \
         ON CONFLICT DO NOTHING",
        [game.into()],
    ))
    .await?;
    Ok(())
}

/// A reported game that is added up while its cards are not marked yet.
///
/// # Errors
///
/// When the query fails.
pub async fn next_reported(db: &impl ConnectionTrait) -> Result<Option<String>, DbErr> {
    db.query_one_raw(Statement::from_string(
        db.get_database_backend(),
        "SELECT g.game_id FROM game_reported g JOIN game_record r ON r.game_id = g.game_id \
         WHERE NOT g.tallied AND r.tallied ORDER BY g.reported_at LIMIT 1",
    ))
    .await?
    .map(|row| row.try_get("", "game_id"))
    .transpose()
}

/// Counts the reported `game` for each of its `cards`, once.
///
/// # Errors
///
/// When a statement fails; nothing is counted then.
pub async fn keep_reported(
    db: &DatabaseConnection,
    game: &str,
    cards: Vec<i32>,
) -> Result<(), DbErr> {
    let read = db.begin().await?;
    let backend = read.get_database_backend();
    let taken = read
        .execute_raw(Statement::from_sql_and_values(
            backend,
            "UPDATE game_reported SET tallied = true WHERE game_id = $1 AND NOT tallied",
            [game.into()],
        ))
        .await?;
    if taken.rows_affected() == 1 && !cards.is_empty() {
        read.execute_raw(Statement::from_sql_and_values(
            backend,
            "UPDATE card_day c SET reported = c.reported + 1 FROM game_record r \
             WHERE r.game_id = $1 AND c.day = (r.started_at AT TIME ZONE 'UTC')::date \
                 AND c.card = ANY($2::integer[])",
            [game.into(), cards.into()],
        ))
        .await?;
    }
    read.commit().await
}

/// Adds the games' `answers` of the hour of `now`: each the step of the scale it
/// is on, and how many took that long.
///
/// # Errors
///
/// When the statement fails.
pub async fn answered(
    db: &impl ConnectionTrait,
    now: OffsetDateTime,
    answers: &[(i16, i64)],
) -> Result<(), DbErr> {
    if answers.is_empty() {
        return Ok(());
    }
    let (steps, counts): (Vec<i16>, Vec<i64>) = answers.iter().copied().unzip();
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO answer_hour (hour, step, answers) \
         SELECT date_trunc('hour', $1::timestamptz, 'UTC'), a.step, a.answers \
         FROM unnest($2::smallint[], $3::bigint[]) AS a(step, answers) \
         ON CONFLICT (hour, step) DO UPDATE SET answers = answer_hour.answers + EXCLUDED.answers",
        [now.into(), steps.into(), counts.into()],
    ))
    .await?;
    Ok(())
}

/// Since when `what` is counted.
///
/// # Errors
///
/// When the query fails.
pub async fn since(db: &impl ConnectionTrait, what: &str) -> Result<Option<String>, DbErr> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        concat!(
            "SELECT ",
            super::iso!("since"),
            " AS since FROM counted_since WHERE what = $1"
        ),
        [what.into()],
    ))
    .await?
    .map(|row| row.try_get("", "since"))
    .transpose()
}
