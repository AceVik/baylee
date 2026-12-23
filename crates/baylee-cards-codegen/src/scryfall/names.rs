//! Which payloads a list of names lacks, and filling exactly those.

use super::{BULK_THRESHOLD, CodegenError, bulk_fill, fetch_exact, slug};
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::path::Path;

/// The compiled ledger by the two spellings a card is asked for in.
///
/// The pool names some two-faced cards by their **front face** ("Sheoldred")
/// where the ledger follows Scryfall and writes the whole name ("Sheoldred //
/// The True Scriptures"), so the whole name alone misses those cards. Both
/// tiers are exact rather than merely likely: no two rows share a name or a
/// front face, and no front face is also a whole name. The ledger is
/// append-only, so that is a test
/// (`a_pool_name_reaches_exactly_one_ledger_row`) rather than a measurement
/// written down once: a collision in either tier would hand a card another
/// card's payload in silence.
pub(super) struct LedgerNames {
    whole: HashMap<&'static str, &'static baylee_cards_index::Row>,
    front: HashMap<&'static str, &'static baylee_cards_index::Row>,
}

impl LedgerNames {
    pub(super) fn new() -> Self {
        let mut whole = HashMap::with_capacity(baylee_cards_index::ROWS.len());
        let mut front = HashMap::new();
        for row in &baylee_cards_index::ROWS {
            whole.insert(row.name, row);
            if let Some((face, _)) = row.name.split_once(" // ") {
                front.insert(face, row);
            }
        }
        Self { whole, front }
    }

    pub(super) fn row(&self, name: &str) -> Option<&'static baylee_cards_index::Row> {
        self.whole
            .get(name)
            .or_else(|| self.front.get(name))
            .copied()
    }

    /// [`Self::row`] for a name out of a list. Scryfall names a reversible
    /// card `A // A`, the ledger `A`.
    fn listed_row(&self, name: &str) -> Option<&'static baylee_cards_index::Row> {
        self.row(name).or_else(|| {
            let (front, back) = name.split_once(" // ")?;
            (front == back).then(|| self.row(front))?
        })
    }
}

/// The names of `names` with no payload in `cache_dir`.
pub(super) fn missing<'n>(names: &'n [String], cache_dir: &Path) -> Vec<&'n String> {
    names
        .iter()
        .filter(|name| !cache_dir.join(format!("{}.json", slug(name))).exists())
        .collect()
}

/// The payloads one bulk download is to write: ledger `oracle_id` to the name
/// its file is kept under. `None` when too few of `names` are missing for the
/// download to be worth it, or the ledger knows none of them.
pub(super) fn choose_for_bulk<'n>(
    names: &'n [String],
    cache_dir: &Path,
    refetch: bool,
) -> Option<HashMap<&'static str, &'n str>> {
    let missing = if refetch {
        names.iter().collect()
    } else {
        missing(names, cache_dir)
    };
    if missing.len() < BULK_THRESHOLD {
        return None;
    }
    let ledger = LedgerNames::new();
    let wanted: HashMap<_, _> = missing
        .into_iter()
        .filter_map(|name| Some((ledger.row(name)?.oracle_id, name.as_str())))
        .collect();
    (!wanted.is_empty()).then_some(wanted)
}

/// The cards a name list asks for: one name per line, a two-faced card as
/// `A // B` or by its front face. Blank lines and `#` lines are skipped.
///
/// A name the ledger knows comes back as the ledger writes it, so both
/// spellings of a two-faced card are one card, kept under the whole name,
/// which is the name `xtask batch` asks for. Any other name stays as written.
#[must_use]
pub fn listed_names(text: &str) -> Vec<String> {
    let ledger = LedgerNames::new();
    let mut seen = BTreeSet::new();
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| ledger.listed_row(line).map_or(line, |row| row.name))
        .filter(|name| seen.insert(*name))
        .map(str::to_owned)
        .collect()
}

