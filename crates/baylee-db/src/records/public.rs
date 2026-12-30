//! A visitor's list and tape use the same statement. It cannot read a
//! record, a seat's sharing choice, a local display name or a deck.
use super::{ConnectionTrait, DbErr, Seated, Statement, Uuid};

/// Public table settings, recorded only for tables that qualify.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// Resolved game type, without settings or assignments.
    pub game_type: String,
    /// Names of enabled table modes.
    pub modes: Vec<String>,
}

/// A chair in seat order. Only Central can give it a name.
pub struct Chair {
    /// Central's account id, absent after deletion or for an unlinked seat.
    pub central: Option<Uuid>,
    /// What played this seat.
    pub seated: Seated,
}

/// One eligible game. The rated seat and delta come from Central together.
pub struct Game {
    /// Gateway game id.
    pub game: String,
    /// UTC day on which the game finished.
    pub day: String,
    /// The table's common format, if any.
    pub format: Option<String>,
    /// No account link in a ranked record.
    pub ranked: bool,
    /// The public settings.
    pub table: Table,
    /// Winning seat numbers, empty for a draw.
    pub winners: Vec<i16>,
    /// In seat order.
    pub chairs: Vec<Chair>,
    /// Compressed size for the tape limit.
    pub bytes: i64,
}

/// The local tag may differ from Central's if another account took it
/// first. Check at most one batch, with the tag first and namesakes next.
/// Neither a name nor a tag authorises anything without the matching id
/// and full handle from Central.
///
/// # Errors
/// Returns database errors.
pub async fn candidates(
    db: &impl ConnectionTrait,
    name: &str,
    tag: i32,
) -> Result<Vec<Uuid>, DbErr> {
    db.query_all_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "WITH candidates AS (
            SELECT id, 0 AS priority FROM account WHERE tag = $1 AND NOT guest
            UNION ALL
            (SELECT id, 1 FROM account WHERE display_name = $2 AND tag <> $1 AND NOT guest
             ORDER BY id LIMIT 8)
         )
         SELECT l.central_id FROM central_account_link l JOIN candidates a ON a.id = l.account_id
         ORDER BY a.priority, a.id LIMIT 8",
        [tag.into(), name.into()],
    ))
    .await?
    .into_iter()
    .map(|row| row.try_get("", "central_id"))
    .collect()
}

/// A cursor must itself belong to the eligible set. Looking up an
/// arbitrary id must never reveal even its relative finishing time.
const GAMES: &str = "
WITH mine AS (
    SELECT s.game_id, false AS ranked
    FROM central_account_link l JOIN game_record_seat s ON l.account_id = s.account_id
    WHERE l.central_id = $1 AND s.seated = 'person' AND s.delegated_by IS NULL
    UNION
    SELECT n.game_id, true FROM unnest($2::text[]) AS n(game_id)
    WHERE NOT EXISTS (SELECT FROM game_record_seat s WHERE s.game_id = n.game_id
                      AND (s.account_id IS NOT NULL OR s.delegated_by IS NOT NULL))
), eligible AS (
    SELECT r.game_id, r.ended_at, r.format, r.bytes, r.winners,
           m.ranked, p.game_type, p.modes
    FROM mine m JOIN game_record r USING (game_id)
    JOIN player_replay p USING (game_id)
    WHERE ($3::text IS NULL OR r.game_id = $3)
      AND r.started_at >= (SELECT at FROM player_replay_cutoff)
      AND r.complete AND r.ended_at IS NOT NULL AND r.winners IS NOT NULL
      AND r.end_reason IN ('LastPlayerStanding','LastTeamStanding','EffectWin','Draw','Star','Conceded')
      AND ((m.ranked AND r.kind = 'ranked' AND r.turn > 0)
           OR (NOT m.ranked AND r.kind = 'room' AND r.allow_spectators))
), page AS (
    SELECT * FROM eligible e WHERE $4::text IS NULL OR (e.ended_at,e.game_id) <
        (SELECT ended_at,game_id FROM eligible WHERE game_id = $4)
    ORDER BY ended_at DESC, game_id DESC LIMIT $5
)
SELECT p.*, to_char(p.ended_at AT TIME ZONE 'UTC','YYYY-MM-DD') AS day,
       s.seat, s.seated, l.central_id
FROM page p JOIN game_record_seat s USING (game_id)
LEFT JOIN central_account_link l ON l.account_id = s.account_id
ORDER BY p.ended_at DESC,p.game_id DESC,s.seat";

/// Finished games of the confirmed account and the ranked matches Central
/// names for it. With `only`, checks that one game for a tape.
///
/// # Errors
/// Returns database errors or a malformed roster.
pub async fn games(
    db: &impl ConnectionTrait,
    central: Option<Uuid>,
    ranked: Vec<String>,
    only: Option<String>,
    after: Option<String>,
    limit: u8,
) -> Result<Vec<Game>, DbErr> {
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            GAMES,
            [
                central.into(),
                ranked.into(),
                only.into(),
                after.into(),
                i64::from(limit).into(),
            ],
        ))
        .await?;
    let mut games = Vec::<Game>::new();
    for row in rows {
        let id: String = row.try_get("", "game_id")?;
        if games.last().is_none_or(|game| game.game != id) {
            games.push(Game {
                game: id,
                day: row.try_get("", "day")?,
                format: row.try_get("", "format")?,
                ranked: row.try_get("", "ranked")?,
                table: Table {
                    game_type: row.try_get("", "game_type")?,
                    modes: row.try_get("", "modes")?,
                },
                winners: row.try_get("", "winners")?,
                chairs: Vec::new(),
                bytes: row.try_get("", "bytes")?,
            });
        }
        let game = games
            .last_mut()
            .ok_or_else(|| DbErr::Custom("missing replay".into()))?;
        let seat: i16 = row.try_get("", "seat")?;
        if usize::try_from(seat).ok() != Some(game.chairs.len()) || seat >= 8 {
            return Err(DbErr::Custom("invalid replay roster".into()));
        }
        let seated: Option<String> = row.try_get("", "seated")?;
        game.chairs.push(Chair {
            central: row.try_get("", "central_id")?,
            seated: Seated::of_column(seated.as_deref()),
        });
    }
    Ok(games)
}
