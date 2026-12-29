//! The gateway keeps its own card table: it fills an empty one and refreshes
//! it once a day, behind the running games (`baylee_catalog::keep`).
//!
//! On by default and without a setting, because an operator who only starts a
//! gateway would otherwise never learn that decks cannot be checked on it.
//! `BAYLEE_CATALOG_UPDATES=off` stops it. A table that a timer refreshes with
//! `baylee-catalog` is left alone. Nothing has to be restarted afterwards,
//! whoever filled the table: every reader follows the catalog's stamp.

use crate::Shared;
use baylee_catalog::ingest::Source;
use baylee_catalog::keep::{self, Kept, Stand};
use std::sync::LazyLock;
use std::time::Duration;
use tokio::time::{MissedTickBehavior, interval, sleep};

/// How long a gateway serves before it looks at the table. A restart loop
/// asks nobody all the same: a failed attempt is noted in the database.
const SETTLING: Duration = Duration::from_secs(5);

/// Whether this gateway keeps the table: `BAYLEE_CATALOG_UPDATES`.
static ON: LazyLock<bool> = LazyLock::new(|| {
    !std::env::var("BAYLEE_CATALOG_UPDATES")
        .is_ok_and(|word| word.trim().eq_ignore_ascii_case("off"))
});

/// Says how the table stands and keeps it from then on. Returns at once.
pub(crate) fn start(state: &Shared) {
    let Some(catalog) = state.catalog.clone() else {
        tracing::warn!(
            "the card table cannot be used: decks are not checked, card texts cannot be searched \
             and no ranked game is hosted here"
        );
        return;
    };
    let source = std::env::var("BAYLEE_CATALOG_SOURCE")
        .ok()
        .filter(|origin| !origin.trim().is_empty())
        .map_or_else(Source::default, |origin| Source::at(origin.trim()));
    tokio::spawn(async move {
        match keep::stand(&catalog).await {
            Ok(stand) => say(&stand),
            Err(e) => tracing::warn!("the card table cannot be read: {e:#}"),
        }
        if !*ON {
            tracing::info!(
                "the card table is not kept by this gateway (BAYLEE_CATALOG_UPDATES=off)"
            );
            return;
        }
        sleep(SETTLING).await;
        let mut clock = interval(keep::TICK);
        clock.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            clock.tick().await;
            match keep::keep(&catalog, &source).await {
                Ok(Kept::Fresh | Kept::Elsewhere) => {}
                Ok(done) => {
                    tracing::info!(?done, "the card table was read");
                    if let Ok(stand) = keep::stand(&catalog).await {
                        say(&stand);
                    }
                }
                Err(e) => tracing::warn!("the card table was not read, and is tried again: {e:#}"),
            }
        }
    });
}

fn say(stand: &Stand) {
    let hours = stand.age.map(|age| age / 3600);
    if stand.empty() {
        tracing::warn!(
            "the card table is empty: decks cannot be checked, card texts cannot be searched and \
             no ranked game is hosted here. {}",
            if *ON {
                "This gateway is filling it now, in the background"
            } else {
                "Fill it with `baylee-catalog ingest --english-only`, or leave \
                 BAYLEE_CATALOG_UPDATES unset"
            }
        );
    } else {
        tracing::info!(
            cards = stand.cards,
            age_hours = hours,
            "the card table is filled"
        );
    }
    if let Some(why) = &stand.refused {
        tracing::warn!("the last card feed changed no verdict: {why}");
    }
}

/// How the card table stands, for whoever runs the gateway.
/// @openapi
#[derive(serde::Serialize)]
pub(crate) struct ConsoleCardTable {
    /// @description Cards it has verdicts on. `0`: the table is empty, and
    /// decks are not checked and no ranked game is hosted here.
    cards: i64,
    /// @description Seconds since a feed was last read, `null` before the
    /// first.
    age_secs: Option<i64>,
    /// @description Whether the gateway keeps the table by itself
    /// (`BAYLEE_CATALOG_UPDATES`).
    kept: bool,
    /// @description What went wrong with the last attempt, `null` after one
    /// that went well.
    trouble: Option<String>,
    /// @description Seconds until the next attempt, `null` where none failed.
    retry_secs: Option<i64>,
}

impl ConsoleCardTable {
    /// It has no verdict on any card.
    pub(crate) const fn empty(&self) -> bool {
        self.cards == 0
    }

    /// How long ago a feed was last read, in seconds.
    pub(crate) fn age(&self) -> Option<u64> {
        u64::try_from(self.age_secs?).ok()
    }

    /// The gateway keeps it by itself.
    pub(crate) const fn kept(&self) -> bool {
        self.kept
    }
}

/// `null` where it cannot be read; the console's other numbers do not wait.
pub(crate) async fn console(state: &Shared) -> Option<ConsoleCardTable> {
    let stand = keep::stand(state.catalog.as_ref()?)
        .await
        .inspect_err(|e| tracing::warn!("the card table cannot be read: {e:#}"))
        .ok()?;
    Some(ConsoleCardTable {
        cards: stand.cards,
        age_secs: stand.age,
        kept: *ON,
        trouble: stand.trouble.or(stand.refused),
        retry_secs: stand.waits,
    })
}