/// What [`fill_names`] did, name by name where a person has to look.
#[derive(Debug, Default)]
pub struct NamesReport {
    /// How many cards were asked for.
    pub asked: usize,
    /// How many of them were in the cache before.
    pub held: usize,
    /// How many the bulk feed filled.
    pub from_bulk: usize,
    /// How many were fetched one at a time.
    pub singly: usize,
    /// The names Scryfall does not know.
    pub unknown: Vec<String>,
    /// How many names were left when the run stopped.
    pub left: usize,
    /// Why it stopped early: the download or the API failed.
    pub stopped: Option<CodegenError>,
}

impl fmt::Display for NamesReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} card(s) asked for: {} held before, {} from the bulk feed, {} fetched singly, \
             {} unknown to Scryfall",
            self.asked,
            self.held,
            self.from_bulk,
            self.singly,
            self.unknown.len()
        )?;
        for name in &self.unknown {
            write!(f, "\n  unknown: {name}")?;
        }
        if let Some(error) = &self.stopped {
            write!(f, "\nstopped with {} card(s) left: {error}", self.left)?;
        }
        Ok(())
    }
}

/// Fills the cache for exactly `names`: the bulk feed first, then one request
/// for each card the feed lacks. What the cache holds stays as it is.
///
/// Only the exact name is asked for, because [`super::fetch_named`]'s fuzzy
/// answer to a misspelt name is another card's payload in a cache others
/// read. A name Scryfall does not know is reported and does not stop the
/// others. A failed download does stop the run: thousands of single requests
/// are not what Scryfall allows in its place.
#[must_use]
pub fn fill_names(names: &[String], agent: &ureq::Agent, cache_dir: &Path) -> NamesReport {
    fill_with(
        names,
        cache_dir,
        || bulk_fill(names, agent, cache_dir, false).map(drop),
        |name| fetch_exact(name, agent, cache_dir),
    )
}

