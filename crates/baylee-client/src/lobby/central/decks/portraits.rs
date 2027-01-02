//! Central heads intentionally omit private card rows. Keep this derived
//! view beside the builder's recovery file, sealed independently per account.
//! Previous clients can still open the same remote library unchanged.
use super::{Clerk, DeckDraft, DeckSummary, Error, Handle, LobbyState, Uuid};
use crate::files::Shelf;
use baylee_client_core::lobby::{DeckSummary as Row, Screen, shelf::portrait::Portrait};
use baylee_seal::{RestKind, at_rest_open, at_rest_seal};
use bevy::prelude::{DetectChanges, ResMut};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::mpsc::{self, Receiver, TryRecvError},
};
use zeroize::Zeroizing;

const LIMIT: usize = 8 * 1024 * 1024;
type Entries = BTreeMap<Uuid, (u64, Portrait)>;

struct Cache {
    key: Zeroizing<[u8; 32]>,
    file: String,
}

impl Cache {
    async fn for_account(account: &mut Clerk) -> Option<Self> {
        let scope = Sha256::digest(b"baylee/local-deck-portraits/v1").into();
        let key = account.local_vault_key(scope).await.ok()?;
        Some(Self::new(key))
    }

    fn new(key: Zeroizing<[u8; 32]>) -> Self {
        let name = Sha256::new()
            .chain_update(b"baylee/local-deck-portraits/name/v1")
            .chain_update(key.as_slice())
            .finalize();
        let name = baylee_client_core::social::sealing::hex(&name);
        Self {
            key,
            file: format!("deck-portraits-{name}.sealed"),
        }
    }

    fn open(&self, bytes: &[u8]) -> Option<Entries> {
        let plain = at_rest_open(&self.key, RestKind::State, &self.file, bytes).ok()?;
        let (revision, entries): (&str, Entries) = serde_json::from_slice(&plain).ok()?;
        (revision == Portrait::revision()).then_some(entries)
    }

    fn seal(&self, entries: &Entries) -> Option<Vec<u8>> {
        let plain = Zeroizing::new(serde_json::to_vec(&(Portrait::revision(), entries)).ok()?);
        let bytes = at_rest_seal(
            &self.key,
            RestKind::State,
            &self.file,
            &plain,
            &mut crate::social::OsEntropy,
        )
        .ok()?;
        (bytes.len() <= LIMIT).then_some(bytes)
    }

    async fn read(&self) -> Option<Entries> {
        self.open(&Shelf::of_settings()?.read(&self.file, LIMIT).await?)
    }

    async fn write(&self, entries: &Entries) {
        if let Some(shelf) = Shelf::of_settings()
            && let Some(bytes) = self.seal(entries)
        {
            let _ = shelf.write(&self.file, &bytes).await;
        }
    }
}

pub(in crate::lobby) fn from_draft(draft: &DeckDraft) -> Portrait {
    Portrait::of(
        &draft.format,
        &draft.cards,
        &draft.sideboard,
        &draft.commanders,
    )
}

/// A lost cache is an extra read. It must never turn a committed edit into
/// a failed save or modify the user's actual deck.
pub(super) async fn remember(account: &mut Clerk, id: Uuid, revision: u64, portrait: Portrait) {
    let Some(cache) = Cache::for_account(account).await else {
        return;
    };
    let mut entries = cache.read().await.unwrap_or_default();
    entries.insert(id, (revision, portrait));
    cache.write(&entries).await;
}

/// Sleeves and mats advance the head without changing a single card. Never
/// promote an older analysis over an intervening edit on another device.
pub(in crate::lobby) async fn appearance_saved(
    account: &mut Clerk,
    id: Uuid,
    before: u64,
    after: u64,
) {
    let Some(cache) = Cache::for_account(account).await else {
        return;
    };
    if let Some(mut entries) = cache.read().await
        && let Some((revision, _)) = entries.get_mut(&id)
        && *revision == before
    {
        *revision = after;
        cache.write(&entries).await;
    }
}

