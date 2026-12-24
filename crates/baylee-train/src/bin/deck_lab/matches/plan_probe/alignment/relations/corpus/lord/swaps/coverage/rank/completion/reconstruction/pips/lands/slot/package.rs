//! Synthetic whole-package inputs. The caller supplies only the remaining
//! cards and the number of open slots. Shape checks omit set and ban lists.
use super::{BASICS, CardIndex, Counts, Main, Result, Shape, Slot, ensure, formats, survey};
use baylee_core::decklimits;

#[derive(Debug, PartialEq, Eq)]
enum Package {
    Unsupported,
    NoSlots,
    UnknownCard,
    WrongSize,
    InvalidRest,
    NoEligibleBasic,
    Forced(CardIndex),
    NoKnownDemand,
    Choice(Slot),
}

fn size_fits(shape: Shape, size: usize, leaders: &[CardIndex]) -> bool {
    match shape {
        Shape::Constructed => size >= formats::CONSTRUCTED_MIN,
        // The training shape has a fixed size even where a named variant differs.
        Shape::Highlander => size == formats::SINGLETON_SIZE,
        Shape::Commander => formats::limits_led_by("commander", leaders)
            .is_some_and(|limits| size == limits.main || (!limits.exact && size > limits.main)),
    }
}

fn prepare(rest: &Counts, places: u32, format: &str, leaders: &[CardIndex]) -> Result<Package> {
    let Some(shape) = survey::shape(format)? else {
        return Ok(Package::Unsupported);
    };
    ensure!(leaders.len() <= decklimits::MAX_COMMANDERS);
    let mut total = decklimits::copies(0, places)?;
    for (&card, &n) in rest {
        ensure!(
            n > 0 && !BASICS.contains(&card),
            "expected a stripped main deck"
        );
        total = decklimits::copies(total, n)?;
    }
    if rest
        .keys()
        .chain(leaders)
        .any(|&id| baylee_cards::by_index(id).is_none())
    {
        return Ok(Package::UnknownCard);
    }
    if places == 0 {
        return Ok(Package::NoSlots);
    }
    let total = usize::try_from(total)?;
    if !size_fits(shape, total + leaders.len(), leaders) {
        return Ok(Package::WrongSize);
    }

    let mut cards = Vec::with_capacity(total);
    for (&card, &n) in rest {
        cards.extend(std::iter::repeat_n(card, usize::try_from(n)?));
    }
    let kept = cards.len();
    let mut menu = Vec::new();
    let mut blocked_only_by_color = true;
    for land in BASICS {
        cards.resize(total, land);
        match formats::check(shape, &cards, leaders).as_slice() {
            [] => menu.push(land),
            [formats::Problem::OutsideIdentity { card }] if *card == land.get() => {}
            _ => blocked_only_by_color = false,
        }
        cards.truncate(kept);
    }

    let features = Main::read(rest)?;
    let demand = BASICS
        .iter()
        .zip(features.demand)
        .any(|(land, pips)| pips > 0 && menu.contains(land));
    Ok(match menu.as_slice() {
        [] if blocked_only_by_color => Package::NoEligibleBasic,
        [] => Package::InvalidRest,
        [only] => Package::Forced(*only),
        _ if !demand => Package::NoKnownDemand,
        _ => Package::Choice(Slot { features, menu }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, FOREST, ISLAND, KARN_SILVER_GOLEM, KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN,
        SNOW_COVERED_MOUNTAIN, WASTES,
    };

    #[test]
    fn hidden_distribution_cannot_change_inputs() -> Result<()> {
        fn hide(mut full: Counts) -> Result<Package> {
            let places = BASICS.iter().filter_map(|land| full.remove(land)).sum();
            prepare(&full, places, "constructed", &[])
        }
        let rest = Counts::from([
            (COUNTERSPELL, 1),
            (LIGHTNING_BOLT, 2),
            (WASTES, 15),
            (SNOW_COVERED_MOUNTAIN, 18),
        ]);
        let mut a = rest.clone();
        a.insert(FOREST, 24);
        let mut b = rest.clone();
        b.extend([(ISLAND, 12), (MOUNTAIN, 12)]);
        let result = hide(a)?;
        assert_eq!(result, hide(b)?);
        assert_eq!(result, prepare(&rest, 24, "constructed", &[])?);
        let Package::Choice(slot) = result else {
            anyhow::bail!("missing choice")
        };
        assert_eq!(slot.menu, BASICS);
        assert_eq!(slot.features.basics, [0; 5]);
        assert_eq!(slot.features.other, 33);
        assert_eq!(slot.features.demand, [0, 2, 0, 2, 0, 0]);
        assert_eq!(prepare(&rest, 23, "constructed", &[])?, Package::WrongSize);
        assert!(matches!(
            prepare(&rest, 25, "constructed", &[])?,
            Package::Choice(_)
        ));
        Ok(())
    }

    #[test]
    fn commander_shape_separates_forced_and_impossible_fills() -> Result<()> {
        let leaders = [KRENKO_MOB_BOSS];
        let red = Counts::from([(LIGHTNING_BOLT, 1), (WASTES, 1), (SNOW_COVERED_MOUNTAIN, 1)]);
        assert_eq!(
            prepare(&red, 96, "commander", &leaders)?,
            Package::Forced(MOUNTAIN)
        );
        assert_eq!(
            prepare(&red, 95, "commander", &leaders)?,
            Package::WrongSize
        );
        assert_eq!(
            prepare(&red, 97, "commander", &leaders)?,
            Package::WrongSize
        );
        let colorless = [KARN_SILVER_GOLEM];
        assert_eq!(
            prepare(&Counts::from([(WASTES, 1)]), 98, "commander", &colorless)?,
            Package::NoEligibleBasic
        );
        assert_eq!(
            prepare(&red, 96, "commander", &colorless)?,
            Package::InvalidRest
        );
        assert_eq!(prepare(&red, 97, "commander", &[])?, Package::InvalidRest);
        Ok(())
    }

    #[test]
    fn singleton_checks_the_complete_list() -> Result<()> {
        let one = Counts::from([(LIGHTNING_BOLT, 1)]);
        let two = Counts::from([(LIGHTNING_BOLT, 2)]);
        assert!(matches!(
            prepare(&one, 99, "highlander", &[])?,
            Package::Choice(_)
        ));
        assert_eq!(prepare(&one, 98, "highlander", &[])?, Package::WrongSize);
        assert_eq!(prepare(&one, 100, "highlander", &[])?, Package::WrongSize);
        assert_eq!(prepare(&two, 98, "highlander", &[])?, Package::InvalidRest);
        Ok(())
    }

    #[test]
    fn distinguish_unusable_inputs_before_scoring() -> Result<()> {
        let empty = Counts::new();
        let other = Counts::from([(WASTES, 60)]);
        let unknown = CardIndex::new(u32::MAX);
        assert_eq!(prepare(&other, 0, "constructed", &[])?, Package::NoSlots);
        assert_eq!(
            prepare(&other, 1, "constructed", &[])?,
            Package::NoKnownDemand
        );
        assert_eq!(
            prepare(&empty, 60, "starter_limited", &[])?,
            Package::Unsupported
        );
        assert_eq!(
            prepare(&empty, 99, "commander", &[unknown])?,
            Package::UnknownCard
        );
        assert_eq!(
            prepare(&Counts::from([(unknown, 1)]), 59, "constructed", &[])?,
            Package::UnknownCard
        );
        assert!(prepare(&empty, u32::MAX, "constructed", &[]).is_err());
        assert!(prepare(&other, 191, "constructed", &[]).is_err());
        for row in [(WASTES, u32::MAX), (WASTES, 0), (ISLAND, 1)] {
            assert!(prepare(&Counts::from([row]), 59, "constructed", &[]).is_err());
        }
        Ok(())
    }
}
