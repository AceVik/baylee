//! Descriptive coverage. A basic with no matching fixed printed symbol
//! can still pay abilities, alternative costs or costs of a commander.
use super::super::Main;
use super::{BASICS, CardIndex, Counts, Package, Result, Rule, checked_fill, ensure, prepare};

pub(super) mod groups;
mod supply;

#[derive(Debug, PartialEq, Eq)]
enum Observation {
    Excluded(Package),
    Forced {
        places: u32,
        without_symbol: u32,
    },
    Choice {
        places: u32,
        options: usize,
        matching: usize,
        even: u32,
        pips: u32,
        frozen: u32,
    },
}

fn without_symbol(features: &Main, fill: [u32; 5]) -> u32 {
    fill.into_iter()
        .zip(&features.demand[..5])
        .filter_map(|(n, &d)| (d == 0).then_some(n))
        .sum()
}

fn observe(rest: &Counts, places: u32, format: &str, leaders: &[CardIndex]) -> Result<Observation> {
    let package = prepare(rest, places, format, leaders)?;
    let measure = |features: &Main, rule| -> Result<u32> {
        let fill = checked_fill(&package, rest, places, format, leaders, rule)?
            .ok_or_else(|| anyhow::anyhow!("eligible list lacks fill"))?;
        Ok(without_symbol(features, fill))
    };
    Ok(match &package {
        Package::Forced(_) => {
            let features = Main::read(rest)?;
            Observation::Forced {
                places,
                without_symbol: measure(&features, Rule::Even)?,
            }
        }
        Package::Choice(slot) => {
            let matching = BASICS
                .iter()
                .zip(slot.features.demand)
                .filter(|(land, n)| *n > 0 && slot.menu.contains(land))
                .count();
            ensure!(matching > 0);
            let even = measure(&slot.features, Rule::Even)?;
            let pips = measure(&slot.features, Rule::Pips)?;
            let frozen = measure(&slot.features, Rule::Frozen)?;
            ensure!(pips == 0, "pip-only control assigned a zero-demand color");
            Observation::Choice {
                places,
                options: slot.menu.len(),
                matching,
                even,
                pips,
                frozen,
            }
        }
        _ => Observation::Excluded(package),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, FIREBALL, KARN_SILVER_GOLEM, KITCHEN_FINKS, KRENKO_MOB_BOSS, LIGHTNING_BOLT,
        ORNITHOPTER, SNOW_COVERED_MOUNTAIN, THOUGHT_KNOT_SEER, TUNDRA, WASTES,
    };

    #[test]
    fn count_only_new_places_and_only_fixed_colored_symbols() -> Result<()> {
        let rest = Counts::from([
            (COUNTERSPELL, 1),
            (LIGHTNING_BOLT, 2),
            (WASTES, 15),
            (SNOW_COVERED_MOUNTAIN, 18),
        ]);
        let expected = Observation::Choice {
            places: 24,
            options: 5,
            matching: 2,
            even: 14,
            pips: 0,
            frozen: 8,
        };
        assert_eq!(observe(&rest, 24, "constructed", &[])?, expected);
        let mut varied = rest.clone();
        varied.insert(WASTES, 10);
        for id in [
            KITCHEN_FINKS,
            FIREBALL,
            TUNDRA,
            THOUGHT_KNOT_SEER,
            ORNITHOPTER,
        ] {
            varied.insert(id, 1);
        }
        let features = Main::read(&varied)?;
        assert_eq!(features.demand, [0, 2, 0, 2, 0, 1]);
        assert_eq!(observe(&varied, 24, "constructed", &[])?, expected);
        Ok(())
    }

    #[test]
    fn forced_without_a_fixed_symbol_is_not_an_abstention() -> Result<()> {
        let red = [KRENKO_MOB_BOSS];
        for (card, without_symbol) in [(FIREBALL, 98), (WASTES, 98), (LIGHTNING_BOLT, 0)] {
            assert_eq!(
                observe(&Counts::from([(card, 1)]), 98, "commander", &red)?,
                Observation::Forced {
                    places: 98,
                    without_symbol
                }
            );
        }
        assert_eq!(
            observe(&Counts::new(), 99, "commander", &[KARN_SILVER_GOLEM])?,
            Observation::Excluded(Package::NoEligibleBasic)
        );
        Ok(())
    }

    #[test]
    fn keep_exclusion_reasons_separate() -> Result<()> {
        for id in [
            KITCHEN_FINKS,
            FIREBALL,
            TUNDRA,
            WASTES,
            THOUGHT_KNOT_SEER,
            ORNITHOPTER,
        ] {
            assert_eq!(
                observe(&Counts::from([(id, 1)]), 59, "constructed", &[])?,
                Observation::Excluded(Package::NoKnownDemand)
            );
        }
        let rest = Counts::from([(WASTES, 60)]);
        assert_eq!(
            observe(&rest, 0, "constructed", &[])?,
            Observation::Excluded(Package::NoSlots)
        );
        assert_eq!(
            observe(&rest, 1, "starter_limited", &[])?,
            Observation::Excluded(Package::Unsupported)
        );
        assert_eq!(
            observe(&rest, 1, "highlander", &[])?,
            Observation::Excluded(Package::WrongSize)
        );
        assert_eq!(
            observe(&Counts::from([(LIGHTNING_BOLT, 5)]), 55, "constructed", &[])?,
            Observation::Excluded(Package::InvalidRest)
        );
        Ok(())
    }
}
