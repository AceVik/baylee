//! The European Highlander council's page against the list this checkout
//! compiles. A gateway puts a changed list into force by itself
//! (`docs/play/banlists-and-formats.md` §"European Highlander"); this says
//! when the list a new gateway starts from is behind. Only read, never
//! installed.

use anyhow::{Context, Result, anyhow, ensure};
use baylee_banlists::council::{self, Group, List, Ruling, SOURCE};
use baylee_banlists::{fetch, page};
use baylee_cards_codegen::stubgen::slug;
use baylee_cards_index::ROWS;
use std::{collections::BTreeMap, fs, path::Path};
use time::{Date, OffsetDateTime};

const SNAPSHOT: &str = "crates/cards/src/formats/highlander.rs";

/// A card's constant and what the council says of it.
type Rulings = BTreeMap<String, String>;

pub(super) fn run(root: &Path) -> Result<()> {
    let ours = snapshot(&fs::read_to_string(root.join(SNAPSHOT))?)?;
    let html = fetch::page(SOURCE).map_err(|why| anyhow!(why))?;
    let list = read(&html)?;
    let theirs = rulings(&list)?;
    let said: Vec<String> = differences(&ours, &theirs);
    ensure!(
        said.is_empty(),
        "review {SNAPSHOT} against {SOURCE}:\n  {}",
        said.join("\n  ")
    );
    check_trials(&list, OffsetDateTime::now_utc().date())?;
    println!("{} European Highlander rulings match {SOURCE}", ours.len());
    Ok(())
}

fn read(html: &str) -> Result<List> {
    let lines = page::lines(html);
    council::section(&lines)
        .and_then(council::read)
        .map_err(|why| anyhow!("{SOURCE}: {why}"))
}

fn rulings(list: &List) -> Result<Rulings> {
    list.iter()
        .map(|(oracle_id, ruling)| {
            let row = ROWS
                .iter()
                .find(|row| row.oracle_id == oracle_id)
                .context("the reader names a card nobody knows")?;
            let said = match ruling {
                Ruling::Banned { group } => match group {
                    Group::Power => "banned".to_owned(),
                    Group::Dexterity => "banned, dexterity".to_owned(),
                    Group::Policy => "banned, policy".to_owned(),
                },
                Ruling::Trial { from, until } => format!("trial {from} to {until}"),
            };
            Ok((slug(row.name).to_ascii_uppercase(), said))
        })
        .collect()
}

fn differences(ours: &Rulings, theirs: &Rulings) -> Vec<String> {
    let word = |side: &Rulings, card: &String| {
        side.get(card)
            .map_or_else(|| "nothing".to_owned(), Clone::clone)
    };
    let mut cards: Vec<&String> = ours.keys().chain(theirs.keys()).collect();
    cards.sort_unstable();
    cards.dedup();
    cards
        .into_iter()
        .map(|card| (card, word(ours, card), word(theirs, card)))
        .filter(|(_, ours, theirs)| ours != theirs)
        .map(|(card, ours, theirs)| format!("{card}: here {ours}, there {theirs}"))
        .collect()
}

/// An unchanged page must not silently extend an expired council trial.
fn check_trials(list: &List, today: Date) -> Result<()> {
    let over = list.iter().find_map(|(_, ruling)| match ruling {
        Ruling::Trial { until, .. } if until <= today => Some(until),
        _ => None,
    });
    ensure!(
        over.is_none(),
        "a trial ended on {}: review {SOURCE}",
        over.map_or_else(String::new, |until| until.to_string())
    );
    Ok(())
}

/// The compiled list, read from its source: the registry takes minutes to
/// compile, and this only needs its names.
fn snapshot(source: &str) -> Result<Rulings> {
    let rows = |name: &str| -> Result<Vec<String>> {
        let (_, after) = source
            .split_once(&format!("pub const {name}: "))
            .with_context(|| format!("{SNAPSHOT} has no {name}"))?;
        let (_, after) = after.split_once("&[").context("no list")?;
        let (_, after) = after.split_once("&[").context("no entries")?;
        let (body, _) = after.split_once("];").context("the list does not end")?;
        Ok(body
            .split("index::")
            .skip(1)
            .map(|row| row.trim().trim_end_matches(',').to_owned())
            .collect())
    };
    let mut out = Rulings::new();
    for card in rows("EUROPEAN_BANS")? {
        ensure!(
            out.insert(card.clone(), "banned".into()).is_none(),
            "{card} is in {SNAPSHOT} twice"
        );
    }
    for (name, group) in [
        ("EUROPEAN_DEXTERITY", "dexterity"),
        ("EUROPEAN_POLICY", "policy"),
    ] {
        for card in rows(name)? {
            let said = out
                .get_mut(&card)
                .with_context(|| format!("{card} is in {name} and not banned"))?;
            *said = format!("banned, {group}");
        }
    }
    for row in rows("EUROPEAN_TRIALS")? {
        let words: Vec<&str> = row
            .split(['"', ',', '(', ')'])
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .collect();
        let [card, from, until] = words[..] else {
            anyhow::bail!("a trial in {SNAPSHOT} is not understood: {row}");
        };
        out.insert(card.to_owned(), format!("trial {from} to {until}"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Month;

    fn source() -> &'static str {
        include_str!("../../cards/src/formats/highlander.rs")
    }

    #[test]
    fn the_checkouts_list_is_read_with_its_groups_and_trials() {
        let ours = snapshot(source()).unwrap();
        for (card, said) in [
            ("THASSA_S_ORACLE", "banned"),
            ("CHAOS_ORB", "banned, dexterity"),
            ("CRUSADE", "banned, policy"),
        ] {
            assert_eq!(ours[card], said);
        }
        assert!(ours["SKULLCLAMP"].starts_with("trial 20"));
        assert!(snapshot("pub const EUROPEAN_BANS: &[CardIndex] = &[").is_err());
    }

    #[test]
    fn every_kind_of_difference_is_said() {
        let of = |rows: &[(&str, &str)]| -> Rulings {
            rows.iter()
                .map(|(card, said)| ((*card).to_owned(), (*said).to_owned()))
                .collect()
        };
        let ours = of(&[("A", "banned"), ("B", "banned"), ("C", "trial 1 to 2")]);
        let theirs = of(&[("A", "banned"), ("C", "banned"), ("D", "banned")]);
        assert_eq!(
            differences(&ours, &theirs),
            [
                "B: here banned, there nothing",
                "C: here trial 1 to 2, there banned",
                "D: here nothing, there banned",
            ]
        );
        assert_eq!(differences(&ours, &ours), Vec::<String>::new());
    }

    #[test]
    fn an_unchanged_source_still_requires_review_when_a_trial_ends() {
        let mut list = List::default();
        let day = |day| Date::from_calendar_date(2027, Month::February, day).unwrap();
        let trial = Ruling::Trial {
            from: day(1),
            until: day(15),
        };
        list.put("Skullclamp", trial).unwrap();
        assert_eq!(
            rulings(&list).unwrap()["SKULLCLAMP"],
            "trial 2027-02-01 to 2027-02-15"
        );
        assert!(check_trials(&list, day(14)).is_ok());
        assert!(check_trials(&list, day(15)).is_err());
    }
}
