//! Conservative supply from the residual main after stripping ordinary
//! basics. Test each printed spell cost separately. This does not predict
//! a turn, a draw, or simultaneous payment for several spells. The
//! commander probe is separate from main-deck capacities. Neither
//! includes activation costs or alternative costs.
use super::super::{
    Result, ensure,
    lands::{BASICS, printed_cost},
};
use super::{
    AbilityDef, CardIndex, Source, TypeSet, card,
    coverage::{Coverage, coverage},
    source,
};
use baylee_core::decklimits;
use std::collections::BTreeMap;

#[cfg(test)]
pub(super) mod commanders;
#[cfg(test)]
pub(super) mod windows;

#[derive(Default, Debug, PartialEq, Eq)]
struct Retained {
    units: Vec<Source>,
    flexible: u32,
    conditional: u32,
    other_lands: u32,
    unresolved_faces: u32,
    nonlands: u32,
}

impl Retained {
    fn read(rest: &BTreeMap<CardIndex, u32>) -> Result<Self> {
        let mut r = Self::default();
        let mut total = 0;
        for (&id, &n) in rest {
            ensure!(
                n > 0 && !BASICS.contains(&id),
                "expected only retained cards"
            );
            total = decklimits::copies(total, n)?;
            let Some(def) = card(id) else {
                r.unresolved_faces += n;
                continue;
            };
            let [face] = def.faces else {
                r.unresolved_faces += n;
                continue;
            };
            if !def.is_fully_read() {
                r.unresolved_faces += n;
            } else if !face.types.contains(TypeSet::LAND) {
                r.nonlands += n;
            } else if let Some(unit) = source(id) {
                if unit.0.count_ones() > 1 {
                    r.flexible += n;
                }
                r.units
                    .extend(std::iter::repeat_n(unit, usize::try_from(n)?));
            } else if def.abilities_for_face(0).iter().any(|a| {
                matches!(
                    a,
                    AbilityDef::ActivatedConditional {
                        mana_ability: true,
                        ..
                    }
                )
            }) {
                // Even if a second ability is unconditional, keep this land
                // out of the verified single-activation supply.
                r.conditional += n;
            } else {
                // Includes tapped, dynamic and restricted production.
                r.other_lands += n;
            }
        }
        let known = u32::try_from(r.units.len())?;
        ensure!(
            known + r.conditional + r.other_lands + r.unresolved_faces + r.nonlands == total
                && r.flexible <= known
        );
        Ok(r)
    }

    /// None means the printed cost could not be represented. Unknown
    /// means the known physical copies alone could not prove coverage.
    fn capacity(&self, spell: CardIndex) -> Result<Option<Coverage>> {
        let Some((pips, value)) = printed_cost(spell) else {
            return Ok(None);
        };
        Ok(Some(coverage(&self.units, pips, usize::try_from(value)?)?))
    }
}

/// Each added basic is a single physical unit. Count the entire main,
/// including entries for which no source can be confirmed.
fn completed(rest: &BTreeMap<CardIndex, u32>, fill: [u32; 5]) -> Result<(Retained, usize)> {
    let mut retained = Retained::read(rest)?;
    let mut total = rest.values().sum::<u32>();
    for (basic, n) in BASICS.into_iter().zip(fill) {
        total = decklimits::copies(total, n)?;
        let unit = source(basic).ok_or_else(|| anyhow::anyhow!("unknown basic source"))?;
        retained
            .units
            .extend(std::iter::repeat_n(unit, usize::try_from(n)?));
    }
    Ok((retained, usize::try_from(total)?))
}

/// Check costs independently, including zero-cost spells, without
/// spending a unit across spells.
pub(in super::super) fn capacities(
    rest: &BTreeMap<CardIndex, u32>,
    fill: [u32; 5],
) -> Result<BTreeMap<CardIndex, Coverage>> {
    let (retained, _) = completed(rest, fill)?;
    let mut out = BTreeMap::new();
    for &id in rest.keys() {
        if let Some(capacity) = retained.capacity(id)? {
            out.insert(id, capacity);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Coverage::{NoCost, Reserve, Unknown};
    use baylee_core::generated::index::{
        AZORIUS_CHARM, AZORIUS_GUILDGATE, BIRDS_OF_PARADISE, COMMAND_TOWER, COUNTERSPELL,
        DELVER_OF_SECRETS, FIREBALL, GLOOMLAKE_VERGE, ISLAND, KITCHEN_FINKS, ORNITHOPTER,
        SNOW_COVERED_ISLAND, TEMPLE_OF_THE_FALSE_GOD, THOUGHT_KNOT_SEER, TUNDRA, WASTES,
    };

    #[test]
    fn one_dual_cannot_cover_white_and_blue_together() -> Result<()> {
        let one = Retained::read(&BTreeMap::from([
            (TUNDRA, 1),
            (WASTES, 1),
            (COMMAND_TOWER, 1),
        ]))?;
        assert_eq!((one.flexible, one.units.len(), one.other_lands), (1, 2, 1));
        assert_eq!(one.capacity(AZORIUS_CHARM)?, Some(Unknown));
        assert_eq!(one.capacity(COUNTERSPELL)?, Some(Unknown));
        let two = Retained::read(&BTreeMap::from([(TUNDRA, 2), (WASTES, 2)]))?;
        assert_eq!((two.flexible, two.units.len()), (2, 4));
        assert_eq!(two.capacity(AZORIUS_CHARM)?, Some(Reserve(0)));
        assert_eq!(two.capacity(COUNTERSPELL)?, Some(Reserve(0)));
        assert_eq!(two.capacity(THOUGHT_KNOT_SEER)?, Some(Reserve(0)));
        let blue = Retained::read(&BTreeMap::from([(SNOW_COVERED_ISLAND, 4)]))?;
        assert_eq!(blue.capacity(COUNTERSPELL)?, Some(Reserve(2)));
        assert_eq!(blue.capacity(THOUGHT_KNOT_SEER)?, Some(Unknown));
        assert_eq!(blue.capacity(AZORIUS_CHARM)?, Some(Unknown));
        Ok(())
    }

    #[test]
    fn expose_conditional_unknown_and_omitted_cards() -> Result<()> {
        let unknown = CardIndex::new(u32::MAX);
        let r = Retained::read(&BTreeMap::from([
            (GLOOMLAKE_VERGE, 2),
            (TEMPLE_OF_THE_FALSE_GOD, 1),
            (AZORIUS_GUILDGATE, 1),
            (COMMAND_TOWER, 1),
            (BIRDS_OF_PARADISE, 1),
            (DELVER_OF_SECRETS, 1),
            (unknown, 1),
            (COUNTERSPELL, 1),
        ]))?;
        assert_eq!(
            r,
            Retained {
                conditional: 3,
                other_lands: 2,
                nonlands: 2,
                unresolved_faces: 2,
                ..Retained::default()
            }
        );
        assert_eq!(r.capacity(COUNTERSPELL)?, Some(Unknown));
        assert_eq!(r.capacity(ORNITHOPTER)?, Some(NoCost));
        for id in [FIREBALL, KITCHEN_FINKS, DELVER_OF_SECRETS, unknown, WASTES] {
            assert_eq!(r.capacity(id)?, None);
        }
        Ok(())
    }

    #[test]
    fn reject_original_basics_and_oversized_counts() {
        for row in [(ISLAND, 1), (WASTES, 0), (TUNDRA, u32::MAX)] {
            assert!(Retained::read(&BTreeMap::from([row])).is_err());
        }
        assert!(Retained::read(&BTreeMap::from([(TUNDRA, 200), (WASTES, 51)])).is_err());
    }
}
