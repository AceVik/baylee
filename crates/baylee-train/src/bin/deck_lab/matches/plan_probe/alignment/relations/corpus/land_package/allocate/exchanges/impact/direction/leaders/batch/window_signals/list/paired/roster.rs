//! Bind each rule triple to exactly one admitted Commander registration.
//! Keep the immutable source until the row is checked. Only the ignored
//! survey may load learning registrations.
use super::super::super::super::super::super::super::super::{Count, strip_basics};
use super::super::super::super::reach::{Kind, preflight};
use super::{List, Paired, Result, ensure, paired};
use crate::synergy::TrainingMain;
use std::collections::BTreeMap;

mod summary;
mod survey;

struct Registered {
    family: u64,
    places: u32,
    kind: Kind,
    methods: Paired,
}

struct Join<'a> {
    pending: BTreeMap<&'a str, (&'a TrainingMain, u32, Kind)>,
    rows: BTreeMap<String, Registered>,
}

impl<'a> Join<'a> {
    fn new(learn: impl IntoIterator<Item = &'a TrainingMain>) -> Result<Self> {
        let decks: Vec<_> = learn.into_iter().collect();
        let mut roster = preflight(decks.iter().copied())?;
        let mut pending = BTreeMap::new();
        for deck in decks.into_iter().filter(|d| d.format == "commander") {
            let id = deck.deck_hash.as_str();
            let (family, places, kind) = roster
                .remove(id)
                .ok_or_else(|| anyhow::anyhow!("registration not admitted"))?;
            ensure!(family == deck.family);
            pending.insert(id, (deck, places, kind));
        }
        ensure!(roster.is_empty());
        Ok(Self {
            pending,
            rows: BTreeMap::new(),
        })
    }

    fn record(&mut self, deck: &TrainingMain) -> Result<()> {
        let &(source, places, _) = self
            .pending
            .get(deck.deck_hash.as_str())
            .ok_or_else(|| anyhow::anyhow!("foreign or repeated registration"))?;
        ensure!(deck.format == source.format && deck.family == source.family);
        ensure!(deck.main == source.main && deck.leaders == source.leaders);
        let (rest, slots) = strip_basics(&source.main)?;
        ensure!(slots == places);
        let methods = paired(&rest, slots, &source.leaders)?;
        self.accept(&source.deck_hash, methods)
    }

    fn accept(&mut self, id: &str, methods: Paired) -> Result<()> {
        let &(source, places, kind) = self
            .pending
            .get(id)
            .ok_or_else(|| anyhow::anyhow!("foreign or repeated registration"))?;
        methods.check(places, source.leaders.len())?;
        let actual = match &methods.even {
            List::Abstained => Kind::Abstained,
            List::Forced(_) => Kind::Forced,
            List::Choice { .. } => Kind::Choice,
        };
        ensure!(kind == actual);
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

    fn finish(self) -> Result<BTreeMap<String, Registered>> {
        ensure!(self.pending.is_empty(), "missing Commander registrations");
        Ok(self.rows)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::reach::fixture;
    use super::super::super::{Bounds, Signals};
    use super::*;
    use baylee_core::generated::index::{KRENKO_MOB_BOSS, MOUNTAIN, WASTES};

    fn synthetic(kind: Kind, places: u32) -> Paired {
        let row = || match kind {
            Kind::Abstained => List::Abstained,
            Kind::Forced => List::Forced([0, 0, 0, places, 0]),
            Kind::Choice => List::Choice {
                leaders: 1,
                known_static: Bounds::new(1),
                both_windows: Bounds::new(0),
                main: Signals::default(),
                command: Signals::default(),
            },
        };
        Paired {
            even: row(),
            pips: row(),
            frozen: row(),
        }
    }

    #[test]
    fn bind_each_class_and_release_only_a_complete_join() -> Result<()> {
        let decks = fixture();
        let mut join = Join::new(&decks)?;
        for i in [70, 19, 0] {
            join.record(&decks[i])?;
            assert!(join.record(&decks[i]).is_err());
        }
        assert!(join.record(&decks[225]).is_err());
        while let Some((&id, &(_, places, kind))) = join.pending.first_key_value() {
            join.accept(id, synthetic(kind, places))?;
        }
        let rows = join.finish()?;
        assert_eq!(rows.len(), 225);
        let counts = summary::summarize(&rows)?;
        assert_eq!(counts.all.totals(), (5648, 225, 225));
        assert_eq!(counts.abstained.totals(), (0, 19, 19));
        assert_eq!(counts.forced.totals(), (1707, 51, 51));
        assert_eq!(counts.choices.totals(), (3941, 155, 155));
        for (i, kind, places) in [
            (0, Kind::Abstained, 0),
            (19, Kind::Forced, 34),
            (70, Kind::Choice, 26),
        ] {
            let deck = &decks[i];
            let row = &rows[&deck.deck_hash];
            assert_eq!(
                (row.family, row.places, row.kind),
                (deck.family, places, kind)
            );
            row.methods.check(places, deck.leaders.len())?;
        }
        Ok(())
    }

    #[test]
    fn rejected_rows_do_not_consume_a_registration() -> Result<()> {
        let decks = fixture();
        let mut join = Join::new(&decks)?;
        let mut altered = fixture();
        altered[70].family += 1;
        altered[71].format = "constructed".into();
        altered[72].leaders = vec![KRENKO_MOB_BOSS];
        altered[73].main.insert(MOUNTAIN, 25);
        altered[74].main.insert(WASTES, 1);
        altered[75].deck_hash = "foreign".into();
        for deck in &altered[70..76] {
            assert!(join.record(deck).is_err());
        }
        let id = &decks[70].deck_hash;
        assert!(join.accept(id, synthetic(Kind::Forced, 26)).is_err());
        let mut mixed = synthetic(Kind::Choice, 26);
        mixed.pips = List::Abstained;
        assert!(join.accept(id, mixed).is_err());
        assert_eq!(join.pending.len(), 225);
        join.record(&decks[70])?;
        assert!(join.finish().is_err());
        Ok(())
    }
}
