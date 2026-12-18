//! Owner-only character selection. An avatar ID is public and grants no
//! authority by itself. Only the authenticated owner's roster is selectable.
use crate::{Appearance, Zone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Maximum number of independent characters belonging to one identity.
pub const HERO_LIMIT: usize = 5;
/// Maximum name length in Unicode scalar values.
pub const NAME_LIMIT: usize = 20;

/// Two to twenty characters, starting with a letter. Allow ASCII digits
/// and single internal separators. Keep account discriminators, markup,
/// directional controls and invisible Hangul fillers out of nicknames.
#[must_use]
pub fn valid_name(name: &str) -> bool {
    let letter = |c: char| {
        c.is_alphabetic() && !matches!(c, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}')
    };
    if name.len() > NAME_LIMIT * 4
        || !(2..=NAME_LIMIT).contains(&name.chars().count())
        || !name.starts_with(letter)
    {
        return false;
    }
    let mut separator = false;
    for c in name.chars() {
        if letter(c) || c.is_ascii_digit() {
            separator = false;
        } else if !separator && matches!(c, ' ' | '-' | '\'') {
            separator = true;
        } else {
            return false;
        }
    }
    !separator
}

/// Minimal private selection row. No inventory, quest, account or session data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hero {
    /// Stable character identifier.
    pub id: Uuid,
    /// Name visible to fellow travellers.
    pub name: String,
    /// Saved model and palette.
    pub appearance: Appearance,
    /// Selected Adventure starter.
    pub starter: u8,
    /// Last checkpoint region.
    pub zone: Zone,
}

impl Hero {
    /// Validate before offering this character in the editor.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.id.get_version_num() == 7
            && self.id.get_variant() == uuid::Variant::RFC4122
            && valid_name(&self.name)
            && self.appearance.valid_player()
            && self.starter < 3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_short_plain_text_without_account_discriminators() {
        for value in [
            "Éva",
            "O'Neal",
            "Li-Ming",
            "星月",
            "Ada 2",
            &"ä".repeat(NAME_LIMIT),
        ] {
            assert!(valid_name(value));
        }
        for value in [
            "",
            "A",
            "A ",
            " Eve",
            "Eve#1234",
            "A  B",
            "A- B",
            "A\nB",
            "A\u{202e}B",
            "A\u{3164}",
            "<Em>",
            "1Mira",
            &"a".repeat(NAME_LIMIT + 1),
        ] {
            assert!(!valid_name(value));
        }
    }
}
