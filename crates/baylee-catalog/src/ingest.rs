//! Filling the catalog: the bulk feed for everything, the API for stragglers.
//!
//! # Why bulk and not the API
//!
//! Scryfall's rate limit is ten requests a second (`docs/legal/images.md`
//! §3), and there are hundreds of thousands of printings. Walking them
//! through the API would take most of a day and would be rude; the bulk feed
//! exists precisely so nobody does that. The API is kept for the one case
//! bulk cannot serve — a card a client asks for that the catalog has never
//! seen, usually because the bulk snapshot predates the set.

use crate::scryfall::{BulkEntry, BulkList, Card};
use crate::{Catalog, scryfall};
use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use std::io::{BufRead, BufReader};
use std::time::Duration;

/// User agent sent to Scryfall. Their terms ask for an identifying agent.
const USER_AGENT: &str = concat!("baylee/", env!("CARGO_PKG_VERSION"));

/// How many printings are handed to one [`Catalog::upsert`].
///
/// Only a round-trip size: the upsert splits its own statements at Postgres'
/// bind-parameter cap, however many faces the batch's cards have.
const BATCH: usize = 400;

/// Keys of `catalog_meta`: the feed the last [`refresh`] read, and whether the
/// printings it stored still have to reach the search.
const FEED_KEY: &str = "refresh_feed";
const PROJECTION_KEY: &str = "refresh_projection";

/// How long a download may take to connect, to begin to answer, and in all. A
/// feed that has stalled fails and is asked for again, rather than holding the
/// import lock for ever.
const CONNECT: Duration = Duration::from_secs(30);
const ANSWER: Duration = Duration::from_secs(60);
const WHOLE: Duration = Duration::from_hours(3);

/// Where the bulk files are listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    api: String,
}

impl Default for Source {
    fn default() -> Self {
        Self {
            api: scryfall::API.to_owned(),
        }
    }
}

impl Source {
    /// A server that lists bulk files as Scryfall does (`/bulk-data`): a
    /// mirror, or a test's own.
    #[must_use]
    pub fn at(api: &str) -> Self {
        Self {
            api: api.trim_end_matches('/').to_owned(),
        }
    }
}

/// Which bulk feed to ingest.
///
/// Every language is the **default** here and English-only is the opt-out,
/// which is the opposite of how Scryfall names its two feeds. A card's
/// printed text is the one thing a player reads in their own language, and a
/// catalog that has to be re-ingested before it can say so is a catalog that
/// is wrong for everyone who did not read the flag.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Feed {
    /// Every card in every language Magic is printed in. ~392 MB compressed,
    /// 542 142 printings in 19 languages, about three minutes, 593 MB in
    /// Postgres.
    #[default]
    AllLanguages,
    /// Every card in English (or its printed language when it has no English
    /// printing). ~78 MB compressed and about 118 000 printings — a fifth of
    /// the rows, for an install that is only ever going to be read in
    /// English.
    English,
}

impl Feed {
    /// The `type` field Scryfall lists this feed under.
    #[must_use]
    pub const fn scryfall_type(self) -> &'static str {
        match self {
            Self::AllLanguages => "all_cards",
            Self::English => "default_cards",
        }
    }
}

/// Downloads a bulk feed and upserts every card in it.
///
/// The feed is streamed and decompressed on the fly: at 392 MB compressed and
/// several gigabytes decoded, holding it in memory is not an option, and
/// Scryfall serves it as JSONL so each line is one complete card.
///
/// # Errors
/// When Scryfall is unreachable, the feed is malformed, or the database
/// rejects a batch.
pub async fn bulk(catalog: &Catalog, feed: Feed, accept: bool) -> Result<usize> {
    bulk_at(catalog, &Source::default(), feed, accept).await
}

/// [`bulk`] from another list of bulk files.
///
/// # Errors
/// As [`bulk`].
pub async fn bulk_at(
    catalog: &Catalog,
    source: &Source,
    feed: Feed,
    accept: bool,
) -> Result<usize> {
    let url = listed(source, feed).await?.jsonl_download_uri;
    tracing::info!(%url, "downloading bulk feed");
    import(catalog, move || download(&url), accept).await
}

/// Upserts every card in the JSONL feed `open` answers, then rebuilds what
/// is derived from them: [`bulk`] once it knows where to download from.
///
/// `open` runs on a thread of its own, because a download blocks. The
/// formats' verdicts are taken as a whole at the end; a feed whose verdicts
/// are not plausible leaves the old ones ([`Catalog::verdicts_state`] says so).
///
/// # Errors
/// When `open` fails, the feed cannot be read, or the database rejects a
/// batch.
pub async fn from_feed<R: BufRead>(
    catalog: &Catalog,
    open: impl FnOnce() -> Result<R> + Send + 'static,
) -> Result<usize> {
    import(catalog, open, false).await
}

