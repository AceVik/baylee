//! Compare candidates with the same two residual cards. A difference
//! between two known filters does not imply full menu support.
use super::{CardIndex, Links, ManaCost, links};
use std::collections::BTreeMap;

mod menu;
pub(crate) use menu::sacrifice_contrasts;

#[derive(Default, Debug, PartialEq, Eq)]
struct Contrast {
    pair: bool,
    full: bool,
}

#[derive(Clone, Copy)]
enum Slot {
    Source,
    Outlet,
    Observer,
}

impl Slot {
    fn fill(self, option: CardIndex, [a, b]: [CardIndex; 2]) -> [CardIndex; 3] {
        match self {
            Self::Source => [option, a, b],
            Self::Outlet => [a, option, b],
            Self::Observer => [a, b, option],
        }
    }
}

/// Input options are distinct and absent from the residual deck. The
/// answer and donor frequencies are never arguments. Compare only within
/// one exact printed mana requirement, including for different outlets.
fn compare_into(
    slot: Slot,
    partners: [CardIndex; 2],
    options: &[CardIndex],
    directions: &mut [[bool; 2]],
) -> [Contrast; 2] {
    assert_eq!(directions.len(), options.len());
    let mut free = [Vec::new(), Vec::new()];
    let mut paid = BTreeMap::<String, [Vec<usize>; 2]>::new();
    for (i, &option) in options.iter().enumerate() {
        let Some(link) = links(slot.fill(option, partners)) else {
            continue;
        };
        if let Some(hit) = Links::compatible(link) {
            free[usize::from(hit)].push(i);
        }
        if let Some((cost, filter)) = link.paid
            && let Some(hit) = link.compatible_with(filter)
        {
            debug_assert_ne!(cost, ManaCost::ZERO);
            paid.entry(cost.to_string()).or_default()[usize::from(hit)].push(i);
        }
    }
    let mut results = [Contrast::default(), Contrast::default()];
    for (channel, sides) in std::iter::once((0, free)).chain(paid.into_values().map(|n| (1, n))) {
        if sides.iter().any(Vec::is_empty) {
            continue;
        }
        results[channel].pair = true;
        results[channel].full |= sides[0].len() + sides[1].len() == options.len();
        // The opposite must exist for this exact payment and these
        // two partners. Only then pool directions across comparisons.
        for (side, indices) in sides.into_iter().enumerate() {
            for i in indices {
                directions[i][side] = true;
            }
        }
    }
    results
}

#[test]
fn contrast_requires_a_shared_pair_and_preserves_partial_coverage() {
    fn compare(slot: Slot, partners: [CardIndex; 2], options: &[CardIndex]) -> [Contrast; 2] {
        compare_into(
            slot,
            partners,
            options,
            &mut vec![[false; 2]; options.len()],
        )
    }
    use baylee_core::generated::index::{
        ATOG, BLOOD_ARTIST, CORRUPTED_HARVESTER, GOBLIN_INSTIGATOR, JOEL_RESOLUTE_SURVIVOR,
        MIDNIGHT_REAPER, SAILOR_OF_MEANS, VISCERA_SEER,
    };
    let full = || Contrast {
        pair: true,
        full: true,
    };
    let partial = || Contrast {
        pair: true,
        full: false,
    };
    let none = Contrast::default;
    for (outlet, paid) in [(VISCERA_SEER, false), (CORRUPTED_HARVESTER, true)] {
        let channel = usize::from(paid);
        let sources = compare(
            Slot::Source,
            [outlet, BLOOD_ARTIST],
            &[GOBLIN_INSTIGATOR, SAILOR_OF_MEANS],
        );
        assert_eq!(sources[channel], full());
        assert_eq!(sources[1 - channel], none());
        for observers in [
            [BLOOD_ARTIST, MIDNIGHT_REAPER, JOEL_RESOLUTE_SURVIVOR],
            [MIDNIGHT_REAPER, JOEL_RESOLUTE_SURVIVOR, BLOOD_ARTIST],
        ] {
            let hits = compare(Slot::Observer, [GOBLIN_INSTIGATOR, outlet], &observers);
            assert_eq!(hits[channel], partial());
            assert_eq!(hits[1 - channel], none());
        }
        assert_eq!(
            compare(
                Slot::Observer,
                [GOBLIN_INSTIGATOR, outlet],
                &[BLOOD_ARTIST, JOEL_RESOLUTE_SURVIVOR]
            ),
            [none(), none()]
        );
    }
    let partners = [GOBLIN_INSTIGATOR, BLOOD_ARTIST];
    assert_eq!(
        compare(Slot::Outlet, partners, &[ATOG, CORRUPTED_HARVESTER]),
        [none(), none()]
    );
    assert_eq!(
        compare(Slot::Outlet, partners, &[ATOG, VISCERA_SEER]),
        [full(), none()]
    );
}
