//! Two fixed observation windows for each distinct card in the residual
//! main. The sampled population includes every added basic and every
//! retained card except one specified copy of the spell being considered.
//! These are unordered samples, not simulations of turns.
use super::super::draws::samples;
use super::{BTreeMap, CardIndex, Result, completed, printed_cost};
use std::collections::btree_map::Entry;

pub(in super::super) mod list;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Window {
    Outside,
    Free,
    AboveFour(u32),
    Fixed {
        value: usize,
        // Exact (favourable, possible) counts for 5+value and 6+value
        // other cards from the same N-1 physical cards.
        counts: [(u128, u128); 2],
    },
}

fn windows(rest: &BTreeMap<CardIndex, u32>, fill: [u32; 5]) -> Result<BTreeMap<CardIndex, Window>> {
    let (retained, main) = completed(rest, fill)?;
    let mut out = BTreeMap::new();
    // Different spells with the same printed cost remove one non-source
    // each. The result is reusable only for this one completed main.
    let mut costs = BTreeMap::new();
    for &id in rest.keys() {
        let window = match printed_cost(id) {
            None => Window::Outside,
            Some((_, 0)) => Window::Free,
            Some((_, value @ 5..)) => Window::AboveFour(value),
            Some((fixed, value)) => {
                let value = usize::try_from(value)?;
                match costs.entry((fixed, value)) {
                    Entry::Occupied(e) => *e.get(),
                    Entry::Vacant(e) => {
                        let counts = [
                            samples(main, 5 + value, &retained.units, fixed, value)?,
                            samples(main, 6 + value, &retained.units, fixed, value)?,
                        ];
                        *e.insert(Window::Fixed { value, counts })
                    }
                }
            }
        };
        out.insert(id, window);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Window::{AboveFour, Fixed, Free, Outside};
    use baylee_core::generated::index::{
        AZORIUS_CHARM, COMMAND_TOWER, COUNTERSPELL, FIREBALL, ISLAND, KARN_SILVER_GOLEM,
        ORNITHOPTER, SNOW_COVERED_ISLAND, SOL_RING, THOUGHT_KNOT_SEER, TUNDRA, WASTES,
    };

    pub(super) const FILL: [u32; 5] = [1, 1, 0, 0, 0];

    pub(super) fn rest(extra: CardIndex) -> BTreeMap<CardIndex, u32> {
        BTreeMap::from([
            (TUNDRA, 1),
            (extra, 1),
            (AZORIUS_CHARM, 2),
            (COUNTERSPELL, 1),
            (THOUGHT_KNOT_SEER, 1),
            (KARN_SILVER_GOLEM, 1),
            (SOL_RING, 1),
            (ORNITHOPTER, 1),
        ])
    }

    #[test]
    fn held_copy_leaves_ten_cards_including_duplicates() -> Result<()> {
        let deck = rest(WASTES);
        let rows = windows(&deck, FILL)?;
        assert!(rows.keys().eq(deck.keys()));
        // WU needs at least two of Plains, Island and Tundra. UU needs
        // Island and Tundra. Holding one Charm leaves the other available
        // as a draw with no credited mana.
        assert_eq!(
            rows[&AZORIUS_CHARM],
            Fixed {
                value: 2,
                counts: [(98, 120), (42, 45)]
            }
        );
        assert_eq!(
            rows[&COUNTERSPELL],
            Fixed {
                value: 2,
                counts: [(56, 120), (28, 45)]
            }
        );
        // Only one sample of six entirely misses the four sources.
        assert_eq!(
            rows[&SOL_RING],
            Fixed {
                value: 1,
                counts: [(209, 210), (120, 120)]
            }
        );
        assert_eq!(
            rows[&THOUGHT_KNOT_SEER],
            Fixed {
                value: 4,
                counts: [(6, 10), (1, 1)]
            }
        );
        assert_eq!(rows[&KARN_SILVER_GOLEM], AboveFour(5));
        assert_eq!(rows[&ORNITHOPTER], Free);
        assert_eq!(rows[&TUNDRA], Outside);
        Ok(())
    }

    #[test]
    fn uncredited_cards_stay_in_the_sample_and_coloured_mana_cannot_pay_c() -> Result<()> {
        for id in [
            COMMAND_TOWER,
            CardIndex::new(u32::MAX),
            FIREBALL,
            SNOW_COVERED_ISLAND,
        ] {
            let rows = windows(&rest(id), FILL)?;
            assert_eq!(rows[&id], Outside);
            assert_eq!(
                rows[&THOUGHT_KNOT_SEER],
                Fixed {
                    value: 4,
                    counts: [(0, 10), (0, 1)]
                }
            );
            if id != SNOW_COVERED_ISLAND {
                // Three credited lands leave seven possible misses.
                assert_eq!(
                    rows[&SOL_RING],
                    Fixed {
                        value: 1,
                        counts: [(203, 210), (119, 120)]
                    }
                );
            }
        }
        Ok(())
    }

    #[test]
    fn reject_hidden_basics_overflow_and_truncated_windows() {
        assert!(windows(&rest(ISLAND), FILL).is_err());
        assert!(windows(&rest(WASTES), [0, 0, 0, 0, 242]).is_err());
        assert!(windows(&rest(WASTES), [1, 0, 0, 0, 0]).is_err());
    }
}
