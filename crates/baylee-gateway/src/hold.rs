//! One supervised gateway to a database.
//!
//! A gateway that starts its own agent would, started twice on one database,
//! restore every running game twice and count every ranked match twice. So it
//! holds an advisory lock on a connection of its own, taken before it migrates
//! anything: a second one says so in one sentence and ends. A gateway whose
//! agent is the operator's holds nothing, as it always did (two of them on one
//! database are the operator's to run).
//!
//! The lock goes with its connection. Whoever loses it stops as for a deploy,
//! the games stored, and is started again by its supervisor
//! ([`baylee_companions::wire::EXIT_AGAIN`]); but only once the database
//! answers, since a start without one would end the gateway for good.

use baylee_db::challenges::Owner;
use sea_orm::DatabaseConnection;
use std::time::Duration;
use tokio::sync::watch;

/// How often the lock's connection is looked at.
const LOOK_EVERY: Duration = Duration::from_secs(3);
/// How long a start waits for the lock: the gateway before this one may still
/// be storing its games, which its supervisor gives it 30 s for, and
/// `PostgreSQL` notices a dead peer a little later.
const WAITS: Duration = Duration::from_secs(40);

/// The lock, as the running gateway holds it.
pub(crate) struct Hold(watch::Receiver<bool>);

impl Hold {
    /// Takes the lock on `db`'s schema.
    ///
    /// # Errors
    /// One sentence for the operator: another gateway holds it, or the
    /// database failed.
    pub(crate) async fn take(db: &DatabaseConnection) -> Result<Self, String> {
        let until = tokio::time::Instant::now() + WAITS;
        let mut owner = loop {
            match Owner::acquire_gateway(db).await {
                Ok(Some(owner)) => break owner,
                Ok(None) if tokio::time::Instant::now() >= until => {
                    return Err(
                        "another gateway runs on this database: stop that one, or give this one \
                         a database of its own"
                            .into(),
                    );
                }
                Ok(None) => tokio::time::sleep(Duration::from_millis(500)).await,
                Err(e) => return Err(format!("the database cannot be locked: {e}")),
            }
        };
        let (lose, lost) = watch::channel(false);
        let db = db.clone();
        tokio::spawn(async move {
            while matches!(
                tokio::time::timeout(LOOK_EVERY, owner.check()).await,
                Ok(Ok(()))
            ) {
                tokio::time::sleep(LOOK_EVERY).await;
            }
            drop(owner);
            tracing::error!("the database dropped this gateway's hold on it");
            while !matches!(
                tokio::time::timeout(LOOK_EVERY, db.ping()).await,
                Ok(Ok(()))
            ) {
                tokio::time::sleep(LOOK_EVERY).await;
            }
            let _ = lose.send(true);
        });
        Ok(Self(lost))
    }
}

/// Resolves when this gateway lost its hold and should be started again; never
/// for one that needs none.
pub(crate) async fn lost(state: &crate::Shared) {
    if let Some(Hold(lost)) = &state.hold {
        let mut lost = lost.clone();
        if lost.wait_for(|lost| *lost).await.is_ok() {
            return;
        }
    }
    std::future::pending::<()>().await;
}
