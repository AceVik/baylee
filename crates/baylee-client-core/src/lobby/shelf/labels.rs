//! Private filing and decoration of a user's own decks. These keys identify
//! collection entries, never simulated cards, game seats or ranked lineages.
use crate::prefs::Preferences;
use serde::{Deserialize, Serialize};

/// A licence-checked reward, with a focal point in percentages. This only
/// stores a reference. The inventory remains authoritative for every draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Banner {
    /// Owned cosmetic identifier, never an address or local path.
    pub item: [u8; 16],
    /// Horizontal focus.
    pub x: u8,
    /// Vertical focus.
    pub y: u8,
    /// Magnify the selected region.
    pub close: bool,
}

/// One optional folder and up to eight tags, independent of the format.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Labels {
    /// The empty string means unfiled.
    pub folder: String,
    /// User-facing spelling, unique after folding.
    pub tags: Vec<String>,
    /// Independent of the sleeve and mat equipped for games.
    pub banner: Option<Banner>,
}

fn valid(text: &str) -> bool {
    text.chars().count() <= 28
        && !text
            .chars()
            .any(|c| c.is_control() || matches!(u32::from(c), 0x202a..=0x202e | 0x2066..=0x2069))
}

impl Labels {
    /// Allow pasted, comma-separated tags from Latin and CJK keyboards.
    /// Reject too much input instead of silently truncating someone's work.
    #[must_use]
    pub fn parse(folder: &str, tags: &str) -> Option<Self> {
        let folder = folder.trim();
        if !valid(folder) {
            return None;
        }
        let mut out = Self {
            folder: folder.into(),
            ..Self::default()
        };
        for field in tags.split([',', '，', '、', ';']) {
            let tag = field.trim().trim_start_matches('#').trim();
            if !valid(tag) {
                return None;
            }
            if tag.is_empty()
                || out
                    .tags
                    .iter()
                    .any(|old| super::fold(old) == super::fold(tag))
            {
                continue;
            }
            if out.tags.len() == 8 {
                return None;
            }
            out.tags.push(tag.to_owned());
        }
        Some(out)
    }

    /// Search the current deck's organization, without exposing names of
    /// deleted decks or the previous account's unused preference keys.
    #[must_use]
    pub fn matches(&self, query: &str) -> bool {
        let query = super::fold(query.trim());
        if let Some(tag) = query.strip_prefix('#') {
            return self.tags.iter().any(|s| super::fold(s) == tag);
        }
        super::fold(&self.folder).contains(&query)
            || self
                .tags
                .iter()
                .any(|tag| super::fold(tag).contains(&query))
    }
}

impl Preferences {
    /// Change one aspect, keeping the other intact and dropping empty keys.
    pub fn edit_labels(&mut self, deck: &str, edit: impl FnOnce(&mut Labels)) {
        if deck.is_empty() {
            return;
        }
        let current = self.deck_labels.entry(deck.to_owned()).or_default();
        edit(current);
        if *current == Labels::default() {
            self.deck_labels.remove(deck);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_deduplicates_but_keeps_the_owners_original_spelling() {
        let labels = Labels::parse("  League ", "#Élite, elite, #Cats、Dogs，#Cats").unwrap();
        assert_eq!(labels.folder, "League");
        assert_eq!(labels.tags, ["Élite", "Cats", "Dogs"]);
        assert!(labels.matches("LEAG"));
        assert!(labels.matches("#elite"));
        assert!(!labels.matches("#cat"));
        assert!(Labels::parse("a\nb", "ok").is_none());
        assert!(Labels::parse("", "a,b,c,d,e,f,g,h,i").is_none());
        assert!(Labels::parse(&"a".repeat(29), "").is_none());
    }

    #[test]
    fn labels_and_a_banner_round_trip_and_can_be_removed_independently() {
        let mut p = Preferences::default();
        let banner = Banner {
            item: [8; 16],
            x: 25,
            y: 50,
            close: true,
        };
        p.edit_labels("1", |l| l.banner = Some(banner));
        p.edit_labels("1", |l| l.folder = "League".into());
        let mut loaded = Preferences::from_json(&p.to_json());
        loaded.edit_labels("1", |l| l.folder.clear());
        assert_eq!(loaded.deck_labels["1"].banner, Some(banner));
        loaded.edit_labels("1", |l| l.banner = None);
        assert!(loaded.deck_labels.is_empty());
    }
}
