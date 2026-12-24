//! Pairwise inputs for the printed direct static subtype bonus only.
//! Each count concerns the same remaining partner slot under both options.
use super::{CardIndex, List, Orientation, direct, direction, printed_creature};
use anyhow::{Context as _, Result, ensure};

#[derive(Debug, PartialEq, Eq)]
pub struct Known {
    pub gained: usize,
    pub lost: usize,
    pub unchanged: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Axis {
    /// Absent if there is no partner with two known outcomes.
    pub known: Option<Known>,
    pub unknown: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Input {
    pub outgoing: Axis,
    pub incoming: Axis,
    /// Main-deck copies outside the printed creature denominator.
    pub excluded: usize,
}

/// Compare replacing one physical slot with either option. Gains and losses
/// describe the change from the first option to the second. The removed card
/// need not be either option. Other copies of its name remain eligible.
pub fn compare(base: &List, slot: usize, first: CardIndex, second: CardIndex) -> Result<Input> {
    ensure!(slot < base.main.len(), "missing comparison slot");
    let mut partners = base.main.clone();
    partners.remove(slot);
    let remaining = partners.len();
    partners.retain(|&id| printed_creature(id).is_some());
    let axis = |orient: Orientation| -> Result<Axis> {
        let diff = direction(&[second], Some(first), &partners, orient, direct::edge)?
            .versus_cut
            .context("missing option comparison")?;
        ensure!(diff.known_both + diff.unpaired == partners.len());
        Ok(Axis {
            known: (diff.known_both != 0).then_some(Known {
                gained: diff.gained,
                lost: diff.lost,
                unchanged: diff.unchanged,
            }),
            unknown: diff.unpaired,
        })
    };
    Ok(Input {
        outgoing: axis(|option, partner| (option, partner))?,
        incoming: axis(|option, partner| (partner, option))?,
        excluded: remaining - partners.len(),
    })
}

mod completion;
mod fixture;
pub mod pairs;
mod projection;
mod survey;

fn list(main: &[CardIndex]) -> List {
    List {
        name: String::new(),
        main: main.to_vec(),
        leaders: vec![],
    }
}

mod tests {
    use super::{Axis, Known, Result, compare, list};
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID, FOREST, GENERAL_KUDRO_OF_DRANNITH as KUDRO, NORWOOD_RANGER as RANGER,
        SHADY_INFORMANT, TRAINED_JACKAL, VETERAN_ARMORSMITH, WOODLAND_DRUID,
    };

    fn known(gained: usize, lost: usize, unchanged: usize) -> Axis {
        Axis {
            known: Some(Known {
                gained,
                lost,
                unchanged,
            }),
            unknown: 0,
        }
    }

    fn masked(unknown: usize) -> Axis {
        Axis {
            known: None,
            unknown,
        }
    }

    #[test]
    fn rank_input_keeps_both_directions_and_follows_physical_copies() -> Result<()> {
        let mut base = list(&[
            TRAINED_JACKAL,
            ELVISH_ARCHDRUID,
            WOODLAND_DRUID,
            WOODLAND_DRUID,
            FOREST,
        ]);
        let original = compare(&base, 0, RANGER, KUDRO)?;
        assert_eq!(original.outgoing, known(2, 0, 1));
        assert_eq!(original.incoming, known(0, 1, 2));
        assert_eq!(original.excluded, 1);
        base.main.reverse();
        assert_eq!(compare(&base, 4, RANGER, KUDRO)?, original);
        let reverse = compare(&base, 4, KUDRO, RANGER)?;
        assert_eq!(reverse.outgoing, known(0, 2, 1));
        assert_eq!(reverse.incoming, known(1, 0, 2));
        assert_eq!(reverse.excluded, 1);
        Ok(())
    }

    #[test]
    fn rank_input_does_not_cancel_opposing_changes_or_count_the_cut() -> Result<()> {
        let base = list(&[ELVISH_ARCHDRUID, KUDRO, TRAINED_JACKAL]);
        let mixed = compare(&base, 2, RANGER, WOODLAND_DRUID)?;
        assert_eq!(mixed.incoming, known(1, 1, 0));
        assert_eq!(mixed.outgoing, known(0, 0, 2));
        let mut copies = list(&[ELVISH_ARCHDRUID, ELVISH_ARCHDRUID, TRAINED_JACKAL]);
        copies.leaders.push(KUDRO);
        let one = compare(&copies, 0, RANGER, WOODLAND_DRUID)?;
        assert_eq!(one.incoming, known(0, 1, 1));
        copies.main.remove(1);
        let none = compare(&copies, 0, RANGER, WOODLAND_DRUID)?;
        assert_eq!(none.incoming, known(0, 0, 1));
        assert!(compare(&copies, copies.main.len(), RANGER, KUDRO).is_err());
        Ok(())
    }

    #[test]
    fn rank_input_masks_each_direction_independently_and_retains_known_ties() -> Result<()> {
        let mut base = list(&[TRAINED_JACKAL, VETERAN_ARMORSMITH]);
        // The Armorsmith is a Human recipient. Its own +0/+1 is outside
        // the supported source pattern, even for identical options.
        let mixed = compare(&base, 0, RANGER, KUDRO)?;
        assert_eq!(mixed.outgoing, known(1, 0, 0));
        assert_eq!(mixed.incoming, masked(1));
        base.main.push(ELVISH_ARCHDRUID);
        let tie = compare(&base, 0, RANGER, RANGER)?;
        assert_eq!(tie.outgoing, known(0, 0, 2));
        assert_eq!(tie.incoming.known, known(0, 0, 1).known);
        assert_eq!(tie.incoming.unknown, 1);
        let excluded = compare(&base, 0, SHADY_INFORMANT, KUDRO)?;
        for axis in [excluded.incoming, excluded.outgoing] {
            assert_eq!(axis, masked(2));
        }
        let empty = compare(&list(&[RANGER, FOREST]), 0, RANGER, KUDRO)?;
        assert_eq!(empty.excluded, 1);
        assert_eq!(empty.outgoing, masked(0));
        assert_eq!(empty.incoming, empty.outgoing);
        Ok(())
    }
}
