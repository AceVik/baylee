//! PostgreSQL startup. Production schema names are never supplied by a caller.

use super::{ConnectionTrait, Error, Store, column};
use sea_orm::{ConnectOptions, Database};
use sha2::{Digest, Sha256};
use std::{path::Path, time::Duration};
use url::{Host, Url};

const MIGRATIONS: &[&str] = &[
    include_str!("schema.sql"),
    include_str!("schema_roster.sql"),
    include_str!("schema_loot.sql"),
    include_str!("schema_guild.sql"),
    include_str!("schema_market.sql"),
    include_str!("schema_duel.sql"),
    include_str!("schema_friends.sql"),
    include_str!("schema_team.sql"),
];
const SCHEMA: &str = "baylee_realm";

enum Startup {
    Migrate,
    Check,
}

impl Store {
    /// Connect to PostgreSQL 18+ and migrate `baylee_realm` under a transaction
    /// lock. Plain connections are restricted to loopback. A remote URL must
    /// specify exactly `sslmode=verify-full` and an absolute `sslrootcert`.
    ///
    /// # Errors
    /// Invalid endpoint, unavailable database, incompatible server or migration history.
    pub async fn connect(url: &str) -> Result<Self, Error> {
        Self::open(url, SCHEMA).await
    }

    /// Connect to an existing realm for operator maintenance. Never creates
    /// or upgrades a database, even if a different endpoint was selected.
    ///
    /// # Errors
    /// Endpoint, database or schema errors including unapplied migrations.
    pub async fn maintenance(url: &str) -> Result<Self, Error> {
        Self::start(url, SCHEMA, Startup::Check).await
    }

    pub(super) async fn open(url: &str, schema: &str) -> Result<Self, Error> {
        Self::start(url, schema, Startup::Migrate).await
    }