/// [`from_feed`], where `accept` takes verdicts that are not plausible: for a
/// person who looked at them.
///
/// # Errors
/// As [`from_feed`].
pub async fn import<R: BufRead>(
    catalog: &Catalog,
    open: impl FnOnce() -> Result<R> + Send + 'static,
    accept: bool,
) -> Result<usize> {
    // A gateway caches card text until this moves (`Catalog::data_version`).
    // Moved before the first write as well as after the last, so an ingest
    // that dies halfway leaves no cache holding the text from before it.
    crate::upgrade::invalidate(catalog).await?;
    catalog.bump_data_version().await?;
    let (mut batches, reader) = read_ahead(open);
    let staged = catalog.begin_verdicts().await?;
    let mut stored = 0usize;
    while let Some(batch) = batches.recv().await {
        let cards: Vec<&Card> = batch.iter().collect();
        catalog.upsert_printings(&cards).await?;
        catalog.stage_verdicts(&staged, &cards).await?;
        stored += cards.len();
        if stored % 20_000 < BATCH {
            tracing::info!(stored, "ingesting");
        }
    }
    reader
        .join()
        .map_err(|_| anyhow::anyhow!("bulk reader thread panicked"))??;
    // A feed that said nothing says nothing about a format either.
    if stored > 0 {
        settle(catalog, &staged, accept).await?;
    }
    catalog.analyze().await?;
    // Once, at the end. One row of the projection is a `GROUP BY` over every
    // printing of one card in every language, so a batch of four hundred
    // cannot say which rows it changed without reading the rest back anyway.
    catalog.project().await?;
    catalog.bump_data_version().await?;
    if stored > 0 {
        crate::upgrade::stamp_if_complete(catalog).await?;
    }
    tracing::info!(stored, "ingest complete");
    Ok(stored)
}

/// What a [`refresh`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refreshed {
    /// The feed is the one read last.
    Unchanged,
    /// It was read: how many printings it names and how many of them were
    /// new here.
    Read {
        /// Printings in the feed.
        seen: usize,
        /// Of those, the ones this catalog did not have.
        new: usize,
    },
}

/// The daily light update: every card's verdicts, and the printings this
/// catalog does not have yet, out of the English feed. What is stored of a
/// known printing stays; a corrected text or another language still comes
/// with [`bulk`]. It downloads nothing where the feed is the one read last.
///
/// # Errors
/// As [`bulk`].
pub async fn refresh(catalog: &Catalog, accept: bool) -> Result<Refreshed> {
    refresh_at(catalog, &Source::default(), accept).await
}

/// [`refresh`] from another list of bulk files.
///
/// # Errors
/// As [`bulk`].
pub async fn refresh_at(catalog: &Catalog, source: &Source, accept: bool) -> Result<Refreshed> {
    let entry = listed(source, Feed::English).await?;
    let made = Some(entry.updated_at).filter(|made| !made.is_empty());
    if made.is_some() && catalog.meta(FEED_KEY).await? == made {
        catalog.verdicts_unchanged().await?;
        catalog.bump_data_version().await?;
        return Ok(Refreshed::Unchanged);
    }
    let url = entry.jsonl_download_uri;
    let done = refresh_from(catalog, move || download(&url), accept).await?;
    if let Some(made) = made
        && catalog.verdicts_state().await?.refused.is_none()
    {
        catalog.put_meta(FEED_KEY, &made).await?;
    }
    Ok(done)
}

/// [`refresh`] over a feed in hand.
///
/// # Errors
/// As [`from_feed`].
pub async fn refresh_from<R: BufRead>(
    catalog: &Catalog,
    open: impl FnOnce() -> Result<R> + Send + 'static,
    accept: bool,
) -> Result<Refreshed> {
    let (mut batches, reader) = read_ahead(open);
    let staged = catalog.begin_verdicts().await?;
    let (mut seen, mut new) = (0usize, 0usize);
    while let Some(batch) = batches.recv().await {
        let cards: Vec<&Card> = batch.iter().collect();
        catalog.stage_verdicts(&staged, &cards).await?;
        let known = catalog.known_printings(&cards).await?;
        let fresh: Vec<&Card> = cards
            .iter()
            .copied()
            .filter(|card| !known.contains(&card.id))
            .collect();
        if !fresh.is_empty() {
            // First, so a run that dies before the projection leaves word
            // that one is due: the next run finds these printings known.
            if new == 0 {
                catalog.put_meta(PROJECTION_KEY, "due").await?;
            }
            catalog.upsert_printings(&fresh).await?;
        }
        seen += cards.len();
        new += fresh.len();
    }
    reader
        .join()
        .map_err(|_| anyhow::anyhow!("bulk reader thread panicked"))??;
    if seen > 0 {
        settle(catalog, &staged, accept).await?;
    }
    if catalog.meta(PROJECTION_KEY).await?.as_deref() == Some("due") {
        catalog.analyze().await?;
        catalog.project().await?;
        catalog.put_meta(PROJECTION_KEY, "done").await?;
    }
    catalog.bump_data_version().await?;
    tracing::info!(seen, new, "refresh complete");
    Ok(Refreshed::Read { seen, new })
}

