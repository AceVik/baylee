//! Wizards' page of banned and restricted cards against what a gateway says
//! (`GET /bans`). Their verdicts come from the card feed, so this is what
//! shows that a feed, or a gateway nobody refreshed, is behind. Only read.

use anyhow::{Context, Result, anyhow, ensure};
use baylee_banlists::official::{self, Compared, FORMATS, Listed, SOURCE};
use baylee_banlists::{fetch, page};
use baylee_cardtext::{BanEntry, BansBody, FormatBans};
use std::{collections::BTreeSet, time::Duration};

#[derive(clap::Args)]
pub(super) struct Args {
    /// The gateway whose lists are checked, such as `https://gateway.example`.
    #[arg(long, value_name = "URL")]
    gateway: String,
    /// The formats to check, by key; all the page keeps without one.
    formats: Vec<String>,
}

pub(super) fn run(args: &Args) -> Result<()> {
    for key in &args.formats {
        ensure!(
            FORMATS.iter().any(|(known, _)| known == key),
            "{SOURCE} is not read for {key}"
        );
    }
    let body = bans(&args.gateway)?;
    let html = fetch::page(SOURCE).map_err(|why| anyhow!(why))?;
    let (said, differs) = report(&page::lines(&html), &body, &args.formats);
    println!("{}", said.join("\n"));
    ensure!(!differs, "the lists differ from {SOURCE}");
    Ok(())
}

fn bans(gateway: &str) -> Result<BansBody> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let url = format!("{}/bans", gateway.trim_end_matches('/'));
    agent
        .get(&url)
        .call()
        .with_context(|| format!("asking {url}"))?
        .body_mut()
        .read_json()
        .with_context(|| format!("reading {url}"))
}

/// What is to be said of each format, and whether one differs.
fn report(page: &[page::Line], body: &BansBody, only: &[String]) -> (Vec<String>, bool) {
    let mut said = Vec::new();
    let mut differs = false;
    // Every group of cards the page bans in one sentence is banned in
    // Vintage, whose list a gateway holds card by card.
    let vintage = body.formats.iter().find(|format| format.key == "vintage");
    let in_group: BTreeSet<&str> = vintage
        .iter()
        .flat_map(|format| names(&format.banned))
        .collect();
    for (key, heading) in FORMATS {
        if !only.is_empty() && !only.iter().any(|wanted| wanted == key) {
            continue;
        }
        let ours = body.formats.iter().find(|format| format.key == key);
        let (Some(theirs), Some(ours)) = (official::listed(page, heading), ours) else {
            said.push(format!("{key}: the page or the gateway has no such list"));
            differs = true;
            continue;
        };
        differs |= one(ours, &theirs, &in_group, &mut said);
    }
    (said, differs)
}

fn one(
    ours: &FormatBans,
    theirs: &Listed,
    in_group: &BTreeSet<&str>,
    said: &mut Vec<String>,
) -> bool {
    let key = &ours.key;
    let grouped = |name: &str| !theirs.groups.is_empty() && in_group.contains(name);
    // Banned in some way only: whatever we say of it, a person knows better.
    let mut cards = names(&ours.banned);
    cards.retain(|card| !theirs.remarked.iter().any(|(name, _)| name == card));
    let banned = official::compare(&theirs.banned, &cards, grouped);
    let restricted = official::compare(&theirs.restricted, &names(&ours.restricted), |_| false);
    let differs = banned.differs() || restricted.differs();
    said.push(format!(
        "{key}: {} banned and {} restricted by name on the page, {} banned by its groups; {}",
        theirs.banned.len(),
        theirs.restricted.len(),
        banned.grouped,
        if differs { "DIFFERENT" } else { "the same" }
    ));
    for (what, compared) in [("banned", &banned), ("restricted", &restricted)] {
        let Compared {
            missing,
            extra,
            misspelt,
            ..
        } = compared;
        said.extend(
            missing
                .iter()
                .map(|name| format!("  {name}: {what} on the page and not here")),
        );
        said.extend(
            extra
                .iter()
                .map(|name| format!("  {name}: {what} here and not on the page")),
        );
        said.extend(
            misspelt
                .iter()
                .map(|(page, card)| format!("  the page writes {page:?} for {card}")),
        );
    }
    said.extend(
        theirs
            .remarked
            .iter()
            .map(|(_, entry)| format!("  not compared: {entry}")),
    );
    differs
}

fn names(entries: &[BanEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(key: &str, banned: &[&str], restricted: &[&str]) -> FormatBans {
        let of = |names: &[&str]| {
            names
                .iter()
                .map(|name| BanEntry {
                    name: (*name).to_owned(),
                    ..BanEntry::default()
                })
                .collect()
        };
        FormatBans {
            key: key.to_owned(),
            banned: of(banned),
            restricted: of(restricted),
            ..FormatBans::default()
        }
    }

    #[test]
    fn a_report_names_what_differs_and_what_was_not_compared() {
        let lines = page::lines(
            "<h3>Standard Banned Cards</h3><ul><li>Skullclomp</li>\
             <li>Opt (only in a digital game)</li></ul>\
             <h3>Vintage Banned and Restricted Cards</h3><ul><li>All ante cards</li>\
             <li>Chaos Orb</li></ul><p>The following cards are restricted:</p>\
             <ul><li>Sol Ring</li></ul>",
        );
        let mut body = BansBody {
            formats: vec![
                format("standard", &["Skullclamp", "Opt"], &[]),
                format(
                    "vintage",
                    &["Chaos Orb", "Contract from Below"],
                    &["Sol Ring"],
                ),
            ],
            ..BansBody::default()
        };
        let only = ["standard".to_owned(), "vintage".to_owned()];
        assert_eq!(
            report(&lines, &body, &only),
            (
                vec![
                    "standard: 1 banned and 0 restricted by name on the page, 0 banned by its \
                     groups; the same"
                        .to_owned(),
                    "  the page writes \"Skullclomp\" for Skullclamp".to_owned(),
                    "  not compared: Opt (only in a digital game)".to_owned(),
                    "vintage: 1 banned and 1 restricted by name on the page, 1 banned by its \
                     groups; the same"
                        .to_owned(),
                ],
                false
            )
        );
        body.formats[0].banned[0].name = "Mind Stone".into();
        let (said, differs) = report(&lines, &body, &only[..1]);
        assert!(differs);
        assert_eq!(
            said[1..3],
            [
                "  Skullclomp: banned on the page and not here",
                "  Mind Stone: banned here and not on the page",
            ]
        );
        // A format one side lacks is a difference and no silence.
        assert!(report(&lines, &body, &["modern".to_owned()]).1);
    }
}