    async fn start(url: &str, schema: &str, mode: Startup) -> Result<Self, Error> {
        if !(1..=63).contains(&schema.len())
            || !schema
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(Error::Schema);
        }
        let endpoint = Url::parse(url).map_err(|_| Error::Invalid)?;
        if !allowed(&endpoint) {
            return Err(Error::Invalid);
        }
        let mut options = ConnectOptions::new(url);
        options
            .min_connections(1)
            .max_connections(8)
            .connect_timeout(Duration::from_secs(5))
            .acquire_timeout(Duration::from_secs(5))
            .sqlx_logging(false)
            .map_sqlx_postgres_opts(|pg| {
                pg.application_name("baylee-realm").options([
                    ("statement_timeout", "5s"),
                    ("lock_timeout", "2s"),
                    ("idle_in_transaction_session_timeout", "10s"),
                    ("synchronous_commit", "on"),
                    ("search_path", "pg_catalog"),
                ])
            });
        let store = Self {
            db: Database::connect(options).await?,
            schema: schema.to_owned(),
        };
        store.initialize(mode).await?;
        Ok(store)
    }

    async fn initialize(&self, mode: Startup) -> Result<(), Error> {
        let tx = self.transaction().await?;
        self.lock(&tx, "migration").await?;
        let server = tx
            .query_one_raw(self.statement(
                "SELECT pg_catalog.current_setting('server_version_num')::integer AS version",
                vec![],
            ))
            .await?
            .ok_or(Error::Schema)?;
        if column::<i32>(&server, "version")? < 180_000 {
            return Err(Error::Schema);
        }

        if matches!(mode, Startup::Migrate) {
            tx.execute_unprepared(&self.sql(
                "CREATE SCHEMA IF NOT EXISTS @realm;
                 CREATE TABLE IF NOT EXISTS @realm.schema_version (
                     version integer PRIMARY KEY,
                     digest bytea NOT NULL CHECK (pg_catalog.octet_length(digest)=32)
                 )",
            ))
            .await?;
        }
        let limit = i64::try_from(MIGRATIONS.len() + 1).map_err(|_| Error::Schema)?;
        let history = tx
            .query_all_raw(self.statement(
                "SELECT version, digest FROM @realm.schema_version ORDER BY version LIMIT $1",
                vec![limit.into()],
            ))
            .await?;
        if history.len() > MIGRATIONS.len()
            || (matches!(mode, Startup::Check) && history.len() != MIGRATIONS.len())
        {
            return Err(Error::Schema);
        }
        for (index, sql) in MIGRATIONS.iter().enumerate() {
            let version = i32::try_from(index + 1).map_err(|_| Error::Schema)?;
            // A Windows checkout may use CRLF for the same migration.
            let digest = Sha256::digest(sql.replace("\r\n", "\n").as_bytes()).to_vec();
            if let Some(row) = history.get(index) {
                if column::<i32>(row, "version")? != version
                    || column::<Vec<u8>>(row, "digest")? != digest
                {
                    return Err(Error::Schema);
                }
            } else {
                tx.execute_unprepared(&self.sql(sql)).await?;
                tx.execute_raw(self.statement(
                    "INSERT INTO @realm.schema_version(version,digest) VALUES($1,$2)",
                    vec![version.into(), digest.into()],
                ))
                .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}

fn allowed(url: &Url) -> bool {
    if !matches!(url.scheme(), "postgres" | "postgresql")
        || !url.has_host()
        || url.fragment().is_some()
        || url.path().len() <= 1
    {
        return false;
    }
    if url.query().is_none() {
        return loopback(url);
    }
    let pairs: Vec<_> = url.query_pairs().collect();
    pairs.len() == 2
        && pairs
            .iter()
            .any(|(key, value)| key == "sslmode" && value == "verify-full")
        && pairs
            .iter()
            .any(|(key, value)| key == "sslrootcert" && Path::new(value.as_ref()).is_absolute())
}

pub(super) fn loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        Some(Host::Domain(host)) => {
            host == "localhost"
                || host
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{endpoint, isolated};

    #[tokio::test]
    async fn team_migration_preserves_existing_enemy_and_respawn_rows() {
        use crate::{EnemyClaim, Uuid, tests};
        use baylee_world_engine::Loot;
        use baylee_world_protocol::Outcome;

        isolated(|db| async move {
            tests::reset_fixture(&db, 7).await;
            db.db
                .execute_unprepared(&db.sql(&MIGRATIONS[..7].join("\n")))
                .await
                .map_err(|_| ())
                .unwrap();
            let seats = [("a".repeat(64), tests::character())];
            let encounter = Uuid::now_v7();
            db.save(&seats[0].0, &seats[0].1).await.unwrap();
            db.reserve_at(encounter, &seats).await.unwrap();
            let loot = Loot::standard(9);
            db.db
                .execute_raw(db.statement(
                    "INSERT INTO @realm.enemy_claims (enemy, encounter, loot, available_at)
                     VALUES (9, $1, $2, NULL), (2, NULL, NULL, statement_timestamp() + INTERVAL '5 minutes')",
                    vec![encounter.into(), crate::record::encode(&loot).unwrap().into()],
                ))
                .await
                .map_err(|_| ())
                .unwrap();
            let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
            let claims = fresh.enemy_claims().await.unwrap();
            assert_eq!(claims[0], EnemyClaim::Fighting { encounter, loot });
            assert!(matches!(claims[1], EnemyClaim::Respawning { enemy: 2, .. }));
            fresh.reserve_enemy_at(encounter, &seats, loot).await.unwrap();
            let updates = seats.map(|(owner, c)| (owner, tests::next(&c)));
            fresh.settle(encounter, Outcome::Aborted, &updates).await.unwrap();
            assert!(matches!(
                fresh.enemy_claims().await.unwrap().as_slice(),
                [EnemyClaim::Respawning { enemy: 2, .. }]
            ));
        })
        .await;
    }

    #[tokio::test]
    async fn maintenance_requires_an_existing_up_to_date_schema() {
        isolated(|db| async move {
            let check = Store::start(&endpoint(), &db.schema, Startup::Check)
                .await
                .unwrap();
            check.db.close().await.map_err(|_| ()).unwrap();
            // Simulate an empty schema with only the version table. An admin
            // command must leave it untouched, even if migrations would succeed.
            crate::tests::reset_fixture(&db, 0).await;
            assert!(matches!(
                Store::start(&endpoint(), &db.schema, Startup::Check).await,
                Err(Error::Schema)
            ));
            let versions = db
                .db
                .query_all_raw(db.statement("SELECT version FROM @realm.schema_version", vec![]))
                .await
                .map_err(|_| ())
                .unwrap();
            assert!(versions.is_empty());
        })
        .await;
    }

    #[test]
    fn remote_access_requires_a_verified_endpoint_without_overrides() {
        for url in [
            "postgres://127.0.0.1/db",
            "postgresql://[::1]:5432/db",
            "postgres://db.invalid/db?sslmode=verify-full&sslrootcert=/cert.pem",
        ] {
            assert!(allowed(&Url::parse(url).unwrap()));
        }
        for url in [
            "postgres://db.invalid/db",
            "postgres://127.0.0.1/db?host=remote.invalid",
            "postgres://db.invalid/db?sslmode=require&sslrootcert=/cert.pem",
            "postgres://db.invalid/db?sslmode=verify-full&sslrootcert=relative.pem",
            "postgres://db.invalid/db?sslmode=verify-full&sslrootcert=/cert.pem&host=remote.invalid",
            "http://localhost/db",
            "postgres:///db",
        ] {
            assert!(!allowed(&Url::parse(url).unwrap()));
        }
    }
}
