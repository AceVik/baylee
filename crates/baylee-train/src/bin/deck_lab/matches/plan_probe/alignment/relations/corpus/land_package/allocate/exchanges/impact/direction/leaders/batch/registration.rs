//! Same registration checks and stripped input for independent experiments.
//! An evaluator only receives the stripped main, the slot count and leaders.
use super::super::super::super::super::strip_basics;
use super::reach::{Kind, preflight};
use super::{CardIndex, Counts, Result, ensure};
use crate::synergy::TrainingMain;
use std::collections::BTreeMap;

pub(super) trait Evaluation: Sized {
    fn evaluate(rest: &Counts, places: u32, command: &[CardIndex]) -> Result<Self>;
    fn checked_kind(&self, places: u32, leaders: usize) -> Result<Kind>;

    fn checked_registration(&self, places: u32, command: &[CardIndex]) -> Result<Kind> {
        self.checked_kind(places, command.len())
    }
}

pub(super) struct Registered<T> {
    pub(super) family: u64,
    pub(super) places: u32,
    pub(super) kind: Kind,
    pub(super) methods: T,
}

pub(super) struct Join<'a, T> {
    pub(super) pending: BTreeMap<&'a str, (&'a TrainingMain, u32, Kind)>,
    rows: BTreeMap<String, Registered<T>>,
}

impl<'a, T: Evaluation> Join<'a, T> {
    pub(super) fn new(learn: impl IntoIterator<Item = &'a TrainingMain>) -> Result<Self> {
        let decks: Vec<_> = learn.into_iter().collect();
        let mut roster = preflight(decks.iter().copied())?;
        let mut pending = BTreeMap::new();
        for deck in decks.into_iter().filter(|d| d.format == "commander") {
            let id = deck.deck_hash.as_str();
            let (family, places, kind) = roster
                .remove(id)
                .ok_or_else(|| anyhow::anyhow!("registration not admitted"))?;
            ensure!(family == deck.family);
            ensure!(pending.insert(id, (deck, places, kind)).is_none());
        }
        ensure!(roster.is_empty());
        Ok(Self {
            pending,
            rows: BTreeMap::new(),
        })
    }

    pub(super) fn record(&mut self, deck: &TrainingMain) -> Result<()> {
        let &(source, places, _) = self
            .pending
            .get(deck.deck_hash.as_str())
            .ok_or_else(|| anyhow::anyhow!("foreign or repeated registration"))?;
        ensure!(deck.format == source.format && deck.family == source.family);
        ensure!(deck.main == source.main && deck.leaders == source.leaders);
        let (rest, slots) = strip_basics(&source.main)?;
        ensure!(slots == places);
        let methods = T::evaluate(&rest, slots, &source.leaders)?;
        self.accept(&source.deck_hash, methods)
    }

    pub(super) fn accept(&mut self, id: &str, methods: T) -> Result<()> {
        let &(source, places, kind) = self
            .pending
            .get(id)
            .ok_or_else(|| anyhow::anyhow!("foreign or repeated registration"))?;
        ensure!(kind == methods.checked_registration(places, &source.leaders)?);
        ensure!(!self.rows.contains_key(id));
        self.pending.remove(id);
        self.rows.insert(
            id.to_owned(),
            Registered {
                family: source.family,
                places,
                kind,
                methods,
            },
        );
        Ok(())
    }

    pub(super) fn finish(self) -> Result<BTreeMap<String, Registered<T>>> {
        ensure!(self.pending.is_empty(), "missing Commander registrations");
        Ok(self.rows)
    }
}
