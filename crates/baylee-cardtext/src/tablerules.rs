//! What a table holds a deck to, in the words both ends read: which formats
//! its host admits, which bans stand for each, and whether they must be kept
//! or only warn (`docs/protocol/bans.md` §"Ban lists").
//!
//! [`RulesPick`] is what a host sends and [`TableTerms`] what everyone who
//! sees the table reads. They are two shapes because a list travels as its id
//! one way and as what the reader may know of it the other.

use serde::{Deserialize, Serialize};

/// The most formats a table admits by name. Past that it admits any.
pub const MAX_ADMITTED_FORMATS: usize = 8;

/// Which bans hold.
///
/// @description Which bans hold for a deck: `format`, the ones its format
/// has itself; `none`, only the format's size and card pool; `list`, what a
/// list says instead of the format's own bans.
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BansFrom {
    /// The format's own.
    #[default]
    Format,
    /// Nobody's: every card of the format's pool.
    None,
    /// A list's, in their place.
    List,
}

/// What a host asks a table to hold a deck to.
///
/// @description The formats a table admits, the bans that hold for them and
/// whether they must be kept.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulesPick {
    /// @description The formats admitted, by Scryfall's key, at most 8. None
    /// leaves the table to its setup: the format of the host's deck, or
    /// every deck by its own at a `mixed` table.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formats: Vec<FormatPick>,
    /// @description The bans of every format that names none of its own.
    #[serde(default)]
    pub bans: BansFrom,
    /// @description With `bans: list`, an official list or one of the host's
    /// own (`GET /banlists`), or one this table already has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    /// @description Whether a deck that breaks them is turned away. Off, the
    /// table is told and plays all the same.
    #[serde(default)]
    pub strict: bool,
}

/// One format a host admits.
///
/// @description A format the table admits, with bans of its own where they
/// are not the table's.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormatPick {
    /// @description The format, by Scryfall's key.
    pub format: String,
    /// @description The bans of this format; absent for the table's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bans: Option<BansFrom>,
    /// @description With `bans: list`, the list, which is for this format or
    /// for `freeform`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
}

/// What a table holds a deck to, as its reader may see it.
///
/// @description What a table holds a deck to, in full. A gateway before
/// 0.5.0 leaves it out, and `format` and `list` beside it are then all there
/// is.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableTerms {
    /// @description The formats admitted, in the host's order. Empty, the
    /// table goes by its setup: the format of the host's deck, or every deck
    /// by its own at a `mixed` table.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formats: Vec<FormatTerms>,
    /// @description The bans of every format that names none of its own.
    #[serde(default)]
    pub bans: BansFrom,
    /// @description The list, with `bans: list`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<HeldList>,
    /// @description Whether a deck that breaks them is turned away; else its
    /// chair warns and the game starts.
    #[serde(default)]
    pub strict: bool,
}

/// One format a table admits.
///
/// @description A format the table admits.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatTerms {
    /// @description The format, by Scryfall's key.
    pub format: String,
    /// @description The bans of this format; absent for the table's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bans: Option<BansFrom>,
    /// @description The list, with `bans: list`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<HeldList>,
}

/// A list a table has, as its reader may see it.
///
/// @description A list a table has. Anyone who sees the table sees that it
/// has one; what an own list is called only those at the table.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldList {
    /// @description Its id, for the host to send again; left out for
    /// everyone else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// @description Whether it is an official list.
    #[serde(default)]
    pub builtin: bool,
    /// @description Its name; an official list's is its format's key, and an
    /// own list's is left out for anyone not at the table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// @description The version a running game froze, or the one a waiting
    /// room last read; left out for anyone not at the table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

impl TableTerms {
    /// Whether every deck may play and the table asks nothing of its own:
    /// what a room is before its host chooses anything.
    #[must_use]
    pub fn is_open(&self) -> bool {
        *self == Self::default()
    }

    /// The bans that hold for `format`, and the list where they are one's.
    #[must_use]
    pub fn bans_of(&self, format: &str) -> (BansFrom, Option<&HeldList>) {
        let own = self.formats.iter().find(|one| one.format == format);
        match own.and_then(|one| Some((one.bans?, one.list.as_ref()))) {
            Some(own) => own,
            None => (self.bans, self.list.as_ref()),
        }
    }
}
