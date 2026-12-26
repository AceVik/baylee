//! What the gateway's administration tells its players
//! ([`crate::manage::notices`]): announcements to everybody, a maintenance
//! with the time to its beginning among them, and lines to the table one sits
//! at.
//!
//! The gateway may be anybody's, so no more than the newest few are heard of,
//! and what they say is one short line of plain text.

use super::Lobby;
use super::gateway_info::shown;
use crate::i18n::{Lang, Phrase};
use crate::manage::desk::moments;
use crate::manage::notices::{Announcement, TableLine, Weight};
use crate::manage::say;

/// The most announcements, and lines to a table, one list is believed.
const MOST: usize = 12;

/// The most characters of an announcement or a line that are shown.
const CHARS: usize = 300;

/// What was heard last.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Heard {
    announcements: Vec<Announcement>,
    lines: Vec<TableLine>,
}

/// How far a maintenance is away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maintenance {
    /// So many seconds.
    In(u64),
    /// Its moment has passed, and it was not taken back.
    Now,
}

impl Maintenance {
    /// What the countdown says: minutes and seconds under an hour.
    #[must_use]
    pub fn said(self, lang: Lang) -> String {
        match self {
            Self::Now => Phrase::MaintenanceNow.text(lang).to_owned(),
            Self::In(left) => {
                let time = if left < 3_600 {
                    format!("{}:{:02}", left / 60, left % 60)
                } else {
                    // Whole minutes, so that it stands still for as long.
                    say::duration(lang, left / 60 * 60)
                };
                Phrase::MaintenanceIn.fill(lang, &[&time])
            }
        }
    }
}

impl Lobby {
    /// Takes in what a list says the administration tells now: all of it, so
    /// what is missing was taken back or is over. Whether that is news.
    pub fn hear(&mut self, announcements: Vec<Announcement>, lines: Vec<TableLine>) -> bool {
        let mut heard = Heard {
            announcements,
            lines,
        };
        // The newest announcement comes first, and the newest line last.
        heard.announcements.truncate(MOST);
        heard.lines.drain(..heard.lines.len().saturating_sub(MOST));
        for text in heard
            .announcements
            .iter_mut()
            .map(|said| &mut said.text)
            .chain(heard.lines.iter_mut().map(|line| &mut line.text))
        {
            *text = shown(text, CHARS);
        }
        heard
            .announcements
            .retain(|said| !said.id.is_empty() && !said.text.is_empty());
        heard
            .lines
            .retain(|line| !line.id.is_empty() && !line.text.is_empty());
        let news = self.heard != heard;
        self.heard = heard;
        news
    }

    /// What the administration tells everybody now, the newest first.
    #[must_use]
    pub fn announcements(&self) -> &[Announcement] {
        &self.heard.announcements
    }

    /// What it said to the table one sits at, the oldest first.
    #[must_use]
    pub fn table_lines(&self) -> &[TableLine] {
        &self.heard.lines
    }

    /// The next maintenance announced, seen at `now` (Unix seconds).
    #[must_use]
    pub fn maintenance(&self, now: i64) -> Option<Maintenance> {
        let begins = self
            .heard
            .announcements
            .iter()
            .filter(|said| said.weight == Weight::Maintenance)
            .filter_map(|said| moments::seconds(said.starts_at.as_deref()?))
            .min()?;
        Some(match u64::try_from(begins - now) {
            Ok(left) if left > 0 => Maintenance::In(left),
            _ => Maintenance::Now,
        })
    }
}
