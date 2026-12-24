//! Count changes to printed subtype bonuses against one fixed main deck.
use super::{CardIndex, List, checked_edit, recount};
use anyhow::{Context as _, Result, ensure};
use std::cmp::Ordering;
use std::collections::BTreeSet;

#[derive(Debug, Default, PartialEq, Eq, serde::Serialize)]
pub(in super::super) struct Changes {
    pub less: usize,
    pub equal: usize,
    pub more: usize,
}

impl Changes {
    fn record(&mut self, delta: i64) {
        match delta.cmp(&0) {
            Ordering::Less => self.less += 1,
            Ordering::Equal => self.equal += 1,
            Ordering::Greater => self.more += 1,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq, serde::Serialize)]
pub(in super::super) struct Census {
    pub candidates: usize,
    pub outgoing: Changes,
    pub incoming: Changes,
    pub total: Changes,
    /// Subset of `total.equal` where both directions changed.
    pub cancellations: usize,
}

/// The caller supplies the complete, already checked singleton alternatives,
/// including the registered proposal exactly once. No draw or ranking here.
pub(in super::super) fn count(
    base: &List,
    cut: CardIndex,
    replacements: &[CardIndex],
) -> Result<Census> {
    let mut slots = base.main.iter().enumerate().filter(|&(_, &id)| id == cut);
    let (slot, _) = slots.next().context("missing main-deck cut")?;
    ensure!(slots.next().is_none(), "multiple copies of cut");
    ensure!(!base.leaders.contains(&cut), "cannot cut a commander");
    ensure!(!replacements.is_empty(), "empty replacement set");
    // Other slots may contain repeated basics. Only the additions must all
    // be distinct from each other and from every original registration.
    let mut occupied: BTreeSet<_> = base.main.iter().chain(&base.leaders).copied().collect();
    for &add in replacements {
        ensure!(
            occupied.insert(add),
            "duplicate or registered addition {add:?}"
        );
    }

    let before = recount(&base.main);
    let mut changed = base.main.clone();
    let mut counts = Census {
        candidates: replacements.len(),
        ..Census::default()
    };
    for &add in replacements {
        changed[slot] = add;
        let edit = checked_edit(&base.main, slot, before, &changed, add)?;
        counts.outgoing.record(edit.outgoing);
        counts.incoming.record(edit.incoming);
        counts.total.record(edit.after - edit.before);
        if edit.outgoing != 0 && edit.outgoing == -edit.incoming {
            counts.cancellations += 1;
        }
    }
    Ok(counts)
}

mod tests {
    use super::{CardIndex, Census, Changes, List, Result, count};
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID, ELVISH_WARRIOR, FOREST, GENERAL_KUDRO_OF_DRANNITH, GRIZZLY_BEARS,
        NORWOOD_RANGER, TRAINED_JACKAL, WOODLAND_DRUID,
    };

    fn list(main: Vec<CardIndex>) -> List {
        List {
            name: String::new(),
            main,
            leaders: vec![],
        }
    }

    fn changes(less: usize, equal: usize, more: usize) -> Changes {
        Changes { less, equal, more }
    }

    #[test]
    fn census_separates_cancellations_from_unchanged_pairs_in_either_order() -> Result<()> {
        let mut base = list(vec![
            ELVISH_ARCHDRUID,
            NORWOOD_RANGER,
            WOODLAND_DRUID,
            FOREST,
            FOREST,
        ]);
        let mut adds = [GENERAL_KUDRO_OF_DRANNITH, TRAINED_JACKAL, ELVISH_WARRIOR];
        // Kudro replaces one received Elf bonus with one granted Human bonus.
        // Jackal loses the Elf bonus. Warrior retains it.
        let expected = Census {
            candidates: 3,
            outgoing: changes(0, 2, 1),
            incoming: changes(2, 1, 0),
            total: changes(1, 2, 0),
            cancellations: 1,
        };
        assert_eq!(count(&base, NORWOOD_RANGER, &adds)?, expected);
        base.main.reverse();
        adds.reverse();
        assert_eq!(count(&base, NORWOOD_RANGER, &adds)?, expected);
        Ok(())
    }

    #[test]
    fn census_records_both_gain_directions_and_the_reverse_cancellation() -> Result<()> {
        let mut base = list(vec![ELVISH_ARCHDRUID, TRAINED_JACKAL, WOODLAND_DRUID]);
        let adds = [NORWOOD_RANGER, GENERAL_KUDRO_OF_DRANNITH, GRIZZLY_BEARS];
        let gains = count(&base, TRAINED_JACKAL, &adds)?;
        assert_eq!(gains.outgoing, changes(0, 2, 1));
        assert_eq!(gains.incoming, changes(0, 2, 1));
        assert_eq!(gains.total, changes(0, 1, 2));
        assert_eq!(gains.cancellations, 0);
        base.main[1] = GENERAL_KUDRO_OF_DRANNITH;
        let reverse = count(&base, GENERAL_KUDRO_OF_DRANNITH, &[NORWOOD_RANGER])?;
        assert_eq!(reverse.outgoing, changes(1, 0, 0));
        assert_eq!(reverse.incoming, changes(0, 0, 1));
        assert_eq!(reverse.total, changes(0, 1, 0));
        assert_eq!(reverse.cancellations, 1);
        Ok(())
    }

    #[test]
    fn census_rejects_invalid_slots_and_duplicate_or_occupied_additions() -> Result<()> {
        let mut base = list(vec![TRAINED_JACKAL, WOODLAND_DRUID]);
        base.leaders.push(ELVISH_ARCHDRUID);
        let valid = [NORWOOD_RANGER];
        // A leader blocks a duplicate registration but grants no main-deck bonus.
        assert_eq!(
            count(&base, TRAINED_JACKAL, &valid)?.total,
            changes(0, 1, 0)
        );
        for invalid in [
            vec![],
            vec![NORWOOD_RANGER, NORWOOD_RANGER],
            vec![TRAINED_JACKAL],
            vec![WOODLAND_DRUID],
            vec![ELVISH_ARCHDRUID],
        ] {
            assert!(count(&base, TRAINED_JACKAL, &invalid).is_err());
        }
        assert!(count(&base, GRIZZLY_BEARS, &valid).is_err());
        assert!(count(&base, ELVISH_ARCHDRUID, &valid).is_err());
        base.main.push(TRAINED_JACKAL);
        assert!(count(&base, TRAINED_JACKAL, &valid).is_err());
        Ok(())
    }
}
