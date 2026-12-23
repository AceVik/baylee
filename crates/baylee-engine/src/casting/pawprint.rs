//! Modes worth pawprints (CR 700.2i): "choose up to five {P} worth of modes".

use baylee_cards_dsl::{ModeCount, SpellMode};

/// Every choice of modes whose pawprints come to at most `choose.max`, packed
/// like [`super::repeated_mode_sets`]: those that use the most first, so the
/// choice of nothing stands last.
pub(super) fn mode_sets(modes: &[SpellMode], choose: ModeCount) -> Vec<u32> {
    fn add(modes: &[SpellMode], at: usize, left: u8, packed: u32, out: &mut Vec<(u8, u32)>) {
        let Some(mode) = modes.get(at) else {
            out.push((left, packed));
            return;
        };
        for times in (0..=left / mode.pawprints.max(1)).rev() {
            add(
                modes,
                at + 1,
                left - times * mode.pawprints,
                packed | u32::from(times) << (4 * at),
                out,
            );
        }
    }
    // Four bits hold how often one mode is chosen.
    let most = choose.max.min(15);
    let mut out = Vec::new();
    add(&modes[..modes.len().min(8)], 0, most, 0, &mut out);
    out.retain(|(left, _)| most - left >= choose.min);
    out.sort_by_key(|(left, _)| *left);
    out.into_iter().map(|(_, packed)| packed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::casting::{mode_multiplicity, repeated_mode_sets};

    #[test]
    fn the_pawprints_of_a_choice_stay_within_the_number() {
        let modes = [1, 2, 3].map(|pawprints| SpellMode {
            pawprints,
            ..SpellMode::new(&[])
        });
        let sets = repeated_mode_sets(&modes, ModeCount { min: 0, max: 5 });
        let worth = |packed: u32| -> u8 {
            (0..3)
                .map(|i| mode_multiplicity(packed, i) * modes[i].pawprints)
                .sum()
        };
        // a + 2b + 3c <= 5 has sixteen answers in whole numbers.
        assert_eq!(sets.len(), 16);
        assert_eq!(
            sets.iter().collect::<std::collections::BTreeSet<_>>().len(),
            16
        );
        assert!(sets.iter().all(|set| worth(*set) <= 5));
        assert_eq!(sets[0], 0x005, "five times the first");
        assert!(sets.contains(&0x110), "2 and 3");
        assert!(!sets.contains(&0x111), "1, 2 and 3 are six");
        assert_eq!(sets.last(), Some(&0), "nothing at all may be chosen");
        assert!(sets.windows(2).all(|pair| worth(pair[0]) >= worth(pair[1])));
    }
}
