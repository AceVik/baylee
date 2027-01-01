//! Separate from hidden-hand consent. The positive opening decision excludes
//! locked and private rooms, including a locked room allowing spectators.
//! Neither this module nor the database receives a bearer secret.
use super::{ConnectionTrait, DatabaseConnection, DbErr, Statement, TransactionTrait, Uuid};

const ELIGIBLE:&str="
    SELECT DISTINCT r.game_id, r.bytes, s.account_id,r.format,r.ended_at
      FROM game_record r JOIN player_replay p USING(game_id)
      JOIN game_record_seat s USING(game_id)
     WHERE r.kind='room' AND r.allow_spectators
       AND r.started_at >= (SELECT at FROM player_replay_cutoff)
       AND r.complete AND r.ended_at IS NOT NULL AND r.winners IS NOT NULL
       AND r.end_reason IN ('LastPlayerStanding','LastTeamStanding','EffectWin','Draw','Star','Conceded')
       AND s.seated='person' AND s.delegated_by IS NULL AND s.account_id IS NOT NULL";

/// The owner can list and revoke links by this id. It cannot grant access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// Independent revocation id.
    pub id: Uuid,
    /// The game in the owner's replay library.
    pub game: String,
}

/// Create only for the signed-in person who played. Serialise against
/// concurrent creation and account deletion before counting live links.
///
/// # Errors
/// A database operation failed.
pub async fn create(
    db: &DatabaseConnection,
    owner: Uuid,
    game: &str,
    digest: [u8; 32],
) -> Result<Option<Uuid>, DbErr> {
    let tx = db.begin().await?;
    let backend = db.get_database_backend();
    if tx
        .query_one_raw(Statement::from_sql_and_values(
            backend,
            "SELECT id FROM account WHERE id=$1 AND NOT guest FOR UPDATE",
            [owner.into()],
        ))
        .await?
        .is_none()
    {
        tx.rollback().await?;
        return Ok(None);
    }
    let id = Uuid::now_v7();
    let result = tx
        .execute_raw(Statement::from_sql_and_values(
            backend,
            format!(
                "WITH eligible AS ({ELIGIBLE})
            INSERT INTO replay_link(id,owner_id,game_id,digest)
            SELECT $3,account_id,game_id,$4 FROM eligible
            WHERE account_id=$1 AND game_id=$2
              AND (SELECT count(*) FROM replay_link WHERE owner_id=$1)<100
            ON CONFLICT DO NOTHING"
            ),
            [owner.into(), game.into(), id.into(), digest.to_vec().into()],
        ))
        .await?;
    tx.commit().await?;
    Ok((result.rows_affected() == 1).then_some(id))
}

/// This lookup never returns a record or any seat metadata.
///
/// # Errors
/// A database operation failed.
pub async fn resolve(
    db: &impl ConnectionTrait,
    digest: [u8; 32],
) -> Result<Option<(Link, u64)>, DbErr> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            format!(
                "WITH eligible AS ({ELIGIBLE})
            SELECT l.id,l.game_id,e.bytes FROM replay_link l
            JOIN eligible e ON e.game_id=l.game_id AND e.account_id=l.owner_id
            WHERE l.digest=$1"
            ),
            [digest.to_vec().into()],
        ))
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let bytes: i64 = row.try_get("", "bytes")?;
    Ok(Some((
        Link {
            id: row.try_get("", "id")?,
            game: row.try_get("", "game_id")?,
        },
        u64::try_from(bytes).unwrap_or(u64::MAX),
    )))
}

/// A bounded hint for the chooser. Creation and redemption still check the
/// current record independently of this list.
///
/// # Errors
/// A database operation failed.
pub async fn available(
    db: &impl ConnectionTrait,
    owner: Uuid,
) -> Result<Vec<(String, Option<String>)>, DbErr> {
    db.query_all_raw(Statement::from_sql_and_values(db.get_database_backend(),
        format!("WITH eligible AS ({ELIGIBLE}) SELECT game_id,format FROM eligible WHERE account_id=$1 ORDER BY ended_at DESC,game_id LIMIT 500"),[owner.into()])).await?
        .into_iter().map(|r|Ok((r.try_get("","game_id")?,r.try_get("","format")?))).collect()
}

/// All live ids for this account, newest first. No digests.
///
/// # Errors
/// A database operation failed.
pub async fn list(db: &impl ConnectionTrait, owner: Uuid) -> Result<Vec<Link>, DbErr> {
    db.query_all_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT id,game_id FROM replay_link WHERE owner_id=$1 ORDER BY id DESC LIMIT 100",
        [owner.into()],
    ))
    .await?
    .into_iter()
    .map(|r| {
        Ok(Link {
            id: r.try_get("", "id")?,
            game: r.try_get("", "game_id")?,
        })
    })
    .collect()
}

/// A repeated revocation or another account's id has no effect.
///
/// # Errors
/// A database operation failed.
pub async fn revoke(db: &impl ConnectionTrait, owner: Uuid, id: Uuid) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "DELETE FROM replay_link WHERE owner_id=$1 AND id=$2",
        [owner.into(), id.into()],
    ))
    .await?;
    Ok(())
}
