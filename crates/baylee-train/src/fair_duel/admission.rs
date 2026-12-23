//! Resolve the physical copies once for both the schedule and eventual host.
//! Offline checks are conditional on the supplied, independently vetted snapshot.
use super::{Block, Format, Plan, Table, register};
use anyhow::{Result, ensure};
use baylee_cards::{decks::LoadedDeck, ranked};
use baylee_seat::deckbuild::facts::{self, Facts};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[cfg(feature = "onnx")]
mod deal;
#[cfg(feature = "onnx")]
mod runtime;
#[cfg(feature = "onnx")]
pub use runtime::{
    Duel, DuelCap, HostFacts, HostRecord, RawDiagnostic, RawDuel, RawPolicy, RawRecord,
};

/// One submitted format pool with lists in gateway registration order.
pub struct Pool<'a> {
    /// Format declared for every list.
    pub format: Format,
    /// Each triple contains main rows, sideboard rows and commander names.
    /// Include the printed commander copy in the main rows to preserve it.
    pub lists: &'a [[Vec<String>; 3]],
    /// One preallocated shuffle per table of this format.
    pub shuffles: &'a [u64],
}

/// The immutable plan and exactly the canonical decks used to register it.
pub struct Admitted {
    public_run: u32,
    plan: Plan,
    decks: BTreeMap<[u8; 32], LoadedDeck>,
}

impl Admitted {
    /// Keep the plan and its hidden shuffles on the host.
    #[must_use]
    pub const fn plan(&self) -> &Plan {
        &self.plan
    }

    /// Host identifier for both assignments and both house profiles.
    #[must_use]
    pub fn table_id(&self, index: usize) -> Option<String> {
        self.plan
            .tables
            .get(index)
            .map(|_| super::table_id(self.public_run, index))
    }

    /// Physical seat order stays fixed through all four games of the table.
    #[must_use]
    pub fn table(&self, index: usize) -> Option<(&Table, [&LoadedDeck; 2])> {
        let table = self.plan.tables.get(index)?;
        Some((
            table,
            [
                self.decks.get(&table.decks[0])?,
                self.decks.get(&table.decks[1])?,
            ],
        ))
    }
}

/// Check all three pools at the snapshot's capture time. The timestamp is
/// supplied independently in UTC seconds to ensure a canonical comparison
/// with the host's block expiry times. The enclosing protocol must also
/// establish the snapshot's provenance and fitness for the intended run.
///
/// # Errors
/// Rejects a mismatched snapshot timestamp, unresolved, illegal, blocked or
/// repeated deck, missing protocol or invalid schedule.
pub fn admit(
    public_run: u32,
    protocol: [u8; 32],
    snapshot: &Facts,
    captured_unix: i64,
    pools: &[Pool<'_>; 3],
    excluded: &BTreeSet<u64>,
) -> Result<Admitted> {
    ensure!(protocol != [0; 32], "missing protocol digest");
    ensure!(
        (0..=253_402_300_799).contains(&captured_unix)
            && snapshot.fetched == facts::utc(captured_unix),
        "wrong catalog capture time"
    );
    let mut digest = Sha256::new();
    digest.update(b"baylee/fair-duel/admission/v1\0");
    digest.update(protocol);
    digest.update(captured_unix.to_le_bytes());
    digest.update(serde_json::to_vec(snapshot)?);
    let facts = snapshot.table();
    let mut decks = BTreeMap::new();
    let mut keys: [Vec<_>; 3] = Default::default();
    for (pool, order) in pools.iter().zip(&mut keys) {
        let format = match pool.format {
            Format::Standard => "standard",
            Format::Highlander => "highlander",
            Format::Commander => "commander",
        };
        for [main, sideboard, commanders] in pool.lists {
            let registration = ranked::registration(format, main, sideboard, commanders)
                .map_err(anyhow::Error::msg)?;
            let deck = registration.deck;
            ranked::admit(format, &deck, &facts).map_err(anyhow::Error::msg)?;
            ensure!(
                deck.main
                    .iter()
                    .chain(&deck.sideboard)
                    .chain(&deck.commanders)
                    .all(|card| snapshot
                        .blocked_at(card.index.get(), &snapshot.fetched)
                        .is_none()),
                "blocked card in {format} deck"
            );
            ensure!(
                decks.insert(registration.digest, deck).is_none(),
                "repeated registration"
            );
            order.push(registration.digest);
        }
    }
    let blocks = std::array::from_fn(|i| Block {
        format: pools[i].format,
        decks: &keys[i],
        shuffles: pools[i].shuffles,
    });
    let plan = register(public_run, digest.finalize().into(), blocks, excluded)?;
    Ok(Admitted {
        public_run,
        plan,
        decks,
    })
}

#[cfg(test)]
mod tests;