fn fill_with(
    names: &[String],
    cache_dir: &Path,
    bulk: impl FnOnce() -> Result<(), CodegenError>,
    mut one: impl FnMut(&str) -> Result<(), CodegenError>,
) -> NamesReport {
    let before = missing(names, cache_dir).len();
    let mut report = NamesReport {
        asked: names.len(),
        held: names.len() - before,
        ..NamesReport::default()
    };
    let failed = bulk().err();
    let rest = missing(names, cache_dir);
    report.from_bulk = before - rest.len();
    report.left = rest.len();
    if failed.is_some() {
        report.stopped = failed;
        return report;
    }
    for name in rest {
        match one(name) {
            Ok(()) => report.singly += 1,
            Err(CodegenError::CardNotFound(_)) => report.unknown.push(name.clone()),
            Err(error) => {
                report.stopped = Some(error);
                return report;
            }
        }
        report.left -= 1;
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn hold(cache: &Path, name: &str) {
        fs::write(cache.join(format!("{}.json", slug(name))), "held").unwrap();
    }

    /// The first `count` ledger names, none of them two-faced.
    fn plain(count: usize) -> Vec<String> {
        baylee_cards_index::ROWS
            .iter()
            .filter(|row| !row.name.contains(" // "))
            .take(count)
            .map(|row| row.name.to_owned())
            .collect()
    }

    fn two_faced() -> &'static baylee_cards_index::Row {
        baylee_cards_index::ROWS
            .iter()
            .find(|row| row.name.contains(" // "))
            .unwrap()
    }

    fn unreachable_host(message: &str) -> CodegenError {
        CodegenError::Http {
            url: "https://example.invalid".to_owned(),
            message: message.to_owned(),
        }
    }

    #[test]
    fn the_download_is_chosen_from_fifty_missing_names_and_takes_only_those() {
        let cache = tempfile::tempdir().unwrap();
        let names = plain(BULK_THRESHOLD + 1);
        hold(cache.path(), &names[0]);

        let wanted = choose_for_bulk(&names, cache.path(), false).expect("fifty are missing");
        let mut chosen: Vec<&str> = wanted.values().copied().collect();
        let mut expected: Vec<&str> = names[1..].iter().map(String::as_str).collect();
        chosen.sort_unstable();
        expected.sort_unstable();
        assert_eq!(chosen, expected);
        for (oracle_id, name) in &wanted {
            let row = baylee_cards_index::row_by_name(name).unwrap();
            assert_eq!(row.oracle_id, *oracle_id);
        }

        hold(cache.path(), &names[1]);
        assert!(choose_for_bulk(&names, cache.path(), false).is_none());
        let all = choose_for_bulk(&names, cache.path(), true).expect("refetch takes the held too");
        assert_eq!(all.len(), names.len());
    }

    #[test]
    fn a_front_face_is_chosen_and_a_name_outside_the_ledger_is_not() {
        let cache = tempfile::tempdir().unwrap();
        let row = two_faced();
        let front = row.name.split_once(" // ").unwrap().0;
        let mut names = plain(BULK_THRESHOLD - 1);
        names.push(front.to_owned());
        names.push("No Such Card At All".to_owned());
        let wanted = choose_for_bulk(&names, cache.path(), false).unwrap();
        assert_eq!(wanted.len(), BULK_THRESHOLD);
        assert_eq!(wanted.get(row.oracle_id), Some(&front));

        let unknown: Vec<String> = (0..BULK_THRESHOLD)
            .map(|n| format!("No Such Card {n}"))
            .collect();
        assert!(choose_for_bulk(&unknown, cache.path(), false).is_none());
    }

    #[test]
    fn a_list_names_each_card_once_as_the_ledger_writes_it() {
        let row = two_faced();
        let front = row.name.split_once(" // ").unwrap().0;
        let text = format!(
            "# a note\n\n  {front}  \r\n{}\nNo Such Card\n{front}\nNo Such Card\n",
            row.name
        );
        assert_eq!(listed_names(&text), [row.name, "No Such Card"]);
    }

    #[test]
    fn a_reversible_card_is_listed_under_its_one_name() {
        let names = listed_names("Sol Ring // Sol Ring\nSol Ring // Forest\nSol Ring\n");
        assert_eq!(names, ["Sol Ring", "Sol Ring // Forest"]);
    }

    #[test]
    fn an_unknown_name_is_reported_and_the_others_are_still_filled() {
        let cache = tempfile::tempdir().unwrap();
        let names = ["Held", "Fed", "Wrong", "Asked"].map(str::to_owned);
        hold(cache.path(), "Held");
        let mut asked = Vec::new();
        let report = fill_with(
            &names,
            cache.path(),
            || {
                hold(cache.path(), "Fed");
                Ok(())
            },
            |name| {
                asked.push(name.to_owned());
                if name == "Wrong" {
                    return Err(CodegenError::CardNotFound(name.to_owned()));
                }
                hold(cache.path(), name);
                Ok(())
            },
        );
        assert_eq!(asked, ["Wrong", "Asked"]);
        assert!(report.stopped.is_none());
        assert_eq!(
            report.to_string(),
            "4 card(s) asked for: 1 held before, 1 from the bulk feed, 1 fetched singly, \
             1 unknown to Scryfall\n  unknown: Wrong"
        );
    }

    #[test]
    fn a_failed_download_asks_for_nothing_singly() {
        let cache = tempfile::tempdir().unwrap();
        let names = ["One", "Two"].map(str::to_owned);
        let report = fill_with(
            &names,
            cache.path(),
            || {
                hold(cache.path(), "One");
                Err(unreachable_host("cut off"))
            },
            |name| panic!("{name} was asked for"),
        );
        assert_eq!((report.from_bulk, report.left), (1, 1));
        assert!(
            report
                .to_string()
                .contains("stopped with 1 card(s) left: http")
        );
    }

    #[test]
    fn a_refusing_api_stops_the_run_and_the_report_keeps_what_was_found() {
        let cache = tempfile::tempdir().unwrap();
        let names = ["Wrong", "Refused", "Never"].map(str::to_owned);
        let report = fill_with(
            &names,
            cache.path(),
            || Ok(()),
            |name| match name {
                "Wrong" => Err(CodegenError::CardNotFound(name.to_owned())),
                "Refused" => Err(unreachable_host("rate limited repeatedly")),
                _ => panic!("{name} was asked for after a refusal"),
            },
        );
        assert_eq!(report.unknown, ["Wrong"]);
        assert_eq!(report.left, 2);
        assert!(report.stopped.is_some());
    }
}
