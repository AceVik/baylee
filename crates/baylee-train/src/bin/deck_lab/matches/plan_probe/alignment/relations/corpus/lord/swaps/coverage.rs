//! Coverage of printed bonuses in the already checked replacement census.
//! Keep physical partner slots aligned when comparing two alternative cards.
use super::{CardIndex, List, interaction, printed_creature};
use anyhow::{Context as _, Result, ensure};
use serde::Serialize;
use std::collections::BTreeMap;

mod direct;
pub(in super::super) mod rank;
mod unknown;

#[derive(Default, Debug, PartialEq, Eq, Serialize)]
struct Classes {
    all: usize,
    partial: usize,
    none: usize,
}

impl Classes {
    fn record(&mut self, known: usize, slots: usize) {
        if known == 0 {
            self.none += 1;
        } else if known == slots {
            self.all += 1;
        } else {
            self.partial += 1;
        }
    }

    fn len(&self) -> usize {
        self.all + self.partial + self.none
    }
}

#[derive(Default, Debug, PartialEq, Eq, Serialize)]
struct Comparison {
    known_both: usize,
    gained: usize,
    lost: usize,
    unchanged: usize,
    unpaired: usize,
    candidates: Classes,
    /// Number of candidates by exact count of comparable partner copies.
    by_known_both: BTreeMap<usize, usize>,
}

#[derive(Default, Debug, PartialEq, Eq, Serialize)]
struct Direction {
    hits: usize,
    misses: usize,
    unknown: usize,
    unknown_reasons: BTreeMap<unknown::Reason, usize>,
    candidates: Classes,
    #[serde(skip_serializing_if = "Option::is_none")]
    versus_cut: Option<Comparison>,
}

type Orientation = fn(CardIndex, CardIndex) -> (CardIndex, CardIndex);

