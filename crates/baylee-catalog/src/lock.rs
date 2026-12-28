//! One import at a time in one database, whoever starts it: a gateway that
//! keeps its own table ([`crate::keep`]), the `baylee-catalog` command and a
//! deploy's upgrade ([`crate::upgrade`]) all take this lock.

use crate::Catalog;
use anyhow::{Context, Result};
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbBackend, SqlxPostgresConnector,
    Statement, TransactionTrait,
};

/// The lock, held until [`Held::release`] or until this is dropped.
pub struct Held {
    lock: DatabaseTransaction,
    db: DatabaseConnection,
}

/// Takes the import lock. `wait` stands in line for it; without `wait` the
/// answer is `None` where somebody else holds it.
///
/// The lock must not borrow the only connection from a one-slot caller pool.
/// Its connection options and callbacks (`search_path` included) are cloned
/// into a temporary pool dedicated to this one advisory-lock transaction.
///
/// # Errors
/// When the database fails.
pub async fn take(catalog: &Catalog, wait: bool) -> Result<Option<Held>> {
    let pool = catalog.db.get_postgres_connection_pool();
    let lock_pool = pool
        .options()
        .clone()
        .max_connections(1)
        .min_connections(0)
        .connect_with((*pool.connect_options()).clone())
        .await
        .context("opening the dedicated import connection")?;
    let db = SqlxPostgresConnector::from_sqlx_postgres_pool(lock_pool);
    // Transaction-scoped so errors and cancellation release it. Namespaced by
    // schema: installations and integration-test sandboxes are independent.
    let lock = db.begin().await.context("opening the import lock")?;
    let key = "hashtextextended(current_schema() || ':baylee-catalog-upgrade', 0)";
    let ask = |sql: String| Statement::from_string(DbBackend::Postgres, sql);
    let acquired = if wait {
        lock.execute_raw(ask(format!("SELECT pg_advisory_xact_lock({key})")))
            .await
            .context("waiting for the import lock")?;
        true
    } else {
        lock.query_one_raw(ask(format!(
            "SELECT pg_try_advisory_xact_lock({key}) AS acquired"
        )))
        .await?
        .context("the import lock returned no row")?
        .try_get::<bool>("", "acquired")?
    };
    let held = Held { lock, db };
    if acquired {
        return Ok(Some(held));
    }
    held.release().await?;
    Ok(None)
}

impl Held {
    /// Gives the lock back and closes its connection.
    ///
    /// # Errors
    /// When the database fails; the lock is gone with the connection then.
    pub async fn release(self) -> Result<()> {
        self.lock
            .commit()
            .await
            .context("releasing the import lock")?;
        self.db
            .close()
            .await
            .context("closing the import connection")
    }
}
