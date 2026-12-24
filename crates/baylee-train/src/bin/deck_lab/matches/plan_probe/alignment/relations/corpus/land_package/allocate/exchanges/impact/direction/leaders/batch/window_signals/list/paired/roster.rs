//! Bind the draw-window diagnostic to the checked Commander registrations.
use super::super::super::super::super::super::super::super::Count;
use super::super::super::super::{CardIndex, Counts, reach::Kind, registration};
use super::{List, Paired, Result, ensure, paired};
use crate::synergy::TrainingMain;
use std::collections::BTreeMap;

mod summary;
mod survey;

type Join<'a> = registration::Join<'a, Paired>;
type Registered = registration::Registered<Paired>;

impl registration::Evaluation for Paired {
    fn evaluate(rest: &Counts, places: u32, command: &[CardIndex]) -> Result<Self> {
        paired(rest, places, command)
    }

    fn checked_kind(&self, places: u32, leaders: usize) -> Result<Kind> {
        self.check(places, leaders)?;
        Ok(match self.even {
            List::Abstained => Kind::Abstained,
            List::Forced(_) => Kind::Forced,
            List::Choice { .. } => Kind::Choice,
        })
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
