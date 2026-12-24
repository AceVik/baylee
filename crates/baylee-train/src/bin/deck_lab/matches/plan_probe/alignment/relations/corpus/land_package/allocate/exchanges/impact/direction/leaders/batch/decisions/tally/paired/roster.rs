//! Reuse the registration and input projection only. This evaluator
//! computes the three veto tallies directly, never the older diagnostic.
use super::super::super::super::{reach::Kind, registration};
use super::{CardIndex, Counts, Paired, Result, Tally, decklimits, ensure, paired};

mod summary;
mod survey;

type Join<'a> = registration::Join<'a, Paired>;

impl registration::Evaluation for Paired {
    fn evaluate(rest: &Counts, places: u32, command: &[CardIndex]) -> Result<Self> {
        paired(rest, places, command)
    }

    fn checked_kind(&self, places: u32, leaders: usize) -> Result<Kind> {
        ensure!((1..=decklimits::MAX_COMMANDERS).contains(&leaders));
        self.kind_for_places(places)
    }
}

impl Paired {
    fn kind_for_places(&self, places: u32) -> Result<Kind> {
        let kind = match self.even {
            Tally::Abstained => Kind::Abstained,
            Tally::Forced(_) => Kind::Forced,
            Tally::Choice { .. } => Kind::Choice,
        };
        for tally in [&self.even, &self.pips, &self.frozen] {
            let fill = match (kind, tally) {
                (Kind::Abstained, Tally::Abstained) if places == 0 => continue,
                (Kind::Forced, Tally::Forced(fill)) if tally == &self.even => fill,
                (Kind::Choice, Tally::Choice { original, .. }) => original,
                _ => anyhow::bail!("unexpected Commander proposal status"),
            };
            ensure!(places > 0 && fill.iter().copied().try_fold(0, decklimits::copies)? == places);
        }
        Ok(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::reach::fixture;
    use super::*;
    use baylee_core::generated::index::{ISLAND, KRENKO_MOB_BOSS, MOUNTAIN, WASTES};

    #[test]
    fn each_synthetic_registration_gets_its_own_three_tallies() -> Result<()> {
        let decks = fixture();
        let mut join = Join::new(&decks)?;
        for deck in decks.iter().rev().filter(|deck| deck.format == "commander") {
            join.record(deck)?;
        }
        assert!(join.record(&decks[70]).is_err());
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
            let mut rest = deck.main.clone();
            rest.remove(&MOUNTAIN);
            assert_eq!(row.methods, paired(&rest, places, &deck.leaders)?);
        }
        Ok(())
    }

    #[test]
    fn reject_changed_sources_before_evaluation_and_withhold_partial_results() -> Result<()> {
        let decks = fixture();
        let mut join = Join::new(&decks)?;
        let mut altered = fixture();
        altered[70].family += 1;
        altered[71].format = "constructed".into();
        altered[72].leaders = vec![KRENKO_MOB_BOSS];
        altered[73].main.insert(WASTES, 1);
        // Same stripped deck and same slot count, different registration.
        let main = &mut altered[74].main;
        let n = main.remove(&MOUNTAIN).unwrap();
        main.insert(ISLAND, n);
        altered[75].deck_hash = "foreign".into();
        for deck in &altered[70..76] {
            assert!(join.record(deck).is_err());
        }
        assert!(join.record(&decks[225]).is_err());
        join.record(&decks[74])?;
        assert!(join.finish().is_err());
        assert!(Join::new(&decks[..761]).is_err());
        Ok(())
    }
}
