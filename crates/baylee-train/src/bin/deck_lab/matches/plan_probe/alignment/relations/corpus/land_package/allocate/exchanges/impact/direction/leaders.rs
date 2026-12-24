//! Compare a single exchange within one proposed Commander list. Keep
//! every leader separate from each main spell. The synthetic decision
//! experiment is separate from the comparison and the surveys.
use super::super::super::super::super::super::super::super::sources::{
    FirstCast, leaders, leaders_extended,
};
use super::super::{Alternative, Counts, Report, Rule, assess};
use super::{CardIndex, Coverage, Direction, Result, Window, ensure};
use std::cmp::Ordering;
use std::collections::BTreeMap;

#[cfg(test)]
mod batch;
#[cfg(test)]
mod conflicts;
#[cfg(test)]
mod decision;
#[cfg(test)]
mod magnitude;
mod windows;

use windows::Draws;

#[derive(Debug, PartialEq, Eq)]
enum Effect<D = Direction> {
    Outside,
    ZeroValue,
    // No draw windows for costs beyond the probe's scope. None means neither set
    // of recognized sources proves the printed payment possible.
    StaticOnly(Option<Ordering>),
    Unconfirmed,
    Measured { reserve: Ordering, draws: D },
}

#[derive(Debug, PartialEq, Eq)]
struct Contrast<D = Direction> {
    main: BTreeMap<CardIndex, Effect<D>>,
    command: BTreeMap<CardIndex, Effect<D>>,
}

fn reserve(before: Coverage, after: Coverage) -> Result<Option<Ordering>> {
    use Coverage::{Reserve, Unknown};
    let order = match (before, after) {
        (Reserve(a), Reserve(b)) if a.abs_diff(b) <= 1 => b.cmp(&a),
        (Unknown, Unknown) => return Ok(None),
        (Unknown, Reserve(0)) => Ordering::Greater,
        (Reserve(0), Unknown) => Ordering::Less,
        _ => anyhow::bail!("inconsistent single-land capacity change"),
    };
    Ok(Some(order))
}

fn sampled(
    before: Coverage,
    after: Coverage,
    first: [(u128, u128); 2],
    second: [(u128, u128); 2],
) -> Result<Effect<Draws>> {
    let draws = Draws::read(first, second)?;
    for (capacity, counts) in [(before, first), (after, second)] {
        let feasible = matches!(capacity, Coverage::Reserve(_));
        ensure!(counts.into_iter().all(|(hits, _)| (hits > 0) == feasible));
    }
    Ok(match reserve(before, after)? {
        Some(reserve) => Effect::Measured { reserve, draws },
        None => Effect::Unconfirmed,
    })
}

type Sampler<D> = fn(Coverage, Coverage, [(u128, u128); 2], [(u128, u128); 2]) -> Result<Effect<D>>;
type Casts = BTreeMap<CardIndex, FirstCast>;
type CommanderProbe = fn(&Counts, [u32; 5], &[CardIndex]) -> Result<Casts>;

fn leader_effect<D>(before: FirstCast, after: FirstCast, sample: Sampler<D>) -> Result<Effect<D>> {
    use FirstCast::{AboveFour, Fixed, Outside, ZeroValue};
    Ok(match (before, after) {
        (Outside, Outside) => Effect::Outside,
        (ZeroValue, ZeroValue) => Effect::ZeroValue,
        (
            AboveFour {
                value: a,
                capacity: x,
            },
            AboveFour {
                value: b,
                capacity: y,
            },
        ) if a == b => Effect::StaticOnly(reserve(x, y)?),
        (
            Fixed {
                value: a,
                capacity: x,
                counts: first,
            },
            Fixed {
                value: b,
                capacity: y,
                counts: second,
            },
        ) if a == b => sample(x, y, first, second)?,
        _ => anyhow::bail!("leader cost changed"),
    })
}

fn contrast(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    rule: Rule,
    removed: CardIndex,
    added: CardIndex,
) -> Result<Contrast> {
    let report = assess(rest, places, "commander", command, rule)?
        .ok_or_else(|| anyhow::anyhow!("no starting proposal"))?;
    let alt = report
        .alternatives
        .iter()
        .find(|a| a.exchange.removed == removed && a.exchange.added == added)
        .ok_or_else(|| anyhow::anyhow!("not an available exchange"))?;
    let before = leaders(rest, report.fill, command)?;
    compare(rest, places, command, &report, alt, &before)
}