async fn settle(catalog: &Catalog, staged: &crate::verdicts::Staged, accept: bool) -> Result<()> {
    match catalog.settle_verdicts(staged, accept).await? {
        Ok(changes) => tracing::info!(changes, "the formats' verdicts are the feed's"),
        Err(why) => tracing::warn!("the formats' verdicts stay as they were: {why}"),
    }
    Ok(())
}

/// Reads a feed on a thread of its own, some batches ahead.
///
/// The download is blocking (ureq) and the database is async, so the two run
/// as producer and consumer: parsing never waits for a round trip and the
/// upserts never wait for the network.
fn read_ahead<R: BufRead>(
    open: impl FnOnce() -> Result<R> + Send + 'static,
) -> (
    tokio::sync::mpsc::Receiver<Vec<Card>>,
    std::thread::JoinHandle<Result<()>>,
) {
    let (tx, rx) = tokio::sync::mpsc::channel::<Vec<Card>>(4);
    let reader = std::thread::spawn(move || -> Result<()> {
        let feed = open()?;
        let mut batch = Vec::with_capacity(BATCH);
        for line in feed.lines() {
            let line = line.context("reading the bulk feed")?;
            let line = line.trim().trim_end_matches(',');
            // The feed is JSONL, but the first and last lines of the older
            // JSON form are brackets; skipping them costs nothing and makes
            // the ingest tolerant of either shape.
            if line.is_empty() || line == "[" || line == "]" {
                continue;
            }
            match serde_json::from_str::<Card>(line) {
                Ok(card) if card.is_storable() => batch.push(card),
                // A record this build cannot model is not worth failing the
                // whole ingest for — the next snapshot usually fixes it.
                Ok(_) => {}
                Err(err) => tracing::debug!(%err, "skipping unparseable record"),
            }
            if batch.len() >= BATCH && tx.blocking_send(std::mem::take(&mut batch)).is_err() {
                return Ok(());
            }
            if batch.capacity() < BATCH {
                batch.reserve(BATCH);
            }
        }
        if !batch.is_empty() {
            let _ = tx.blocking_send(batch);
        }
        Ok(())
    });
    (rx, reader)
}

/// The feed at `url`, unpacked as it comes.
fn download(url: &str) -> Result<BufReader<GzDecoder<ureq::BodyReader<'static>>>> {
    let response = agent()
        .get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .context("downloading the bulk feed")?;
    Ok(BufReader::new(GzDecoder::new(
        response.into_body().into_reader(),
    )))
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(CONNECT))
        .timeout_recv_response(Some(ANSWER))
        .timeout_recv_body(Some(WHOLE))
        .build()
        .into()
}

/// [`bulk_entry`], off the async threads: it waits for an answer.
async fn listed(source: &Source, feed: Feed) -> Result<BulkEntry> {
    let source = source.clone();
    tokio::task::spawn_blocking(move || bulk_entry(&source, feed))
        .await
        .context("asking for the feed")?
}

/// Resolves a feed to its current download.
fn bulk_entry(source: &Source, feed: Feed) -> Result<BulkEntry> {
    let list: BulkList = agent()
        .get(&format!("{}/bulk-data", source.api))
        .header("User-Agent", USER_AGENT)
        .call()
        .context("listing bulk data")?
        .into_body()
        .read_json()
        .context("decoding the bulk-data list")?;
    list.data
        .into_iter()
        .find(|e| e.kind == feed.scryfall_type())
        .with_context(|| format!("Scryfall has no {} feed", feed.scryfall_type()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feeds_name_the_scryfall_types() {
        assert_eq!(Feed::English.scryfall_type(), "default_cards");
        assert_eq!(Feed::AllLanguages.scryfall_type(), "all_cards");
    }

    /// An ingest nobody configured fills the catalog in every language.
    ///
    /// It is asserted rather than left to the CLI's flag, because the
    /// default is the whole decision: `--english-only` is a choice a person
    /// makes about their own install, and the absence of a flag must never
    /// be read as "English is enough".
    #[test]
    fn an_ingest_nobody_configured_speaks_every_language() {
        assert_eq!(Feed::default(), Feed::AllLanguages);
    }
}
