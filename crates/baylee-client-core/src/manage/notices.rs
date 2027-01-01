//! What the administration tells players: announcements to everybody on the
//! gateway (`GET /manage/announcements`), and lines to one table. A player's
//! client reads both in the lobby's listing
//! ([`crate::lobby::GameListing::announcements`],
//! [`crate::lobby::GameListing::lines`]).
//!
//! Both are plain text an administrator typed: shown as it is, never read as
//! markup, a link or an order.

use serde::{Deserialize, Serialize};

use crate::i18n::{Lang, Phrase};

/// How grave an announcement is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    /// Something to be careful of.
    Warning,
    /// The gateway goes away for a while: a countdown runs to its beginning.
    Maintenance,
    /// Something worth knowing; also a word of a newer gateway's.
    #[default]
    #[serde(other)]
    Note,
}

impl Weight {
    /// The gateway's word for it.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Warning => "warning",
            Self::Maintenance => "maintenance",
        }
    }
}

/// An announcement as everybody on the gateway reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Announcement {
    /// Its id: one that was shown and put away is not shown again.
    pub id: String,
    /// How grave it is.
    pub weight: Weight,
    /// The text: one line.
    pub text: String,
    /// What the text says, where it is the gateway's own and this client may
    /// have it in the reader's language ([`Announcement::said`]).
    pub words: Option<String>,
    /// When what it speaks of begins; a maintenance has it, and its countdown
    /// goes there.
    pub starts_at: Option<String>,
    /// Until when it is shown.
    pub until: String,
}

impl Announcement {
    /// What it says: the gateway's own words in the reader's language, and what
    /// an administrator typed as they typed it.
    #[must_use]
    pub fn said(&self, lang: Lang) -> &str {
        match self.words.as_deref() {
            Some("maintenance_keeps") => Phrase::NoticeMaintenanceKeeps.text(lang),
            Some("maintenance_ends") => Phrase::NoticeMaintenanceEnds.text(lang),
            _ => &self.text,
        }
    }
}

/// A line the administration said to the table the reader sits at.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct TableLine {
    /// From the gateway to this account alone, with no chat recipient.
    pub private: bool,
    /// Its id: one that was shown is not shown again.
    pub id: String,
    /// The game or room it was said to.
    pub game_id: String,
    /// The line.
    pub text: String,
    /// When it was said.
    pub at: String,
}

/// `GET /manage/announcements`: those that are shown or still will be, and the
/// last ones that ended, the newest first, at most fifty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Announcements {
    /// The announcements.
    pub announcements: Vec<Announced>,
}

/// An announcement as the administration reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Announced {
    /// As everybody reads it.
    #[serde(flatten)]
    pub said: Announcement,
    /// When it was made.
    pub at: String,
    /// Who made it, where the gateway can name them.
    pub by: Option<String>,
    /// When it was taken back, if it was.
    pub ended_at: Option<String>,
    /// Who took it back, where the gateway can name them.
    pub ended_by: Option<String>,
    /// Whether it is shown now.
    pub shown: bool,
}
