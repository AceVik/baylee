//! Strict exclusion sets for the masked-card diagnostic. The v4 deck hash
//! covers the main deck and leaders. Bind the complete input separately.
use super::{TrainingMain, compute_multiset, held_out_cards};
use anyhow::{Result, ensure};
use baylee_core::ids::CardIndex;
use baylee_train::housedeck::HouseDeck;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

mod inventory;
pub(crate) use inventory::available;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Zones {
    pub occupied: BTreeSet<CardIndex>,
    pub outside_main: BTreeSet<CardIndex>,
    pub file_digest: [u8; 32],
}

pub(crate) fn checked(
    text: &str,
    expected: &TrainingMain,
    side_count: usize,
    held_out_every: u64,
) -> Result<Option<Zones>> {
    if !text.lines().any(|l| l.trim_start().starts_with("[deck:")) {
        let baylee_deckio::Import::Read { read, .. } = baylee_deckio::import(text)? else {
            anyhow::bail!("expected a local deck document");
        };
        ensure!(read.skipped.is_empty(), "unresolved deck rows");
        ensure!(
            read.document
                .cards
                .iter()
                .all(|c| c.zone != baylee_deckio::Zone::Maybe),
            "unregistered candidates in maybeboard"
        );
    }
    let deck = HouseDeck::parse_any(&expected.deck_hash, text)?;
    let zones = &deck.deck;
    let main: Vec<_> = zones.main.iter().map(|c| c.index).collect();
    let leaders: Vec<_> = zones.commanders.iter().map(|c| c.index).collect();
    ensure!(
        compute_multiset(&main, &[]) == expected.main,
        "main differs"
    );
    ensure!(leaders == expected.leaders, "command zone differs");
    ensure!(
        zones.sideboard.len() == side_count,
        "sideboard size differs"
    );
    ensure!(
        held_out_every > 0
            && held_out_cards(main.iter().chain(&leaders).copied(), held_out_every).is_empty(),
        "held-out card in library or command zone"
    );
    // Older v4 splits can omit sideboard holdouts. Exclude the whole
    // registration from both sides of the comparison in that case.
    if !held_out_cards(zones.sideboard.iter().map(|c| c.index), held_out_every).is_empty() {
        return Ok(None);
    }
    Ok(Some(Zones {
        occupied: deck.distinct(),
        outside_main: leaders
            .into_iter()
            .chain(zones.sideboard.iter().map(|c| c.index))
            .collect(),
        file_digest: Sha256::digest(text).into(),
    }))
}

mod tests {
    use super::*;
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID, FOREST, GENERAL_KUDRO_OF_DRANNITH as KUDRO, NORWOOD_RANGER as RANGER,
    };

    const DECK: &str = "[deck:Test]\n1 Forest\n1 Norwood Ranger\n1 Elvish Archdruid\n[sideboard]\n2 Norwood Ranger\n1 General Kudro of Drannith\n[commander]\nElvish Archdruid\n";

    fn registration() -> TrainingMain {
        TrainingMain {
            format: "commander".into(),
            family: 7,
            deck_hash: "synthetic".into(),
            main: compute_multiset(&[FOREST, RANGER], &[]),
            leaders: vec![ELVISH_ARCHDRUID],
        }
    }

    #[test]
    fn zones_count_all_copies_and_keep_leaders_outside_main() -> Result<()> {
        let source = registration();
        let zones = checked(DECK, &source, 3, u64::MAX)?.unwrap();
        assert_eq!(
            zones.occupied,
            BTreeSet::from([FOREST, RANGER, KUDRO, ELVISH_ARCHDRUID])
        );
        assert_eq!(
            zones.outside_main,
            BTreeSet::from([RANGER, KUDRO, ELVISH_ARCHDRUID])
        );
        let swapped = DECK.replace("General Kudro of Drannith", "Woodland Druid");
        let other = checked(&swapped, &source, 3, u64::MAX)?.unwrap();
        assert_ne!(other.file_digest, zones.file_digest);
        assert!(!other.occupied.contains(&KUDRO));
        assert!(checked(DECK, &source, 2, u64::MAX).is_err());
        assert!(checked(DECK, &source, 0, u64::MAX).is_err());
        assert!(checked(&DECK.replace("1 Forest", "2 Forest"), &source, 3, u64::MAX).is_err());
        Ok(())
    }

    #[test]
    fn zones_reject_held_out_sideboard_even_when_main_is_clean() -> Result<()> {
        let mut source = registration();
        source.main.remove(&RANGER);
        source.leaders.clear();
        let deck = "[deck:Test]\n1 Forest\n[sideboard]\n1 Norwood Ranger\n";
        assert!(checked(deck, &source, 1, 1)?.is_none());
        assert!(checked(DECK, &registration(), 3, 1).is_err());
        let valid = "# baylee deck export v1\n1 Forest\nSB: 1 Norwood Ranger\n";
        assert_eq!(
            checked(valid, &source, 1, u64::MAX)?.unwrap().occupied,
            BTreeSet::from([FOREST, RANGER])
        );
        for extra in ["Unknown row", "MB: 1 Woodland Druid"] {
            assert!(checked(&format!("{valid}{extra}\n"), &source, 1, u64::MAX).is_err());
        }
        Ok(())
    }
}
