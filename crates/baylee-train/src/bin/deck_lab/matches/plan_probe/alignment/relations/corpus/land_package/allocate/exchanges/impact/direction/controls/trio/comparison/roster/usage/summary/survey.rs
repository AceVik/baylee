//! One opt-in survey of learning choices. Validate every registration and
//! exclusion before evaluating any exchanges. No selection or game tests.
use super::super::super::super::super::super::super::super::super::{Package, partition, prepare};
use super::super::super::super::{CardIndex, Counts, compare, strip_basics};
use super::super::super::List;
use super::{BTreeMap, BTreeSet, Count, LEARNING_TOTALS, Result, Roster, Round, ensure};
use crate::synergy::TrainingMain;

#[derive(Default)]
struct Population {
    all: Count,
    unsupported: Count,
    empty: Count,
    forced: Count,
    choice: Count,
}

impl Population {
    fn add(&mut self, package: &Package, family: u64, places: u32) -> Result<()> {
        let group = match package {
            Package::Unsupported => &mut self.unsupported,
            Package::NoSlots if places == 0 => &mut self.empty,
            Package::Forced(_) if places > 0 => &mut self.forced,
            Package::Choice(_) if places > 0 => &mut self.choice,
            _ => anyhow::bail!("unexpected learning exclusion"),
        };
        group.add(family, places);
        self.all.add(family, places);
        Ok(())
    }

    fn check(&self, name: &str, expected: (u64, usize, usize)) -> Result<()> {
        // Same strata as exchanges-01, including families repeated within
        // the constructed choices and the unsupported starter lists.
        let (empty, choice) = match name {
            "all" => (29, (14870, 677, 676)),
            "commander" => (19, (3941, 155, 155)),
            "constructed" => (7, (9818, 479, 478)),
            "highlander" => (3, (1111, 43, 43)),
            "starter_limited" => (0, (0, 0, 0)),
            _ => anyhow::bail!("unknown learning format"),
        };
        let unsupported = if matches!(name, "all" | "starter_limited") {
            (62, 5, 4)
        } else {
            (0, 0, 0)
        };
        let forced = if matches!(name, "all" | "commander") {
            (1707, 51, 51)
        } else {
            (0, 0, 0)
        };
        ensure!(self.all.totals() == expected, "{name} population changed");
        ensure!(
            self.unsupported.totals() == unsupported,
            "{name} unsupported changed"
        );
        ensure!(
            self.empty.totals() == (0, empty, empty),
            "{name} empty changed"
        );
        ensure!(self.forced.totals() == forced, "{name} forced changed");
        ensure!(self.choice.totals() == choice, "{name} choices changed");
        Ok(())
    }
}

struct Choice<'a> {
    id: &'a str,
    family: u64,
    rest: Counts,
    places: u32,
    format: &'a str,
    leaders: &'a [CardIndex],
}

fn admit<'a>(decks: &[&'a TrainingMain]) -> Result<Vec<Choice<'a>>> {
    let mut ids = BTreeSet::new();
    for deck in decks {
        let id = deck.deck_hash.as_str();
        ensure!(
            !id.is_empty() && !id.contains(char::is_whitespace) && ids.insert(id),
            "missing or repeated learning ID"
        );
    }
    ensure!(ids.len() == 762, "wrong learning registration count");
    let mut groups = BTreeMap::<&str, Population>::new();
    let mut choices = Vec::new();
    for &deck in decks {
        let format = deck.format.as_str();
        ensure!(format != "all" && LEARNING_TOTALS.iter().any(|&(name, _)| format == name));
        let (rest, places) = strip_basics(&deck.main)?;
        let package = prepare(&rest, places, format, &deck.leaders)?;
        for name in ["all", format] {
            groups
                .entry(name)
                .or_default()
                .add(&package, deck.family, places)?;
        }
        if matches!(package, Package::Choice(_)) {
            choices.push(Choice {
                id: &deck.deck_hash,
                family: deck.family,
                rest,
                places,
                format,
                leaders: &deck.leaders,
            });
        }
    }
    for (name, totals) in LEARNING_TOTALS {
        groups
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("missing {name}"))?
            .check(name, totals)?;
    }
    ensure!(choices.len() == 677);
    Ok(choices)
}

