//! A page's way to what a table wears. Its one thread may not wait, so a worker asks:
//! the account's for what Baylee Central holds, and for an ordinary table the one that
//! is never told who comes, with the seat's own token. What came is kept in memory
//! alone, for this sign-in.
use super::{Answer, HomeSeat, Reply, Slot, central};
use crate::net::SeatTicket;
use baylee_account::{
    ArtPages, Error, NextPage, TablePage, Taken,
    advent::{self, AssetMeta, AssetScope, SeatLooks},
};
use bevy::prelude::*;
use cache::Cache;
use std::sync::atomic::{AtomicBool, Ordering};
use uuid::Uuid;
use zeroize::Zeroizing;

pub(in crate::lobby) mod cache {
    use baylee_account::advent::Digest;
    use std::{
        collections::VecDeque,
        sync::{Arc, Mutex, PoisonError},
    };

    /// How much is kept, in bytes: the pictures of about two tables.
    const MOST: usize = 24 * 1024 * 1024;

    struct Kept {
        origin: Option<String>,
        digest: Digest,
        bytes: Arc<[u8]>,
    }

    /// Encoded pictures by who sent them. To offer one is to say that it is here, and
    /// no gateway learns what Central or another gateway showed. It remembers content,
    /// never permission to see it.
    #[derive(Clone, Default)]
    pub(in crate::lobby) struct Cache(Arc<Mutex<VecDeque<Kept>>>);

    impl Cache {
        pub(super) fn copy(&self, origin: Option<&str>, digest: &Digest) -> Option<Arc<[u8]>> {
            let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            kept.iter()
                .find(|one| one.origin.as_deref() == origin && one.digest == *digest)
                .map(|one| Arc::clone(&one.bytes))
        }

        pub(super) fn keep(&self, origin: Option<&str>, digest: Digest, bytes: &[u8]) {
            let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let mut all = bytes.len() + kept.iter().map(|one| one.bytes.len()).sum::<usize>();
            while all > MOST
                && let Some(oldest) = kept.pop_front()
            {
                all -= oldest.bytes.len();
            }
            if bytes.len() <= MOST {
                kept.push_back(Kept {
                    origin: origin.map(ToOwned::to_owned),
                    digest,
                    bytes: bytes.into(),
                });
            }
        }
    }
}

/// The seat of whoever plays there. Nobody administers from a page.
#[derive(Clone)]
pub(super) struct Pass(Zeroizing<String>);

impl Pass {
    #[allow(clippy::unnecessary_wraps)] // elsewhere the gateway's address may be none
    pub(super) fn seat(ticket: &SeatTicket) -> Option<Self> {
        Some(Self(Zeroizing::new(ticket.seat_token.clone())))
    }

    pub(super) fn is_seat(&self, bearer: &str) -> bool {
        self.0.as_str() == bearer
    }

    #[allow(clippy::unused_self)] // elsewhere an administrator may follow the game
    pub(super) const fn follows(&self) -> bool {
        false
    }
}

impl HomeSeat {
    pub(in crate::lobby) const fn follow(_: &mut Commands, _: &SeatTicket, _: u64) {}
}

pub(super) const fn leave(_: &mut Commands) {}

/// Puts `meta` together from the pages that `ask` brings, or takes the copy at hand
/// once whoever has it says that it may be shown.
async fn transfer(
    cache: &Cache,
    origin: Option<&str>,
    meta: &AssetMeta,
    active: impl Fn() -> bool,
    ask: impl AsyncFn(NextPage) -> Result<advent::Response, Error>,
) -> Result<Vec<u8>, Error> {
    let still = || active().then_some(()).ok_or(Error::Conflict);
    let copy = cache.copy(origin, &meta.digest);
    let mut pages = ArtPages::new(meta, copy.as_ref().map(|_| meta.digest))?;
    loop {
        still()?;
        let answer = ask(pages.next()?).await?;
        still()?;
        match pages.take(answer)? {
            Taken::Part => {}
            Taken::Unchanged => return copy.map(|bytes| bytes.to_vec()).ok_or(Error::Rejected),
            Taken::Whole(bytes) => {
                cache.keep(origin, meta.digest, &bytes);
                return Ok(bytes);
            }
        }
    }
}

/// What the account owns, may see of the calendar, or sees at a ranked table. Each
/// page of it is a job of its own, so that the game's jobs come between.
pub(in crate::lobby) async fn load_asset(
    account: &central::Handle,
    scope: AssetScope,
    meta: &AssetMeta,
    cancelled: &AtomicBool,
) -> Result<(AssetMeta, Vec<u8>), Error> {
    crate::media::refreshed().await;
    // Central releases the calendar's picture for a limited time only.
    let cache = match scope {
        AssetScope::Owned { .. } | AssetScope::Equipped { .. } => account.cosmetics.clone(),
        AssetScope::Calendar { .. } => Cache::default(),
    };
    let active = || !cancelled.load(Ordering::Acquire) && account.is_active();
    let bytes = transfer(&cache, None, meta, active, async |next: NextPage| {
        let request = advent::Request::Asset {
            scope,
            offset: next.offset,
            cached: next.cached,
        };
        account.ask(async move |a| a.advent(request).await).await
    })
    .await?;
    Ok((*meta, bytes))
}

/// What the seats of `game` wear.
pub(super) async fn looks(pass: &Pass, origin: &str, game: Uuid) -> Result<[SeatLooks; 8], Error> {
    let errands = central::errands()?;
    errands
        .table_looks(origin.into(), game, pass.0.clone())
        .await
}

/// What one of them wears.
pub(super) async fn home_art(
    pass: &Pass,
    origin: &str,
    cache: &Cache,
    game: Uuid,
    slot @ (seat, kind, asset): Slot,
    active: &AtomicBool,
) -> Answer {
    crate::media::refreshed().await;
    if !crate::media::approved(&asset.digest) {
        // The other seats keep what they wear.
        return Ok(Reply::Unapproved(Box::new(slot)));
    }
    let errands = central::errands()?;
    let first = TablePage::new((seat, kind));
    let active = || active.load(Ordering::Acquire);
    let bytes = transfer(cache, Some(origin), &asset, active, async |next| {
        errands
            .table_art(origin.into(), game, pass.0.clone(), first.at(next))
            .await
    })
    .await?;
    Ok(Reply::File {
        selection: Box::new((slot, asset)),
        bytes,
    })
}
