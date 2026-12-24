//! Synthetic order by `CardIndex` only. These plain cards do not reproduce
//! the registration order, printings or choices of a live deck.
use super::{BTreeMap, Comparison, Counts, Key, Links, Result, Roster, ensure};
use crate::matches::alignment::align;
use baylee_cards::decks::DeckCard;
use baylee_core::decklimits;

mod registration;

fn ordered(main: &Counts) -> Result<Vec<DeckCard>> {
    // copies checks the cumulative MAX_CARDS bound before expansion.
    let size = main.values().copied().try_fold(0, decklimits::copies)?;
    ensure!(size > 0 && main.values().all(|&n| n > 0));
    let mut cards = Vec::with_capacity(usize::try_from(size)?);
    for (&id, &n) in main {
        cards.extend(std::iter::repeat_n(
            DeckCard::plain(id),
            usize::try_from(n)?,
        ));
    }
    Ok(cards)
}

struct Aligned {
    baseline: Vec<DeckCard>,
    gain: Vec<DeckCard>,
    control: Vec<DeckCard>,
}

impl Aligned {
    fn slot(&self, (donor, gain, control): Key) -> Result<usize> {
        ensure!(donor != gain && donor != control && gain != control);
        // align reserves matching copies from the front. Only the last
        // copy of the donor is left open, for both replacements.
        let at = self
            .baseline
            .iter()
            .rposition(|c| c.index == donor)
            .ok_or_else(|| anyhow::anyhow!("absent donor"))?;
        for (trial, target) in [(&self.gain, gain), (&self.control, control)] {
            ensure!(trial.len() == self.baseline.len());
            ensure!(trial[at] == DeckCard::plain(target));
            ensure!(trial[..at] == self.baseline[..at]);
            ensure!(trial[at + 1..] == self.baseline[at + 1..]);
        }
        Ok(at)
    }
}

type Ordered = BTreeMap<Key, Aligned>;

fn slots(roster: &Roster<'_>, source: &Comparison) -> Result<(Ordered, Ordered)> {
    let decks = roster
        .decks
        .iter()
        .map(ordered)
        .collect::<Result<Vec<_>>>()?;
    roster.check(roster.list, source)?;
    let arrange = |links: &Links| -> Result<Ordered> {
        let mut out = Ordered::new();
        for (&key, roles) in links {
            let baseline = &decks[roles.baseline];
            let trial = |id: usize| -> Result<Vec<DeckCard>> {
                let mut cards = decks[id].clone();
                ensure!(align(baseline, &mut cards) == Some(baseline.len() - 1));
                Ok(cards)
            };
            let row = Aligned {
                baseline: baseline.clone(),
                gain: trial(roles.gain)?,
                control: trial(roles.control)?,
            };
            row.slot(key)?;
            out.insert(key, row);
        }
        Ok(out)
    };
    Ok((arrange(&roster.even)?, arrange(&roster.frozen)?))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{fixture, rest};
    use super::*;
    use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP};

    #[test]
    fn card_bound_precedes_expansion() -> Result<()> {
        for n in [0, decklimits::MAX_CARDS, u32::MAX] {
            assert!(ordered(&Counts::from([(ISLAND, n), (PLAINS, 1)])).is_err());
        }
        let cards = ordered(&Counts::from([
            (ISLAND, decklimits::MAX_CARDS - 1),
            (PLAINS, 1),
        ]))?;
        assert_eq!(cards.len(), decklimits::MAX_CARDS as usize);
        assert!(cards.windows(2).all(|p| p[0].index <= p[1].index));
        Ok(())
    }

    #[test]
    fn duplicate_donors_require_one_identical_slot_and_correct_targets() -> Result<()> {
        let rest = rest(10);
        let (list, source) = fixture(&rest, 10)?;
        let roster = Roster::build(list, &source)?;
        let (mut even, frozen) = slots(&roster, &source)?;
        assert_eq!(
            (even.len(), frozen.len()),
            (source.even.len(), source.frozen.len())
        );
        let key = (ISLAND, PLAINS, FOREST);
        let row = even.get_mut(&key).unwrap();
        let at = row.slot(key)?;
        assert_eq!(row.baseline[at - 1].index, ISLAND);
        assert!(row.slot((ISLAND, FOREST, PLAINS)).is_err());
        row.control.swap(at - 1, at);
        assert!(row.slot(key).is_err());
        row.control.swap(at - 1, at);
        row.gain.clone_from(&row.baseline);
        assert!(row.slot(key).is_err());
        Ok(())
    }

    #[test]
    fn identical_counts_do_not_guarantee_identical_order_across_baselines() -> Result<()> {
        let rest = rest(3);
        let (list, source) = fixture(&rest, 3)?;
        let roster = Roster::build(list, &source)?;
        let key = (ISLAND, MOUNTAIN, SWAMP);
        assert_eq!(roster.even[&key].gain, roster.frozen[&key].control);
        let (even, frozen) = slots(&roster, &source)?;
        let a = &even[&key].gain;
        let b = &frozen[&key].control;
        assert_ne!(a, b);
        let sorted = |cards: &[DeckCard]| {
            let mut ids: Vec<_> = cards.iter().map(|card| card.index).collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(sorted(a), sorted(b));
        Ok(())
    }
}
