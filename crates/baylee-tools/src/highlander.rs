//! Read-only council check. Never follow links in the page, evaluate its
//! contents, or install a scraped list as a game rule.
use anyhow::{Context, Result, ensure};
use baylee_cards_codegen::stubgen::slug;
use regex::Regex;
use std::{collections::BTreeSet, fs, io::Read, path::Path, time::Duration};
use time::{Date, Month, OffsetDateTime};

const SOURCE: &str = "https://europeanhighlander.eu/rules/";
const MAX_BYTES: u64 = 1024 * 1024;
const SNAPSHOT: &str = "crates/cards/src/formats/highlander.rs";

type Names = BTreeSet<String>;

pub(super) fn run(root: &Path) -> Result<()> {
    let expected = snapshot(&fs::read_to_string(root.join(SNAPSHOT))?)?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let mut response = agent
        .get(SOURCE)
        .header(
            "User-Agent",
            "Baylee-Highlander/1 (+https://github.com/AceVik/baylee)",
        )
        .header("Accept", "text/html")
        .call()
        .map_err(|_| anyhow::anyhow!("could not reach {SOURCE}"))?;
    ensure!(
        response.status().as_u16() == 200,
        "unexpected response from {SOURCE}"
    );
    let mut page = String::new();
    let count = response
        .body_mut()
        .as_reader()
        .take(MAX_BYTES + 1)
        .read_to_string(&mut page)?;
    ensure!(count as u64 <= MAX_BYTES, "council page exceeds one MiB");
    let current = council(&page)?;
    let added: Vec<_> = current.difference(&expected).collect();
    let removed: Vec<_> = expected.difference(&current).collect();
    ensure!(
        added.is_empty() && removed.is_empty(),
        "review {SNAPSHOT} against {SOURCE}. New bans {added:?}, removed bans {removed:?}"
    );
    check_trials(OffsetDateTime::now_utc().date())?;
    println!("{} European Highlander bans match {SOURCE}", current.len());
    Ok(())
}

/// An unchanged page must not silently extend an expired council trial.
fn check_trials(today: Date) -> Result<()> {
    let review = Date::from_calendar_date(2027, Month::February, 15)?;
    ensure!(
        today < review,
        "review Skullclamp and Sensei's Divining Top at {SOURCE} after the {review} trials"
    );
    Ok(())
}

fn snapshot(source: &str) -> Result<Names> {
    let (_, rows) = source
        .split_once("const EUROPEAN_BANS: &[CardIndex] = &[")
        .context("missing European Highlander snapshot")?;
    let (rows, _) = rows.split_once("];").context("incomplete snapshot")?;
    let mut names = Names::new();
    for row in rows.split(',').map(str::trim).filter(|row| !row.is_empty()) {
        let name = row
            .strip_prefix("index::")
            .context("unexpected ban entry")?;
        ensure!(names.insert(name.to_owned()), "duplicate in {SNAPSHOT}");
    }
    ensure!(!names.is_empty(), "empty snapshot");
    Ok(names)
}

/// Only accept the council's known list markup. A change to a category,
/// trial or layout needs human review regardless of which cards it names.
fn council(page: &str) -> Result<Names> {
    let (_, body) = page
        .split_once(r#"<div class="euhl-banlist">"#)
        .context("missing council ban list")?;
    let (body, _) = body
        .split_once("</div>")
        .context("incomplete council ban list")?;
    let (cards, categories) = body
        .split_once("<h3>Category restrictions</h3>")
        .context("council categories changed")?;
    ensure!(
        categories.matches("<li>").count() == 3
            && categories.contains(">All ante cards</a>")
            && categories.contains(">All Conspiracy cards</a>")
            && categories.contains(">All cards that introduce stickers or Attractions</a>"),
        "review category restrictions at {SOURCE}"
    );
    let link = Regex::new(r#"^<a href=['"]https://scryfall\.com/card/[^>]+>([^<>]{1,160})</a>$"#)?;
    let mut bans = Names::new();
    let mut trials = Names::new();
    for entry in cards.split("<li>").skip(1) {
        let (entry, _) = entry
            .split_once("</li>")
            .context("unterminated council entry")?;
        let (entry, set) =
            if let Some(trial) = entry.strip_prefix(r#"<span class="euhl-trial-card">* "#) {
                (
                    trial
                        .strip_suffix("</span>")
                        .context("unrecognised trial")?,
                    &mut trials,
                )
            } else {
                (entry, &mut bans)
            };
        let capture = link.captures(entry).context("unrecognised council entry")?;
        let name = capture[1].replace("&#8217;", "'").replace("&#039;", "'");
        let key = slug(&name).to_ascii_uppercase();
        ensure!(
            !key.is_empty() && set.insert(key),
            "empty or duplicate council card"
        );
    }
    ensure!(
        trials == Names::from(["SENSEI_S_DIVINING_TOP".into(), "SKULLCLAMP".into()])
            && cards
                .matches(r#"<strong class="euhl-trial-allowed">allowed</strong>"#)
                .count()
                == trials.len()
            && cards.matches("February 15th, 2027").count() == trials.len()
            && trials.is_disjoint(&bans),
        "review trial rulings at {SOURCE}"
    );
    ensure!(
        !bans.is_empty() && bans.len() + trials.len() == cards.matches("mtg-card-link").count(),
        "incomplete council entries"
    );
    Ok(bans)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<div class="euhl-banlist">
    <strong class="euhl-trial-allowed">allowed</strong> February 15th, 2027.
    <strong class="euhl-trial-allowed">allowed</strong> February 15th, 2027.
    <ul><li><a href='https://scryfall.com/card/1' class='mtg-card-link'>Thassa&#8217;s Oracle</a></li>
    <li><span class="euhl-trial-card">* <a href='https://scryfall.com/card/2' class='mtg-card-link'>Skullclamp</a></span></li>
    <li><span class="euhl-trial-card">* <a href='https://scryfall.com/card/3' class='mtg-card-link'>Sensei&#8217;s Divining Top</a></span></li></ul>
    <h3>Category restrictions</h3>
    <ul><li><a>All ante cards</a></li><li><a>All Conspiracy cards</a></li>
    <li><a>All cards that introduce stickers or Attractions</a></li></ul></div>"#;

    #[test]
    fn excludes_the_two_allowed_trials_and_normalizes_punctuation() {
        assert_eq!(
            council(PAGE).unwrap(),
            Names::from(["THASSA_S_ORACLE".into()])
        );
        let local = snapshot(include_str!("../../cards/src/formats/highlander.rs")).unwrap();
        assert!(local.contains("THASSA_S_ORACLE"));
        assert!(!local.contains("SKULLCLAMP"));
    }

    #[test]
    fn incomplete_changed_or_unexpected_markup_requires_review() {
        for invalid in [
            PAGE.replace("</div>", ""),
            PAGE.replace("allowed", "banned"),
            PAGE.replace("2027", "2028"),
            PAGE.replace("scryfall.com", "example.com"),
            PAGE.replace("Conspiracy", "Something else"),
            PAGE.replace("<li>", "<li class='new'>"),
        ] {
            assert!(council(&invalid).is_err());
        }
    }

    #[test]
    fn an_unchanged_source_still_requires_review_when_the_trials_end() {
        assert!(check_trials(Date::from_calendar_date(2027, Month::February, 14).unwrap()).is_ok());
        assert!(
            check_trials(Date::from_calendar_date(2027, Month::February, 15).unwrap()).is_err()
        );
    }
}