fn compare(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    report: &Report,
    alt: &Alternative,
    before: &BTreeMap<CardIndex, FirstCast>,
) -> Result<Contrast> {
    Ok(compare_windows(rest, places, command, report, alt, before)?.folded())
}

fn compare_windows(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    report: &Report,
    alt: &Alternative,
    before: &BTreeMap<CardIndex, FirstCast>,
) -> Result<Contrast<Draws>> {
    compare_using(rest, places, command, report, alt, before, sampled)
}

fn compare_using<D>(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    report: &Report,
    alt: &Alternative,
    before: &BTreeMap<CardIndex, FirstCast>,
    sample: Sampler<D>,
) -> Result<Contrast<D>> {
    let after = leaders(rest, alt.exchange.fill, command)?;
    compare_casts(rest, places, command, report, alt, (before, &after), sample)
}

fn compare_casts<D>(
    rest: &Counts,
    places: u32,
    command: &[CardIndex],
    report: &Report,
    alt: &Alternative,
    (before, after): (&Casts, &Casts),
    sample: Sampler<D>,
) -> Result<Contrast<D>> {
    let mut main = BTreeMap::new();
    for (&id, &window) in &report.windows {
        let payment = || {
            let before = report.base[&id];
            let after = alt.changes.get(&id).map_or(before, |change| change.after);
            (before, after)
        };
        // assess has already verified that costs, classes and denominators
        // match and that the population is identical for this exchange.
        let effect = match window {
            Window::Outside => Effect::Outside,
            Window::Free => Effect::ZeroValue,
            Window::AboveFour(_) => {
                let (x, y) = payment();
                Effect::StaticOnly(reserve(x, y)?)
            }
            Window::Fixed { counts, .. } => {
                let Window::Fixed { counts: after, .. } = alt.windows[&id] else {
                    anyhow::bail!("missing matching main window")
                };
                let (x, y) = payment();
                sample(x, y, counts, after)?
            }
        };
        main.insert(id, effect);
    }
    ensure!(before.keys().eq(after.keys()));
    let mut changes = BTreeMap::new();
    for (&id, &row) in before {
        changes.insert(id, leader_effect(row, after[&id], sample)?);
    }
    // Effects are keyed by identity. Count physical cards independently,
    // including the open slots and all retained copies of the same name.
    ensure!(main.keys().eq(rest.keys()));
    ensure!(changes.len() == command.len() && command.iter().all(|id| changes.contains_key(id)));
    let retained = main.keys().map(|id| rest[id]).sum::<u32>();
    for fill in [report.fill, alt.exchange.fill] {
        ensure!(retained + fill.iter().sum::<u32>() == rest.values().sum::<u32>() + places);
    }
    Ok(Contrast {
        main,
        command: changes,
    })
}

#[test]
fn removing_the_only_black_source_helps_white_spell_but_hurts_commander() -> Result<()> {
    use baylee_core::generated::index::{
        GENERAL_KUDRO_OF_DRANNITH as KUDRO, MOUNTAIN, PLAINS, SWAMP, SWORDS_TO_PLOWSHARES as WHITE,
        WASTES,
    };
    let rest = Counts::from([(WHITE, 1), (WASTES, 96)]);
    let compare = |to| contrast(&rest, 2, &[KUDRO], Rule::Even, SWAMP, to);
    let result = compare(PLAINS)?;
    assert_eq!(
        result.main[&WHITE],
        Effect::Measured {
            reserve: Ordering::Greater,
            draws: Direction::Gain
        }
    );
    assert_eq!(result.main[&WASTES], Effect::Outside);
    assert_eq!(
        result.command[&KUDRO],
        Effect::Measured {
            reserve: Ordering::Less,
            draws: Direction::Loss
        }
    );
    assert!(compare(MOUNTAIN).is_err());
    assert!(compare(SWAMP).is_err());
    Ok(())
}

