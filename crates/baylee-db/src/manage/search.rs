//! A single search of public names and non-secret identifiers.
use super::{PLAYED, SAT, players, settled};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, FromQueryResult, Statement};

/// A link to one item in the store.
#[derive(FromQueryResult)]
pub struct Found {
    /// Where to look.
    pub kind: String,
    /// The key to open it.
    pub id: String,
    /// What it is called.
    pub label: String,
    /// A display name's tag.
    pub tag: Option<i32>,
}

/// Eight of each kind at most, by display name, game id, kind, format,
/// log part or action. Never match order arguments or log text.
///
/// # Errors
/// If the bounded search fails.
pub async fn find(
    db: &DatabaseConnection,
    q: &str,
    open: Vec<String>,
) -> Result<Vec<Found>, DbErr> {
    let read = players::searching(db).await?;
    let name = players::Sought::parse(q);
    let rows=Found::find_by_statement(Statement::from_sql_and_values(read.get_database_backend(),format!(
        "WITH names AS (SELECT a.id,a.display_name,a.tag FROM account a WHERE {})
        (SELECT 'player' AS kind,id::text,display_name AS label,tag FROM names ORDER BY display_name,id LIMIT 8)
        UNION ALL (SELECT 'finished',p.game_id,concat_ws(' ',p.kind,p.format),NULL::integer FROM {PLAYED} p
        WHERE {} AND (strpos(lower(p.game_id),lower($3))>0 OR strpos(lower(p.kind),lower($3))>0
        OR strpos(lower(p.format),lower($3))>0 OR (p.kind<>'ranked' AND p.game_id IN
        (SELECT s.game_id FROM {SAT} s JOIN names a ON a.id=s.account_id)))
        ORDER BY p.started_at DESC,p.game_id LIMIT 8)
        UNION ALL (SELECT DISTINCT 'log',part,part,NULL::integer FROM log_line WHERE strpos(lower(part),lower($3))>0 ORDER BY part LIMIT 8)
        UNION ALL (SELECT 'order',id::text,action,NULL::integer FROM audit WHERE strpos(lower(action),lower($3))>0
        OR strpos(id::text,lower($3))>0 ORDER BY id DESC LIMIT 8)",
        players::of_name("$1","$2"),settled("$4")),[name.name.into(),name.tag.into(),q.into(),open.into()])).all(&read).await?;
    read.commit().await?;
    Ok(rows)
}