fn direction(
    cards: &[CardIndex],
    cut: Option<CardIndex>,
    partners: &[CardIndex],
    orient: Orientation,
    edge: fn(CardIndex, CardIndex) -> Result<Option<bool>>,
) -> Result<Direction> {
    let mut result = Direction {
        versus_cut: cut.map(|_| Comparison::default()),
        ..Direction::default()
    };
    for &card in cards {
        let mut known = 0;
        let mut paired = 0;
        for &partner in partners {
            let (source, recipient) = orient(card, partner);
            let current = edge(source, recipient)?;
            match current {
                Some(true) => result.hits += 1,
                Some(false) => result.misses += 1,
                None => {
                    let reason = unknown::explain(source, recipient)?;
                    *result.unknown_reasons.entry(reason).or_default() += 1;
                    result.unknown += 1;
                }
            }
            known += usize::from(current.is_some());
            if let (Some(old), Some(diff)) = (cut, &mut result.versus_cut) {
                // A missing classification on either side cannot be a tie.
                let (old_source, old_recipient) = orient(old, partner);
                if let Some((before, after)) = edge(old_source, old_recipient)?.zip(current) {
                    paired += 1;
                    match (before, after) {
                        (false, true) => diff.gained += 1,
                        (true, false) => diff.lost += 1,
                        _ => diff.unchanged += 1,
                    }
                } else {
                    diff.unpaired += 1;
                }
            }
        }
        result.candidates.record(known, partners.len());
        if let Some(diff) = &mut result.versus_cut {
            ensure!(paired <= known && known <= partners.len());
            diff.known_both += paired;
            diff.candidates.record(paired, partners.len());
            *diff.by_known_both.entry(paired).or_default() += 1;
        }
    }
    let edges = cards
        .len()
        .checked_mul(partners.len())
        .context("edge count")?;
    ensure!(result.hits + result.misses + result.unknown == edges);
    ensure!(result.unknown_reasons.values().sum::<usize>() == result.unknown);
    ensure!(result.candidates.len() == cards.len());
    if let Some(diff) = &result.versus_cut {
        ensure!(diff.known_both + diff.unpaired == edges);
        ensure!(diff.gained + diff.lost + diff.unchanged == diff.known_both);
        ensure!(diff.candidates.len() == cards.len());
        ensure!(diff.by_known_both.values().sum::<usize>() == cards.len());
        let weighted: usize = diff
            .by_known_both
            .iter()
            .map(|(n, copies)| n * copies)
            .sum();
        ensure!(weighted == diff.known_both);
    }
    Ok(result)
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Group {
    candidates: usize,
    outgoing: Direction,
    incoming: Direction,
    direct_static: direct::BothDirections,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(in super::super) struct Report {
    remaining_slots: usize,
    printed_creature_slots: usize,
    cut: Group,
    legal: Group,
    controls: Group,
    proposal: Group,
}

/// Called after the singleton census has checked the exact cut and legal IDs.
pub(in super::super) fn report(
    base: &List,
    slot: usize,
    legal: &[CardIndex],
    proposal: CardIndex,
) -> Result<Report> {
    let cut = *base.main.get(slot).context("missing cut")?;
    let mut partners = base.main.clone();
    partners.remove(slot);
    let remaining_slots = partners.len();
    partners.retain(|&id| printed_creature(id).is_some());
    let controls: Vec<_> = legal.iter().copied().filter(|&id| id != proposal).collect();
    ensure!(legal.len() == controls.len() + 1, "expected one proposal");
    let group = |ids: &[CardIndex], old| -> Result<Group> {
        let evaluate = |orient: Orientation| -> Result<_> {
            let original = direction(ids, old, &partners, orient, |a, b| Ok(interaction(a, b)))?;
            let narrow = direction(ids, old, &partners, orient, direct::edge)?;
            let compared = direct::compare(&original, narrow)?;
            Ok((original, compared))
        };
        let (outgoing, from) = evaluate(|id, other| (id, other))?;
        let (incoming, to) = evaluate(|id, other| (other, id))?;
        Ok(Group {
            candidates: ids.len(),
            outgoing,
            incoming,
            direct_static: direct::BothDirections {
                outgoing: from,
                incoming: to,
            },
        })
    };
    Ok(Report {
        remaining_slots,
        printed_creature_slots: partners.len(),
        cut: group(&[cut], None)?,
        legal: group(legal, Some(cut))?,
        controls: group(&controls, Some(cut))?,
        proposal: group(&[proposal], Some(cut))?,
    })
}

mod tests {
    use super::unknown::Reason;
    use super::{Classes, List, Result, report};
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID, ELVISH_VANGUARD, ELVISH_WARRIOR, FOREST, GENERAL_KUDRO_OF_DRANNITH,
        NORWOOD_RANGER, SYLVOK_EXPLORER, TRAINED_JACKAL, WOODLAND_DRUID,
    };

    fn classes(all: usize, partial: usize, none: usize) -> Classes {
        Classes { all, partial, none }
    }

    #[test]
    fn census_coverage_explains_each_unknown_copy_in_the_source_direction() -> Result<()> {
        let base = List {
            name: String::new(),
            main: vec![NORWOOD_RANGER, SYLVOK_EXPLORER, SYLVOK_EXPLORER],
            leaders: vec![],
        };
        let ids = [FOREST, ELVISH_VANGUARD, ELVISH_WARRIOR];
        let sample = report(&base, 0, &ids, ELVISH_WARRIOR)?;
        assert!(sample.cut.outgoing.unknown_reasons.is_empty());
        assert_eq!(sample.cut.incoming.unknown, 2);
        let out = sample.legal.outgoing.unknown_reasons;
        let incoming = sample.legal.incoming.unknown_reasons;
        assert_eq!(out[&Reason::NotCreature], 2);
        assert_eq!(incoming[&Reason::NotCreature], 2);
        assert_eq!(out[&Reason::NoStaticModifyPt], 2);
        assert_eq!(incoming[&Reason::NoStaticModifyPt], 4);
        Ok(())
    }

    #[test]
    fn census_coverage_preserves_copies_and_masks_in_both_directions() -> Result<()> {
        let base = List {
            name: String::new(),
            main: vec![
                NORWOOD_RANGER,
                ELVISH_ARCHDRUID,
                WOODLAND_DRUID,
                WOODLAND_DRUID,
                ELVISH_VANGUARD,
                FOREST,
                FOREST,
            ],
            leaders: vec![TRAINED_JACKAL],
        };
        let mut ids = [ELVISH_WARRIOR, GENERAL_KUDRO_OF_DRANNITH, SYLVOK_EXPLORER];
        let report_a = report(&base, 0, &ids, GENERAL_KUDRO_OF_DRANNITH)?;
        ids.reverse();
        assert_eq!(report_a, report(&base, 0, &ids, GENERAL_KUDRO_OF_DRANNITH)?);
        assert_eq!(
            (report_a.remaining_slots, report_a.printed_creature_slots),
            (6, 4)
        );
        let cut = &report_a.cut.incoming;
        assert_eq!((cut.hits, cut.misses, cut.unknown), (1, 2, 1));
        assert_eq!(report_a.cut.outgoing.misses, 4);
        assert_eq!(report_a.proposal.outgoing.hits, 2);
        assert_eq!(report_a.controls.outgoing.candidates, classes(1, 0, 1));
        let out = report_a.legal.outgoing;
        assert_eq!(out.unknown_reasons[&Reason::NoStaticModifyPt], 4);
        assert_eq!((out.hits, out.misses, out.unknown), (2, 6, 4));
        let diff = out.versus_cut.unwrap();
        assert_eq!(diff.candidates, classes(2, 0, 1));
        assert_eq!(diff.by_known_both[&0], 1);
        assert_eq!(diff.by_known_both[&4], 2);
        assert_eq!((diff.known_both, diff.gained, diff.unpaired), (8, 2, 4));
        let incoming = report_a.legal.incoming;
        assert_eq!(incoming.unknown_reasons[&Reason::NoStaticModifyPt], 3);
        assert_eq!(incoming.candidates, classes(0, 3, 0));
        assert_eq!(
            (incoming.hits, incoming.misses, incoming.unknown),
            (1, 8, 3)
        );
        let diff = incoming.versus_cut.unwrap();
        assert_eq!(diff.candidates, classes(0, 3, 0));
        assert_eq!(diff.by_known_both[&3], 3);
        assert_eq!((diff.known_both, diff.lost, diff.unpaired), (9, 2, 3));
        Ok(())
    }

    #[test]
    fn census_coverage_requires_a_known_cut_and_nonempty_partner_set() -> Result<()> {
        let mut base = List {
            name: String::new(),
            main: vec![ELVISH_VANGUARD, NORWOOD_RANGER, FOREST],
            leaders: vec![GENERAL_KUDRO_OF_DRANNITH],
        };
        let ids = [ELVISH_ARCHDRUID, TRAINED_JACKAL];
        let known = report(&base, 0, &ids, ELVISH_ARCHDRUID)?;
        assert_eq!(known.cut.outgoing.unknown, 1);
        assert_eq!(known.legal.outgoing.candidates, classes(2, 0, 0));
        let diff = known.legal.outgoing.versus_cut.unwrap();
        assert_eq!(diff.candidates, classes(0, 0, 2));
        assert_eq!((diff.known_both, diff.gained, diff.unpaired), (0, 0, 2));
        base.main.remove(1);
        let empty = report(&base, 0, &ids, ELVISH_ARCHDRUID)?;
        assert_eq!(empty.printed_creature_slots, 0);
        for axis in [empty.legal.incoming, empty.legal.outgoing] {
            assert_eq!(axis.candidates, classes(0, 0, 2));
            assert_eq!(axis.versus_cut.unwrap().candidates, classes(0, 0, 2));
        }
        Ok(())
    }
}
