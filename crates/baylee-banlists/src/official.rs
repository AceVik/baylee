//! Wizards' own page of banned and restricted cards, compared with a list
//! that came another way. Only read and only reported: a difference is for a
//! person, because the page has remarks, sentences for whole groups of cards
//! and now and then a misspelt name.

use crate::names::{card, nearly};
use crate::page::Line;
use std::collections::BTreeSet;

/// The page. It holds every format it keeps under a heading of its own.
pub const SOURCE: &str = "https://magic.wizards.com/en/banned-restricted-list";

/// The formats it is compared for: their key and their heading there.
pub const FORMATS: [(&str, &str); 7] = [
    ("standard", "Standard Banned Cards"),
    ("pioneer", "Pioneer Banned Cards"),
    ("modern", "Modern Banned Cards"),
    ("legacy", "Legacy Banned Cards"),
    ("vintage", "Vintage Banned and Restricted Cards"),
    ("pauper", "Pauper Banned Cards"),
    ("commander", "Commander Banned Cards"),
];

/// What the page says of one format.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// Cards it bans, by their name there.
    pub banned: Vec<String>,
    /// Cards it restricts.
    pub restricted: Vec<String>,
    /// Cards with a remark, which are banned only in some way, and the entry.
    pub remarked: Vec<(String, String)>,
    /// Entries for a whole group of cards.
    pub groups: Vec<String>,
}

/// The page's list for the format under `heading`, `None` without one.
#[must_use]
pub fn listed(lines: &[Line], heading: &str) -> Option<Listed> {
    let at = lines.iter().position(
        |line| matches!(line, Line::Heading(_, text) if text.eq_ignore_ascii_case(heading)),
    )?;
    let mut out = Listed::default();
    let mut restricted = false;
    for line in &lines[at + 1..] {
        match line {
            Line::Heading(..) => break,
            // "The following cards are banned:", and in one format a second
            // list after "The following cards are restricted, …".
            Line::Text(text) => {
                let text = text.to_lowercase();
                if text.starts_with("the following cards are") {
                    restricted = text.contains("restricted");
                }
            }
            Line::Item(text) => {
                let names = if restricted {
                    &mut out.restricted
                } else {
                    &mut out.banned
                };
                if card(text).is_some() {
                    names.push(text.clone());
                } else if let Some(row) = card(before_remark(text)) {
                    out.remarked.push((row.name.to_owned(), text.clone()));
                } else if text.to_lowercase().contains("cards") {
                    out.groups.push(text.clone());
                } else {
                    // Perhaps misspelt: the comparison looks for a neighbour.
                    names.push(text.clone());
                }
            }
        }
    }
    (!out.banned.is_empty()).then_some(out)
}

/// The name in "Name (only in a digital game)" and "Name - only so".
fn before_remark(text: &str) -> &str {
    let end = [" (", " - ", " \u{2013} "]
        .iter()
        .filter_map(|mark| text.find(mark))
        .min();
    text[..end.unwrap_or(text.len())].trim()
}

/// Where a page and a list differ.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Compared {
    /// On the page and not on our list.
    pub missing: Vec<String>,
    /// On our list and neither on the page nor in one of its groups.
    pub extra: Vec<String>,
    /// On our list and named by the page only as a group.
    pub grouped: usize,
    /// The page's spelling and the card it can only mean.
    pub misspelt: Vec<(String, String)>,
}

impl Compared {
    /// Whether a person has to look.
    #[must_use]
    pub fn differs(&self) -> bool {
        !self.missing.is_empty() || !self.extra.is_empty()
    }
}

/// Compares the names a page lists with `ours`. `in_group` says of a card of
/// ours whether one of the page's groups may hold it.
#[must_use]
pub fn compare(page: &[String], ours: &[&str], in_group: impl Fn(&str) -> bool) -> Compared {
    let mut out = Compared::default();
    let mut left: BTreeSet<&str> = ours.iter().copied().collect();
    let mut unknown = Vec::new();
    for name in page {
        match card(name) {
            Some(row) => {
                if !left.remove(row.name) {
                    out.missing.push(row.name.to_owned());
                }
            }
            None => unknown.push(name),
        }
    }
    for name in unknown {
        if let Some(meant) = nearly(name, left.iter().copied()) {
            left.remove(meant);
            out.misspelt.push((name.clone(), meant.to_owned()));
        } else {
            out.missing.push(name.clone());
        }
    }
    for name in left {
        if in_group(name) {
            out.grouped += 1;
        } else {
            out.extra.push(name.to_owned());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::lines;

    const PAGE: &str = "<h2>Banned Cards</h2><p>If a card appears here, leave it out.</p>\
        <h3>Standard Banned Cards</h3><p>The following cards are banned:</p>\
        <ul><li>Mind Stone</li><li>Skullclomp</li>\
        <li>Opt (only in a digital game)</li></ul>\
        <h3>Vintage Banned and Restricted Cards</h3>\
        <p>The following cards are banned from Vintage play:</p>\
        <ul><li>9 cards that play for ante. Look <a href='/x'>here</a>.</li>\
        <li>Chaos Orb</li></ul>\
        <p>The following cards are restricted, so take one:</p>\
        <ul><li>Sol Ring</li><li>Ponder</li></ul><h3>Next</h3><ul><li>Brainstorm</li></ul>";

    #[test]
    fn each_formats_section_is_read_by_itself() {
        let page = lines(PAGE);
        let standard = listed(&page, "Standard Banned Cards").unwrap();
        assert_eq!(standard.banned, ["Mind Stone", "Skullclomp"]);
        let remark = ("Opt".to_owned(), "Opt (only in a digital game)".to_owned());
        assert_eq!(standard.remarked, [remark]);
        let vintage = listed(&page, "Vintage Banned and Restricted Cards").unwrap();
        assert_eq!(vintage.banned, ["Chaos Orb"]);
        assert_eq!(vintage.restricted, ["Sol Ring", "Ponder"]);
        assert_eq!(vintage.groups.len(), 1);
        assert_eq!(listed(&page, "Modern Banned Cards"), None);
        assert_eq!(listed(&page, "Banned Cards"), None, "a heading and no list");
    }

    #[test]
    fn a_misspelt_name_is_said_and_no_difference() {
        let page = ["Mind Stone".to_owned(), "Skullclomp".to_owned()];
        let same = compare(&page, &["Mind Stone", "Skullclamp"], |_| false);
        assert!(!same.differs());
        assert_eq!(
            same.misspelt,
            [("Skullclomp".to_owned(), "Skullclamp".to_owned())]
        );
        // A misspelt card that is not on our list is one that is missing.
        let other = compare(&page, &["Mind Stone"], |_| false);
        assert_eq!(other.missing, ["Skullclomp"]);
    }

    #[test]
    fn what_only_one_side_has_is_a_difference() {
        let page = ["Mind Stone".to_owned()];
        let out = compare(&page, &["Opt", "Chaos Orb"], |name| name == "Chaos Orb");
        assert_eq!(
            (out.missing, out.extra, out.grouped),
            (vec!["Mind Stone".to_owned()], vec!["Opt".to_owned()], 1)
        );
    }
}