#[test]
fn two_missing_payments_do_not_prove_a_neutral_exchange() -> Result<()> {
    use baylee_core::generated::index::{
        GENERAL_KUDRO_OF_DRANNITH as KUDRO, PLAINS, SWAMP, VINDICATE, WASTES,
    };
    let rest = Counts::from([(VINDICATE, 1), (WASTES, 97)]);
    let result = contrast(&rest, 1, &[KUDRO], Rule::Even, PLAINS, SWAMP)?;
    assert_eq!(result.main[&VINDICATE], Effect::Unconfirmed);
    assert_eq!(result.command[&KUDRO], Effect::Unconfirmed);
    Ok(())
}

#[test]
fn static_only_costs_keep_the_difference_between_equal_and_unknown() -> Result<()> {
    use baylee_core::generated::index::{
        COUNTERSPELL, ISLAND, KARN_SILVER_GOLEM as KARN, MOUNTAIN, NIV_MIZZET_PARUN as NIV,
        THOUGHT_KNOT_SEER as SEER, WASTES,
    };
    let rest = Counts::from([(COUNTERSPELL, 1), (KARN, 1), (SEER, 1), (WASTES, 94)]);
    let result = contrast(&rest, 2, &[NIV], Rule::Even, ISLAND, MOUNTAIN)?;
    assert_eq!(result.command[&NIV], Effect::StaticOnly(None));
    assert_eq!(result.main[&COUNTERSPELL], Effect::Unconfirmed);
    assert_eq!(
        result.main[&KARN],
        Effect::StaticOnly(Some(Ordering::Equal))
    );
    assert_eq!(
        result.main[&SEER],
        Effect::Measured {
            reserve: Ordering::Equal,
            draws: Direction::Unchanged
        }
    );
    Ok(())
}

#[test]
fn unchanged_white_constraint_can_hide_better_blue_draws() -> Result<()> {
    use baylee_core::generated::index::{
        AZORIUS_CHARM as CHARM, ISLAND, MOUNTAIN, TOLABOW_LOCH_RASCAL as TOLABOW, WASTES,
    };
    let rest = Counts::from([(CHARM, 1), (WASTES, 93)]);
    let result = contrast(&rest, 5, &[TOLABOW], Rule::Even, MOUNTAIN, ISLAND)?;
    assert_eq!(
        result.main[&CHARM],
        Effect::Measured {
            reserve: Ordering::Equal,
            draws: Direction::Gain
        }
    );
    assert_eq!(
        result.command[&TOLABOW],
        Effect::Measured {
            reserve: Ordering::Greater,
            draws: Direction::Gain
        }
    );
    // With Charm set aside, each additional hit includes the Plains
    // and the new Island but excludes the original Island. The rest
    // of the sample is drawn from 98 - 3 physical copies.
    let report = assess(&rest, 5, "commander", &[TOLABOW], Rule::Even)?.unwrap();
    let swap = report
        .alternatives
        .iter()
        .find(|alt| alt.exchange.removed == MOUNTAIN && alt.exchange.added == ISLAND)
        .unwrap();
    let (Window::Fixed { counts: old, .. }, Window::Fixed { counts: new, .. }) =
        (report.windows[&CHARM], swap.windows[&CHARM])
    else {
        anyhow::bail!("missing Charm windows")
    };
    let choose_five = 95_u128 * 94 * 93 * 92 * 91 / 120;
    let choose_six = choose_five * 90 / 6;
    for ((before, after), extra) in old.into_iter().zip(new).zip([choose_five, choose_six]) {
        assert_eq!(after, (before.0 + extra, before.1));
    }
    Ok(())
}

#[test]
fn losing_the_third_island_hurts_a_six_mana_leader_despite_a_red_gain() -> Result<()> {
    use baylee_core::generated::index::{
        COUNTERSPELL, ISLAND, LIGHTNING_BOLT as BOLT, MOUNTAIN, NIV_MIZZET_PARUN as NIV, WASTES,
    };
    let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 91)]);
    let result = contrast(&rest, 6, &[NIV], Rule::Even, ISLAND, MOUNTAIN)?;
    assert_eq!(
        result.command[&NIV],
        Effect::StaticOnly(Some(Ordering::Less))
    );
    assert_eq!(
        result.main[&COUNTERSPELL],
        Effect::Measured {
            reserve: Ordering::Less,
            draws: Direction::Loss
        }
    );
    assert_eq!(
        result.main[&BOLT],
        Effect::Measured {
            reserve: Ordering::Greater,
            draws: Direction::Gain
        }
    );
    Ok(())
}
