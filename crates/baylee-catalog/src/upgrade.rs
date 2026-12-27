//! Deploy-time upgrades of authoritative catalog facts.
//!
//! Schema and search projection versions cannot prove that a download read
//! newly required fields. This separate stamp is written only after ingest
//! finishes and every stored printing has its rules metadata. A deployment calls
//! `baylee-catalog upgrade` explicitly; a gateway nobody deploys that way reads
//! the feed again behind its running games ([`crate::keep`]).

use crate::{Catalog, ingest, lock};
use anyhow::{Context, Result, ensure};
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use std::{future::Future, io::BufRead};

#[derive(PartialEq, Eq)]
pub(crate) enum State {
    Empty,
    Current,
    Stale,
}

/// Bump when another authoritative field needs to be read from the provider.
/// 2: a card's verdicts are merged over its printings (`rows::VERDICT_ORDER`),
/// and a catalog filled before holds whichever printing came last.
pub(crate) const INGEST_VERSION: &str = "2";
const INGEST_KEY: &str = "authoritative_ingest";

/// What a deploy-time upgrade did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No catalog was installed; populating it remains an operator choice.
    Empty,
    /// A completed ingest already supplies this build's required facts.
    Current,
    /// Downloaded and stored this many printings.
    Refreshed(usize),
}

/// Refreshes an older populated catalog once, using every language.
///
/// Intended for deployment preparation, not gateway startup. No feed is
/// requested on a current or empty catalog. An interrupted ingest invalidates its
/// completion stamp; the next explicit invocation retries it. A concurrent upgrade
/// fails promptly rather than downloading a second copy or reporting success.
///
/// # Errors
/// When another upgrade holds the lock, download or ingest fails, or the
/// provider still cannot supply all stored printings' rules facts.
pub async fn bulk(catalog: &Catalog) -> Result<Outcome> {
    run(catalog, || {
        ingest::bulk(catalog, ingest::Feed::AllLanguages, false)
    })
    .await
}

/// Applies the same upgrade policy to a supplied authoritative JSONL feed.
///
/// Like [`ingest::from_feed`], this makes the download boundary replaceable
/// without replacing the real database, upsert, projection or version checks.
/// `open` is never called for a current or empty catalog.
///
/// # Errors
/// The same failures as [`bulk`], with reader errors in place of HTTP errors.
pub async fn from_feed<R: BufRead>(
    catalog: &Catalog,
    open: impl FnOnce() -> Result<R> + Send + 'static,
) -> Result<Outcome> {
    run(catalog, || ingest::from_feed(catalog, open)).await
}

async fn run<F: Future<Output = Result<usize>>>(
    catalog: &Catalog,
    refresh: impl FnOnce() -> F,
) -> Result<Outcome> {
    let held = lock::take(catalog, false)
        .await?
        .context("catalog upgrade already running; retry later")?;
    let result = refresh_if_stale(catalog, refresh).await;
    // Awaited even on a download error, so an immediate retry can take it.
    held.release().await?;
    result
}

async fn refresh_if_stale<F: Future<Output = Result<usize>>>(
    catalog: &Catalog,
    refresh: impl FnOnce() -> F,
) -> Result<Outcome> {
    // Recheck under the lock, so a second deploy observes the first's stamp.
    let outcome = match state(catalog).await? {
        State::Empty => Outcome::Empty,
        State::Current => Outcome::Current,
        State::Stale => {
            tracing::info!("catalog authoritative facts need a full refresh");
            let stored = refresh().await?;
            ensure!(
                stored > 0,
                "catalog upgrade feed contained no usable printings"
            );
            ensure!(
                state(catalog).await? == State::Current,
                "catalog upgrade left missing rules metadata; no completion stamp was written"
            );
            Outcome::Refreshed(stored)
        }
    };
    Ok(outcome)
}

pub(crate) async fn state(catalog: &Catalog) -> Result<State> {
    let row = catalog
        .db
        .query_one_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT EXISTS (SELECT 1 FROM cards) AS populated, \
         EXISTS (SELECT 1 FROM cards WHERE rules_metadata IS NULL) AS missing, \
         (SELECT value FROM catalog_meta WHERE key = $1) AS version",
            [INGEST_KEY.into()],
        ))
        .await?
        .context("catalog ingest version returned no row")?;
    if !row.try_get::<bool>("", "populated")? {
        return Ok(State::Empty);
    }
    let version: Option<String> = row.try_get("", "version")?;
    if version.as_deref() == Some(INGEST_VERSION) && !row.try_get::<bool>("", "missing")? {
        Ok(State::Current)
    } else {
        Ok(State::Stale)
    }
}

/// A completed feed may still leave older rows it did not contain. Never
/// declare those facts known, including after an English-only refresh of a
/// multilingual database. Only fully covered ingests earn this stamp.
pub(crate) async fn stamp_if_complete(catalog: &Catalog) -> Result<()> {
    catalog
        .db
        .execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "INSERT INTO catalog_meta (key, value) \
         SELECT $1, $2 WHERE EXISTS (SELECT 1 FROM cards) \
         AND NOT EXISTS (SELECT 1 FROM cards WHERE rules_metadata IS NULL) \
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
            [INGEST_KEY.into(), INGEST_VERSION.into()],
        ))
        .await
        .context("stamping the authoritative ingest version")?;
    Ok(())
}

/// Invalidate before a feed can change even one printing. A failed feed must
/// not inherit the successful completion stamp of the preceding ingest.
pub(crate) async fn invalidate(catalog: &Catalog) -> Result<()> {
    catalog
        .db
        .execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "DELETE FROM catalog_meta WHERE key = $1",
            [INGEST_KEY.into()],
        ))
        .await
        .context("invalidating the authoritative ingest version")?;
    Ok(())
}