// Validate the full partition first. Expose only stripped Highlander
// choices to the sibling registration experiment, never historical fills.
pub(in super::super::super) fn highlander_choices<'a>(
    decks: &[&'a TrainingMain],
) -> Result<Vec<(&'a str, u64, Counts, u32)>> {
    let mut out = Vec::new();
    for entry in admit(decks)? {
        if entry.format == baylee_cards::formats::HIGHLANDER {
            ensure!(entry.leaders.is_empty());
            out.push((entry.id, entry.family, entry.rest, entry.places));
        }
    }
    Ok(out)
}

#[test]
#[ignore = "one descriptive trio usage survey on the pinned learning choices"]
fn learning_trio_usage() -> Result<()> {
    let learn = partition::pinned()?.learn;
    let decks: Vec<_> = learn.iter().map(|(deck, _)| deck).collect();
    let mut round = Round::new();
    for entry in admit(&decks)? {
        let list = List {
            rest: &entry.rest,
            places: entry.places,
            format: entry.format,
            leaders: entry.leaders,
        };
        let source = compare(list.rest, list.places, list.format, list.leaders)?;
        let roster = Roster::build(list, &source)?;
        round.record(entry.id, entry.family, &roster, &source)?;
    }
    let table = round.render_choices()?;
    print!("\nlearning_trio_usage\tchoice_lists\t677\n{table}");
    Ok(())
}

#[cfg(test)]
pub(in super::super::super) use tests::synthetic as synthetic_learning;

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{
        KRENKO_MOB_BOSS, LIGHTNING_BOLT, MOUNTAIN, NIV_MIZZET_PARUN, WASTES,
    };

    pub(in super::super::super::super) fn synthetic() -> Vec<TrainingMain> {
        let mut rows = Vec::new();
        for (format, n, slots, size, repeat) in [
            ("commander", 19, 0, 99, false),
            ("commander", 51, 1707, 99, false),
            ("commander", 155, 3941, 99, false),
            ("constructed", 7, 0, 60, false),
            ("constructed", 479, 9818, 60, true),
            ("highlander", 3, 0, 100, false),
            ("highlander", 43, 1111, 100, false),
            ("starter_limited", 5, 62, 60, true),
        ] {
            for i in 0..n {
                let id = rows.len();
                let places = slots / n + u32::from(i < slots % n);
                let mut main = Counts::from([(LIGHTNING_BOLT, 1), (WASTES, size - places - 1)]);
                if places > 0 {
                    main.insert(MOUNTAIN, places);
                }
                let leaders = match (format, n) {
                    ("commander", 51) => vec![KRENKO_MOB_BOSS],
                    ("commander", _) => vec![NIV_MIZZET_PARUN],
                    _ => vec![],
                };
                rows.push(TrainingMain {
                    deck_hash: format!("synthetic-{id}"),
                    family: id as u64 - u64::from(repeat && i == 1),
                    format: format.to_owned(),
                    main,
                    leaders,
                });
            }
        }
        rows
    }

    #[test]
    fn admit_all_choices_and_check_even_the_excluded_ids() -> Result<()> {
        let rows = synthetic();
        let mut decks: Vec<_> = rows.iter().collect();
        let choices = admit(&decks)?;
        assert_eq!(choices.len(), 677);
        assert_eq!(
            choices.iter().filter(|c| c.format == "commander").count(),
            155
        );
        assert!(choices.iter().all(|c| !c.rest.contains_key(&MOUNTAIN)));
        decks[761] = decks[760];
        assert!(admit(&decks).is_err());
        decks.pop();
        assert!(admit(&decks).is_err());
        Ok(())
    }

    #[test]
    fn same_population_and_slots_but_wrong_exclusion_is_rejected() -> Result<()> {
        let mut group = Population::default();
        for (family, places) in [(0, 12), (0, 12), (2, 12), (3, 13), (4, 13)] {
            group.add(&Package::Unsupported, family, places)?;
        }
        let totals = (62, 5, 4);
        group.check("starter_limited", totals)?;
        std::mem::swap(&mut group.unsupported, &mut group.forced);
        assert_eq!(group.all.totals(), totals);
        assert!(group.check("starter_limited", totals).is_err());
        Ok(())
    }
}
