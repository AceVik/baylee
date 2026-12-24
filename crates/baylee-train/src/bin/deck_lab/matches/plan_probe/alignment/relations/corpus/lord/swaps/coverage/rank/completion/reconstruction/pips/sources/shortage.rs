//! Printed mana only in a synthetic own-seat snapshot. No game outcomes,
//! timing, cast legality, alternate costs or deck changes are inferred.
use super::super::lands::{BASICS, printed_cost};
use super::{CardIndex, Source, source};
use baylee_core::{generated::index::WASTES, ids::ObjectId};
use std::collections::BTreeSet;

mod enumerate;

#[derive(Debug, PartialEq, Eq)]
enum PrintedSupply {
    Unknown,
    TooFew(usize),
    // Missing fixed symbols in WUBRGC order, only with enough total units.
    Missing([usize; 6]),
    Covered,
}

/// Some means all available sources are accounted for. The caller must
/// establish sole control, readiness, no floating mana or modified sources
/// and no competing use. A partial list must be passed as None.
fn diagnose(spell: CardIndex, ready: Option<&[(ObjectId, CardIndex)]>) -> PrintedSupply {
    use PrintedSupply::Unknown;
    let (Some((pips, value)), Some(ready)) = (printed_cost(spell), ready) else {
        return Unknown;
    };
    let Ok(value) = usize::try_from(value) else {
        return Unknown;
    };
    let mut slots = BTreeSet::new();
    let mut available = [0usize; 6];
    for &(id, land) in ready {
        if id == ObjectId::NO_SOURCE
            || id.queued_trigger_place().is_some()
            || id.is_face_down_in_pile()
            || !slots.insert(id.slot())
            || !(BASICS.contains(&land) || land == WASTES)
        {
            return Unknown;
        }
        let Some(Source(mask)) = source(land) else {
            return Unknown;
        };
        if !mask.is_power_of_two() || mask >= 64 {
            return Unknown;
        }
        available[mask.trailing_zeros() as usize] += 1;
    }
    classify(pips, value, available)
}

fn classify(pips: [u8; 6], value: usize, available: [usize; 6]) -> PrintedSupply {
    use PrintedSupply::{Covered, Missing, TooFew, Unknown};
    let Some(total) = available.into_iter().try_fold(0usize, usize::checked_add) else {
        return Unknown;
    };
    if pips.into_iter().map(usize::from).sum::<usize>() > value {
        return Unknown;
    }
    if total < value {
        return TooFew(value - total);
    }
    let missing = std::array::from_fn(|i| usize::from(pips[i]).saturating_sub(available[i]));
    if missing == [0; 6] {
        Covered
    } else {
        Missing(missing)
    }
}

#[test]
fn separate_total_shortage_from_fixed_symbols() {
    use PrintedSupply::{Covered, Missing, TooFew};
    use baylee_core::generated::index::{
        FOREST, GRIZZLY_BEARS, ISLAND, KALONIAN_TUSKER, ORNITHOPTER, SPATIAL_CONTORTION,
    };
    let a = ObjectId::new(1, 0);
    let b = ObjectId::new(2, 0);
    let one = [(a, ISLAND)];
    let mix = [(a, ISLAND), (b, FOREST)];
    assert_eq!(diagnose(ORNITHOPTER, Some(&[])), Covered);
    assert_eq!(diagnose(GRIZZLY_BEARS, Some(&[])), TooFew(2));
    assert_eq!(diagnose(GRIZZLY_BEARS, Some(&one)), TooFew(1));
    assert_eq!(diagnose(GRIZZLY_BEARS, Some(&mix)), Covered);
    assert_eq!(
        diagnose(KALONIAN_TUSKER, Some(&mix)),
        Missing([0, 0, 0, 0, 1, 0])
    );
    assert_eq!(
        diagnose(KALONIAN_TUSKER, Some(&[(a, ISLAND), (b, ISLAND)])),
        Missing([0, 0, 0, 0, 2, 0])
    );
    assert_eq!(
        diagnose(KALONIAN_TUSKER, Some(&[(b, FOREST), (a, FOREST)])),
        Covered
    );
    assert_eq!(
        diagnose(SPATIAL_CONTORTION, Some(&mix)),
        Missing([0, 0, 0, 0, 0, 1])
    );
    assert_eq!(
        diagnose(SPATIAL_CONTORTION, Some(&[(a, WASTES), (b, FOREST)])),
        Covered
    );
}

#[test]
fn uncertain_or_conflicting_sources_never_diagnose_a_shortage() {
    use PrintedSupply::Unknown;
    use baylee_core::generated::index::{FOREST, GRIZZLY_BEARS, HANGARBACK_WALKER, ISLAND, TUNDRA};
    let a = ObjectId::new(1, 0);
    assert_eq!(diagnose(HANGARBACK_WALKER, Some(&[])), Unknown);
    assert_eq!(diagnose(FOREST, Some(&[])), Unknown);
    assert_eq!(diagnose(GRIZZLY_BEARS, None), Unknown);
    assert_eq!(diagnose(GRIZZLY_BEARS, Some(&[(a, TUNDRA)])), Unknown);
    for other in [
        a,
        a.bumped(),
        ObjectId::NO_SOURCE,
        ObjectId::queued_trigger(2),
        ObjectId::face_down_in_pile(0),
    ] {
        assert_eq!(
            diagnose(GRIZZLY_BEARS, Some(&[(a, FOREST), (other, ISLAND)])),
            Unknown
        );
    }
}
