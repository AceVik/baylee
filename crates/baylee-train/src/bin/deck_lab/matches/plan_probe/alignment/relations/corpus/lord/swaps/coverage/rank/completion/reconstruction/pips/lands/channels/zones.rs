//! Symbol presence in the stripped main and in the command zone.
//! The caller can count a proposed basic allocation after this inventory
//! is frozen. There is no access to the original basic counts or deck ID.
use super::super::{BASICS, BTreeMap, Main, Result, ensure};
use super::{BTreeSet, CardIndex, OtherDemand, inspect};
use baylee_core::decklimits;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Reason {
    Fixed,
    OtherPrinted,
    Alternative,
    Optional,
    Activated,
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Zone {
    // WUBRG followed by explicit colourless. A repeated symbol or a
    // repeated card doesn't add another reason for a given colour.
    reasons: [BTreeSet<Reason>; 6],
    copies: u32,
    unresolved: u32,
}

impl Zone {
    fn record(&mut self, id: CardIndex, copies: u32) -> Result<()> {
        ensure!(
            copies > 0 && !BASICS.contains(&id),
            "expected a stripped deck"
        );
        self.copies = decklimits::copies(self.copies, copies)?;
        let Some(costs) = inspect(id) else {
            self.unresolved += copies;
            return Ok(());
        };
        let printed = if costs.fixed.is_some() {
            Reason::Fixed
        } else {
            Reason::OtherPrinted
        };
        for (reason, symbols) in [
            (printed, costs.printed),
            (Reason::Alternative, costs.alternate.symbols),
            (Reason::Optional, costs.optional.symbols),
            (Reason::Activated, costs.activation.symbols),
        ] {
            for (bucket, present) in self.reasons.iter_mut().zip(symbols.present) {
                if present {
                    bucket.insert(reason);
                }
            }
        }
        Ok(())
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(in super::super) struct Inventory {
    main: Zone,
    leaders: Zone,
}

/// Disjoint counts of basic places. The last four fields partition the
/// places without a fixed printed main symbol. Absence of a symbol in
/// the inspected channels is not evidence that a basic is useless.
#[derive(Default, Debug, PartialEq, Eq)]
pub(in super::super) struct Places {
    pub(in super::super) fixed_main: u32,
    pub(in super::super) main_only: u32,
    pub(in super::super) leaders_only: u32,
    pub(in super::super) both: u32,
    pub(in super::super) unobserved: u32,
}

impl Inventory {
    fn basic_index(land: CardIndex) -> Result<usize> {
        BASICS
            .iter()
            .position(|&id| id == land)
            .ok_or_else(|| anyhow::anyhow!("expected an ordinary basic"))
    }

    pub(in super::super) fn fixed_in_main(&self, land: CardIndex) -> Result<bool> {
        Ok(self.main.reasons[Self::basic_index(land)?].contains(&Reason::Fixed))
    }

    /// Check the color even if fixed main symbols already use it.
    /// The disjoint reporting buckets in `count` intentionally give
    /// those symbols precedence and cannot answer this question.
    pub(in super::super) fn other_demand(&self, land: CardIndex) -> Result<OtherDemand> {
        let i = Self::basic_index(land)?;
        if !self.leaders.reasons[i].is_empty()
            || self.main.reasons[i].iter().any(|r| *r != Reason::Fixed)
        {
            return Ok(OtherDemand::Observed);
        }
        if self.main.unresolved > 0 || self.leaders.unresolved > 0 {
            return Ok(OtherDemand::Unresolved);
        }
        Ok(OtherDemand::NotObserved)
    }

    pub(in super::super) fn read(
        rest: &BTreeMap<CardIndex, u32>,
        leaders: &[CardIndex],
    ) -> Result<Self> {
        ensure!(leaders.len() <= decklimits::MAX_COMMANDERS);
        let mut out = Self::default();
        for (&id, &n) in rest {
            out.main.record(id, n)?;
        }
        for &id in leaders {
            out.leaders.record(id, 1)?;
        }
        // Keep the already measured fixed-symbol criterion exact even
        // when a card also has a cheaper route.
        for (reasons, demand) in out.main.reasons.iter().zip(Main::read(rest)?.demand) {
            ensure!(reasons.contains(&Reason::Fixed) == (demand > 0));
        }
        Ok(out)
    }

    pub(in super::super) fn count(&self, fill: [u32; 5]) -> Result<Places> {
        let mut total = self.main.copies;
        let mut places = Places::default();
        for (color, n) in fill.into_iter().enumerate() {
            total = decklimits::copies(total, n)?;
            let main = &self.main.reasons[color];
            let leaders = &self.leaders.reasons[color];
            if main.contains(&Reason::Fixed) {
                places.fixed_main += n;
                continue;
            }
            match (!main.is_empty(), !leaders.is_empty()) {
                (true, true) => places.both += n,
                (true, false) => places.main_only += n,
                (false, true) => places.leaders_only += n,
                (false, false) => places.unobserved += n,
            }
        }
        Ok(places)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Reason::{Activated, Alternative, Fixed, Optional, OtherPrinted};
    use baylee_core::generated::index::{
        BIRDS_OF_PARADISE, DELVER_OF_SECRETS, ELDRAZI_DISPLACER, FIREBALL, GITAXIAN_PROBE,
        HACKROBAT, KENRITH_THE_RETURNED_KING, KITCHEN_FINKS, LINGERING_SOULS, SPROUTING_GOBLIN,
        TUNDRA,
    };

    #[test]
    fn fixed_costs_do_not_hide_additional_color_requirements() -> Result<()> {
        use OtherDemand::{NotObserved, Observed, Unresolved};
        use baylee_core::generated::index::{
            FOREST, ISLAND, LIGHTNING_BOLT, MOUNTAIN, PLAINS, SWAMP, WASTES,
        };
        let main = BTreeMap::from([(LINGERING_SOULS, 1), (LIGHTNING_BOLT, 1)]);
        let base = Inventory::read(&main, &[])?;
        assert_eq!(base.other_demand(PLAINS)?, NotObserved);
        assert_eq!(base.other_demand(MOUNTAIN)?, NotObserved);
        assert_eq!(base.other_demand(SWAMP)?, Observed);
        assert!(base.other_demand(WASTES).is_err());
        let led = Inventory::read(&main, &[KENRITH_THE_RETURNED_KING])?;
        for id in BASICS {
            assert_eq!(led.other_demand(id)?, Observed);
        }
        let mut mixed = main;
        mixed.insert(FIREBALL, 1);
        let overlap = Inventory::read(&mixed, &[])?;
        assert_eq!(overlap.other_demand(MOUNTAIN)?, Observed);
        assert_eq!(overlap.other_demand(FOREST)?, NotObserved);
        mixed.insert(DELVER_OF_SECRETS, 1);
        let incomplete = Inventory::read(&mixed, &[])?;
        assert_eq!(incomplete.other_demand(ISLAND)?, Unresolved);
        assert_eq!(incomplete.other_demand(MOUNTAIN)?, Observed);
        let leader = Inventory::read(&BTreeMap::new(), &[CardIndex::new(u32::MAX)])?;
        assert_eq!(leader.other_demand(PLAINS)?, Unresolved);
        Ok(())
    }

    #[test]
    fn commander_and_main_overlap_without_double_counting() -> Result<()> {
        let rest = BTreeMap::from([(LINGERING_SOULS, 1), (FIREBALL, 1)]);
        let inv = Inventory::read(&rest, &[KENRITH_THE_RETURNED_KING])?;
        assert_eq!(inv.main.reasons[0], BTreeSet::from([Fixed]));
        assert_eq!(inv.main.reasons[2], BTreeSet::from([Alternative]));
        assert_eq!(inv.main.reasons[3], BTreeSet::from([OtherPrinted]));
        assert_eq!(inv.leaders.reasons[0], BTreeSet::from([Fixed, Activated]));
        for reasons in &inv.leaders.reasons[1..5] {
            assert_eq!(reasons, &BTreeSet::from([Activated]));
        }
        let fill = [2, 3, 5, 7, 11];
        assert_eq!(
            inv.count(fill)?,
            Places {
                fixed_main: 2,
                leaders_only: 14,
                both: 12,
                ..Places::default()
            }
        );
        let alone = Inventory::read(&rest, &[])?;
        assert_eq!(inv.main, alone.main);
        assert_eq!(
            alone.count(fill)?,
            Places {
                fixed_main: 2,
                main_only: 12,
                unobserved: 14,
                ..Places::default()
            }
        );
        Ok(())
    }

    #[test]
    fn repeated_copies_costs_and_symbols_only_change_presence_once() -> Result<()> {
        let mut rest = BTreeMap::from([
            (KITCHEN_FINKS, 1),
            (GITAXIAN_PROBE, 1),
            (SPROUTING_GOBLIN, 1),
            (HACKROBAT, 1),
        ]);
        let inv = Inventory::read(&rest, &[])?;
        assert_eq!(
            inv.main.reasons[4],
            BTreeSet::from([OtherPrinted, Optional])
        );
        assert_eq!(inv.main.reasons[1], BTreeSet::from([OtherPrinted]));
        assert_eq!(
            inv.main.reasons[3],
            BTreeSet::from([Fixed, Alternative, Activated])
        );
        let expected = Places {
            fixed_main: 12,
            main_only: 16,
            ..Places::default()
        };
        assert_eq!(inv.count([2, 3, 5, 7, 11])?, expected);
        rest.insert(KITCHEN_FINKS, 4);
        rest.insert(GITAXIAN_PROBE, 3);
        let more = Inventory::read(&rest, &[])?;
        assert_eq!(more.main.copies, 9);
        assert_eq!(more.main.reasons, inv.main.reasons);
        assert_eq!(more.count([2, 3, 5, 7, 11])?, expected);
        Ok(())
    }

    #[test]
    fn preserve_unknowns_and_never_treat_supply_or_colorless_as_a_basic_color() -> Result<()> {
        let unknown = CardIndex::new(u32::MAX);
        let rest = BTreeMap::from([
            (ELDRAZI_DISPLACER, 1),
            (TUNDRA, 2),
            (BIRDS_OF_PARADISE, 1),
            (DELVER_OF_SECRETS, 2),
            (unknown, 3),
        ]);
        let inv = Inventory::read(&rest, &[unknown])?;
        assert_eq!((inv.main.unresolved, inv.leaders.unresolved), (5, 1));
        assert_eq!(inv.main.reasons[5], BTreeSet::from([Activated]));
        assert_eq!(
            inv.count([2, 3, 5, 7, 11])?,
            Places {
                fixed_main: 13,
                unobserved: 15,
                ..Places::default()
            }
        );
        Ok(())
    }

    #[test]
    fn reject_hidden_basics_and_oversized_inputs() -> Result<()> {
        for row in [(BASICS[0], 1), (TUNDRA, 0), (TUNDRA, u32::MAX)] {
            assert!(Inventory::read(&BTreeMap::from([row]), &[]).is_err());
        }
        let rest = BTreeMap::from([(TUNDRA, 1)]);
        assert!(Inventory::read(&rest, &[BASICS[2]]).is_err());
        assert!(Inventory::read(&rest, &[KENRITH_THE_RETURNED_KING; 3]).is_err());
        let inv = Inventory::read(&rest, &[])?;
        assert!(inv.count([0, 0, 0, 0, decklimits::MAX_CARDS]).is_err());
        assert!(inv.count([2, u32::MAX, 0, 0, 0]).is_err());
        Ok(())
    }
}
