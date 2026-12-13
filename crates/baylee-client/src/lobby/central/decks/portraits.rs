//! Central heads intentionally omit private card rows. Keep this derived
//! view beside the builder's recovery file, sealed independently per account.
//! Previous clients can still open the same remote library unchanged.
use super::{Account, DeckDraft, DeckSummary, Handle, LobbyState, Uuid};
use baylee_client_core::lobby::{DeckSummary as Row, Screen, shelf::portrait::Portrait};
use baylee_seal::{RestKind, at_rest_open, at_rest_seal};
use bevy::prelude::{DetectChanges, ResMut};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    sync::{Arc, Mutex},
};
use zeroize::Zeroizing;

const LIMIT: u64 = 8 * 1024 * 1024;
type Entries = BTreeMap<Uuid, (u64, Portrait)>;

struct Cache {
    key: Zeroizing<[u8; 32]>,
    file: String,
}

impl Cache {
    fn for_account(account: &Account) -> Option<Self> {
        let scope = Sha256::digest(b"baylee/local-deck-portraits/v1").into();
        let key = account.local_vault_key(&scope).ok()?;
        Some(Self::new(key))
    }

    fn new(key: Zeroizing<[u8; 32]>) -> Self {
        let name = Sha256::new()
            .chain_update(b"baylee/local-deck-portraits/name/v1")
            .chain_update(key.as_slice())
            .finalize();
        Self {
            key,
            file: format!("deck-portraits-{name:x}.sealed"),
        }
    }

    fn open(&self, bytes: &[u8]) -> Option<Entries> {
        let plain = at_rest_open(&self.key, RestKind::State, &self.file, bytes).ok()?;
        serde_json::from_slice(&plain).ok()
    }

    fn seal(&self, entries: &Entries) -> Option<Vec<u8>> {
        let plain = Zeroizing::new(serde_json::to_vec(entries).ok()?);
        let bytes = at_rest_seal(
            &self.key,
            RestKind::State,
            &self.file,
            &plain,
            &mut crate::social::OsEntropy,
        )
        .ok()?;
        (bytes.len() as u64 <= LIMIT).then_some(bytes)
    }

    fn read(&self) -> Option<Entries> {
        let path = crate::settings::store::path(&self.file)?;
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .ok()?
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() as u64 > LIMIT {
            return None;
        }
        self.open(&bytes)
    }

    fn write(&self, entries: &Entries) {
        if let Some(path) = crate::settings::store::path(&self.file)
            && let Some(bytes) = self.seal(entries)
        {
            let _ = crate::settings::store::write_at_checked(&path, bytes);
        }
    }
}

pub(super) fn from_draft(draft: &DeckDraft) -> Portrait {
    Portrait::of(
        &draft.format,
        &draft.cards,
        &draft.sideboard,
        &draft.commanders,
    )
}

/// A lost cache is an extra read. It must never turn a committed edit into
/// a failed save or modify the user's actual deck.
pub(super) fn remember(account: &Account, id: Uuid, revision: u64, portrait: Portrait) {
    let Some(cache) = Cache::for_account(account) else {
        return;
    };
    let mut entries = cache.read().unwrap_or_default();
    entries.insert(id, (revision, portrait));
    cache.write(&entries);
}

pub(in crate::lobby) fn summaries(account: &Account, decks: Vec<DeckSummary>) -> Vec<Row> {
    let cache = Cache::for_account(account);
    let mut entries = cache.as_ref().and_then(Cache::read).unwrap_or_default();
    let before = entries.len();
    let heads: BTreeMap<_, _> = decks.iter().map(|d| (d.id, d.revision)).collect();
    entries.retain(|id, (revision, _)| heads.get(id) == Some(revision));
    if entries.len() != before
        && let Some(cache) = cache
    {
        cache.write(&entries);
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
    result: Arc<Mutex<Option<Option<Portrait>>>>,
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
        if let Some(pending) = self.pending.take() {
            let revision = handle.listed_deck_revision(pending.id);
            let done = pending
                .result
                .try_lock()
                .ok()
                .and_then(|mut slot| slot.take());
            match done {
                None => {
                    self.pending = Some(pending);
                    return;
                }
                Some(Some(portrait)) if revision == Ok(pending.revision) => {
                    state
                        .lobby
                        .finish_portrait(&pending.id.to_string(), portrait);
                }
                Some(None) => {
                    self.failed.insert((pending.id, pending.revision));
                }
                Some(Some(_)) => {}
            }
        }
        self.idle = true;
        if !matches!(state.lobby.screen(), Screen::Table) {
            return;
        }
        for row in state.lobby.decks().iter().filter(|row| row.style.is_none()) {
            let Ok(id) = super::id(&row.id) else { continue };
            let Ok(revision) = handle.listed_deck_revision(id) else {
                self.idle = false;
                return;
            };
            if !self.failed.contains(&(id, revision)) {
                self.idle = false;
                self.pending = Self::submit(&handle, id, revision);
                return;
            }
        }
    }

    fn submit(handle: &Handle, id: Uuid, revision: u64) -> Option<Pending> {
        let result = Arc::new(Mutex::new(None));
        let slot = Arc::clone(&result);
        handle
            .submit(move |account| {
                let ready = account
                    .load_deck(id)
                    .ok()
                    .filter(|snapshot| snapshot.revision == revision)
                    .map(|snapshot| from_draft(&snapshot.draft));
                if let Some(portrait) = &ready {
                    remember(account, id, revision, portrait.clone());
                }
                if let Ok(mut guard) = slot.lock() {
                    *guard = Some(ready);
                }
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