pub(in crate::lobby) async fn summaries(account: &mut Clerk, decks: Vec<DeckSummary>) -> Vec<Row> {
    let cache = Cache::for_account(account).await;
    let mut entries = match &cache {
        Some(cache) => cache.read().await.unwrap_or_default(),
        None => Entries::new(),
    };
    let before = entries.len();
    let heads: BTreeMap<_, _> = decks.iter().map(|d| (d.id, d.revision)).collect();
    entries.retain(|id, (revision, _)| heads.get(id) == Some(revision));
    if entries.len() != before
        && let Some(cache) = cache
    {
        cache.write(&entries).await;
    }
    decks
        .into_iter()
        .map(|deck| {
            let hit = entries.remove(&deck.id);
            let mut row = super::summary(deck);
            if let Some((_, portrait)) = hit {
                portrait.apply(&mut row);
            }
            row
        })
        .collect()
}

struct Pending {
    id: Uuid,
    revision: u64,
    result: Receiver<Result<Portrait, Error>>,
}

/// Limit cold-library restoration to one job at a time behind normal
/// account operations. Never stall list retrieval on individual deck logs.
#[derive(Default)]
pub(in crate::lobby) struct Backfill {
    epoch: u64,
    pending: Option<Pending>,
    failed: BTreeSet<(Uuid, u64)>,
    idle: bool,
}

impl Backfill {
    /// Whether this deck was tried as it is now and could not be read.
    pub(in crate::lobby) fn gave_up(&self, handle: &Handle, row: &Row) -> bool {
        super::id(&row.id).is_ok_and(|id| {
            let revision = handle.listed_deck_revision(id);
            revision.is_ok_and(|revision| self.failed.contains(&(id, revision)))
        })
    }

    pub(in crate::lobby) fn poll(&mut self, state: &mut ResMut<LobbyState>) {
        if self.idle && !state.is_changed() {
            return;
        }
        let Some(handle) = state.central_handle() else {
            if self.epoch != 0 {
                *self = Self::default();
            }
            return;
        };
        if handle.library_epoch() != self.epoch {
            *self = Self {
                epoch: handle.library_epoch(),
                ..Self::default()
            };
        }
        if let Some(pending) = &self.pending {
            let revision = handle.listed_deck_revision(pending.id);
            match pending.result.try_recv() {
                Err(TryRecvError::Empty) => return,
                Ok(Ok(portrait)) if revision == Ok(pending.revision) => {
                    state
                        .lobby
                        .finish_portrait(&pending.id.to_string(), portrait);
                }
                Ok(Err(_)) | Err(TryRecvError::Disconnected) => {
                    self.failed.insert((pending.id, pending.revision));
                }
                Ok(Ok(_)) => {}
            }
            self.pending = None;
        }
        self.idle = true;
        if !matches!(state.lobby.screen(), Screen::Table) {
            return;
        }
        for row in state.lobby.decks().iter().filter(|row| row.style.is_none()) {
            let Ok(id) = super::id(&row.id) else { continue };
            let Ok(revision) = handle.listed_deck_revision(id) else {
                continue;
            };
            if !self.failed.contains(&(id, revision)) {
                self.idle = false;
                self.pending = Self::submit(&handle, id, revision);
                return;
            }
        }
    }

    fn submit(handle: &Handle, id: Uuid, revision: u64) -> Option<Pending> {
        let (send, result) = mpsc::sync_channel(1);
        let listed = handle.listed.clone();
        handle
            .submit(async move |account| {
                let ready = match account.load_deck(id).await {
                    Ok(snapshot) if snapshot.revision != revision => Err(Error::Conflict),
                    Ok(snapshot) => {
                        let portrait = from_draft(&snapshot.draft);
                        remember(account, id, revision, portrait.clone()).await;
                        listed.learn(id, revision, super::RatedCards::of_draft(&snapshot.draft));
                        Ok(portrait)
                    }
                    Err(error) => Err(error),
                };
                let _ = send.send(ready);
            })
            .then_some(Pending {
                id,
                revision,
                result,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Cache, Entries, Portrait, Uuid, Zeroizing};

    #[test]
    fn private_portraits_are_unreadable_under_another_account_or_after_corruption() {
        let cache = Cache::new(Zeroizing::new([2; 32]));
        let other = Cache::new(Zeroizing::new([3; 32]));
        let deck = Portrait::of("standard", &["2 Grizzly Bears".to_owned()], &[], &[]);
        let entries = Entries::from([(Uuid::now_v7(), (1, deck))]);
        let mut bytes = cache.seal(&entries).unwrap();
        assert_eq!(cache.open(&bytes).unwrap(), entries);
        assert!(other.open(&bytes).is_none());
        bytes[0] ^= 1;
        assert!(cache.open(&bytes).is_none());
    }
}
