//! Compare a single exchange within one proposed Commander list. Keep
//! every leader separate from each main spell. No acceptance criterion.
use super::super::super::super::super::super::super::super::sources::{FirstCast, leaders};
use super::super::{Counts, Rule, assess};
use super::{CardIndex, Coverage, Direction, Result, Window, ensure};
use std::cmp::Ordering;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
enum Effect {
    Outside,
    ZeroValue,
    Measured(Direction),
}

#[derive(Debug)]
struct Contrast {
    main: BTreeMap<CardIndex, Effect>,
    command: BTreeMap<CardIndex, Effect>,
}

fn reserve(before: Coverage, after: Coverage) -> Result<Direction> {
    use Coverage::{Reserve, Unknown};
    let order = match (before, after) {
        (Reserve(a), Reserve(b)) if a.abs_diff(b) <= 1 => b.cmp(&a),
        (Unknown, Unknown) => Ordering::Equal,
        (Unknown, Reserve(0)) => Ordering::Greater,
        (Reserve(0), Unknown) => Ordering::Less,
        _ => anyhow::bail!("inconsistent single-land capacity change"),
    };
    let mut result = Direction::Unchanged;
    result.include(order);
    Ok(result)
}

fn leader_effect(before: FirstCast, after: FirstCast) -> Result<Effect> {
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
        ) if a == b => Effect::Measured(reserve(x, y)?),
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
        ) if a == b => {
            let mut direction = reserve(x, y)?;
            direction.windows(first, second)?;
            Effect::Measured(direction)
        }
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
    let mut main = BTreeMap::new();
    for (&id, &window) in &report.windows {
        let mut direction = match alt.changes.get(&id) {
            Some(change) => reserve(change.before, change.after)?,
            None => Direction::Unchanged,
        };
        // assess has already verified that costs, classes and denominators
        // match and that the population is identical for this exchange.
        let effect = match window {
            Window::Outside => Effect::Outside,
            Window::Free => Effect::ZeroValue,
            Window::AboveFour(_) => Effect::Measured(direction),
            Window::Fixed { counts, .. } => {
                let Window::Fixed { counts: after, .. } = alt.windows[&id] else {
                    anyhow::bail!("missing matching main window")
                };
                direction.windows(counts, after)?;
                Effect::Measured(direction)
            }
        };
        main.insert(id, effect);
    }
    let before = leaders(rest, report.fill, command)?;
    let after = leaders(rest, alt.exchange.fill, command)?;
    ensure!(before.keys().eq(after.keys()));
    let mut changes = BTreeMap::new();
    for (id, row) in before {
        changes.insert(id, leader_effect(row, after[&id])?);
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
    assert_eq!(result.main[&WHITE], Effect::Measured(Direction::Gain));
    assert_eq!(result.main[&WASTES], Effect::Outside);
    assert_eq!(result.command[&KUDRO], Effect::Measured(Direction::Loss));
    assert!(compare(MOUNTAIN).is_err());
    assert!(compare(SWAMP).is_err());
    Ok(())
}
