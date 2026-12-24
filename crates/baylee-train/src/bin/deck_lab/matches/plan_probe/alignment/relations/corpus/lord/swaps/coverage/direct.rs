//! A second reading restricted to a direct, printed static +1/+1 subtype
//! modifier. Its absence says nothing about triggers, granted abilities,
//! other ways of changing power or toughness, or the value of playing a card.
use super::unknown::{self, Reason};
use super::{CardIndex, Direction, interaction};
use anyhow::{Context as _, Result, ensure};
use serde::Serialize;

fn direct_absence(reason: Reason) -> Option<bool> {
    (reason == Reason::NoStaticModifyPt).then_some(false)
}

pub(super) fn edge(source: CardIndex, recipient: CardIndex) -> Result<Option<bool>> {
    if let Some(hit) = interaction(source, recipient) {
        return Ok(Some(hit));
    }
    // The existing explanation first checks eligibility of both faces.
    Ok(direct_absence(unknown::explain(source, recipient)?))
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct BothDirections {
    pub outgoing: Reading,
    pub incoming: Reading,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Reading {
    #[serde(flatten)]
    counts: Direction,
    additional_known: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    newly_comparable: Option<usize>,
}

pub(super) fn compare(original: &Direction, counts: Direction) -> Result<Reading> {
    let mut retained = original.unknown_reasons.clone();
    let additional_known = retained
        .remove(&Reason::NoStaticModifyPt)
        .unwrap_or_default();
    ensure!(counts.unknown_reasons == retained);
    ensure!(counts.unknown + additional_known == original.unknown);
    ensure!(counts.misses == original.misses + additional_known);
    ensure!(counts.hits == original.hits);
    ensure!(counts.candidates.len() == original.candidates.len());
    // A comparable pair requires a known result for the cut AND the
    // replacement against the very same copy, in the same direction.
    let newly_comparable = match (&original.versus_cut, &counts.versus_cut) {
        (None, None) => None,
        (Some(old), Some(new)) => {
            let extra = new
                .known_both
                .checked_sub(old.known_both)
                .context("lost comparable pairs")?;
            ensure!(old.unpaired == new.unpaired + extra);
            ensure!(new.gained >= old.gained && new.lost >= old.lost);
            ensure!(new.unchanged >= old.unchanged);
            Some(extra)
        }
        _ => anyhow::bail!("cut comparison changed"),
    };
    Ok(Reading {
        counts,
        additional_known,
        newly_comparable,
    })
}

mod tests {
    use super::super::super::card;
    use super::super::{List, report};
    use super::{Result, direct_absence, edge, interaction, unknown};
    use baylee_cards::dsl::{AbilityDef, Condition, Layer, Modifier};
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID, ELVISH_VANGUARD, FOREST, LORD_OF_ATLANTIS, NORWOOD_RANGER,
        SHADY_INFORMANT, SYLVOK_EXPLORER, TRAINED_JACKAL, WOODLAND_DRUID,
    };

    #[test]
    fn census_coverage_direct_static_preserves_hits_misses_and_masked_effects() -> Result<()> {
        for (recipient, hit) in [(NORWOOD_RANGER, true), (WOODLAND_DRUID, false)] {
            assert_eq!(edge(ELVISH_ARCHDRUID, recipient)?, Some(hit));
            assert_eq!(interaction(ELVISH_VANGUARD, recipient), None);
            assert_eq!(edge(ELVISH_VANGUARD, recipient)?, Some(false));
        }
        for excluded in [FOREST, SHADY_INFORMANT] {
            assert_eq!(edge(excluded, NORWOOD_RANGER)?, None);
            assert_eq!(edge(ELVISH_VANGUARD, excluded)?, None);
        }
        let abilities = card(LORD_OF_ATLANTIS).unwrap().abilities_for_face(0);
        let AbilityDef::Static(mut bonus) = abilities[0] else {
            panic!("expected a static bonus")
        };
        bonus.condition = Some(Condition::Revolt);
        let conditional = AbilityDef::Static(bonus);
        assert_eq!(direct_absence(unknown::unsupported(&[conditional])?), None);
        assert_eq!(
            direct_absence(unknown::unsupported(&[conditional, conditional])?),
            None
        );
        // A granted entry trigger can add counters, but the granting
        // ability itself contains no direct static power adjustment.
        let trigger = &card(ELVISH_VANGUARD).unwrap().abilities_for_face(0)[0];
        bonus.condition = None;
        bonus.layer = Layer::Ability;
        bonus.modifier = Modifier::GrantTriggeredDefinition(trigger);
        let granted = AbilityDef::Static(bonus);
        assert_eq!(
            direct_absence(unknown::unsupported(&[granted])?),
            Some(false)
        );
        Ok(())
    }

    #[test]
    fn census_coverage_direct_static_pairs_the_cut_and_replacement_by_copy() -> Result<()> {
        let base = List {
            name: String::new(),
            main: vec![
                ELVISH_VANGUARD,
                NORWOOD_RANGER,
                NORWOOD_RANGER,
                SYLVOK_EXPLORER,
            ],
            leaders: vec![],
        };
        let ids = [ELVISH_ARCHDRUID, TRAINED_JACKAL, FOREST];
        let sample = report(&base, 0, &ids, ELVISH_ARCHDRUID)?;
        assert_eq!(sample.cut.outgoing.unknown, 3);
        assert_eq!(sample.cut.direct_static.outgoing.additional_known, 3);
        assert_eq!(sample.cut.direct_static.outgoing.newly_comparable, None);
        let group = sample.legal;
        assert_eq!(group.outgoing.versus_cut.unwrap().known_both, 0);
        assert_eq!(group.incoming.versus_cut.unwrap().known_both, 4);
        let out = group.direct_static.outgoing;
        // Both valid entrants were known already. Only the cut was masked.
        assert_eq!(out.additional_known, 0);
        assert_eq!(out.newly_comparable, Some(6));
        assert_eq!((out.counts.hits, out.counts.unknown), (2, 3));
        let diff = out.counts.versus_cut.unwrap();
        assert_eq!((diff.gained, diff.lost, diff.unchanged), (2, 0, 4));
        let incoming = group.direct_static.incoming;
        // Explorer is a source in this direction. Forest remains excluded.
        assert_eq!(incoming.additional_known, 2);
        assert_eq!(incoming.newly_comparable, Some(2));
        assert_eq!(incoming.counts.unknown, 3);
        let diff = incoming.counts.versus_cut.unwrap();
        assert_eq!((diff.known_both, diff.unpaired), (6, 3));
        for group in [sample.controls, sample.proposal] {
            assert_eq!(group.direct_static.outgoing.newly_comparable, Some(3));
        }
        Ok(())
    }
}
