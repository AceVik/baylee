//! What the administration tells players without a game's help
//! (`docs/protocol/orders.md` §"What the administration tells players"):
//! announcements to everybody on this gateway, and lines to a table or player. Both
//! are in the lobby's listing, which every client holds a socket for, at a
//! table as well as in the lobby.
//!
//! Announcements are in the store (`baylee_db::manage::notices`), so a restart
//! forgets none; those that hold are kept here, for the listing is written for
//! every reader. A line is held in memory alone, for [`TOLD_FOR`].

use std::sync::Arc;
use std::time::{Duration, Instant};

use baylee_db::manage::notices;
use parking_lot::{Mutex, RwLock};
use serde::Serialize;
use time::OffsetDateTime;

use crate::blocks::iso;

/// How often the announcements are read again: one that ran out leaves the
/// lists open then, and one another process wrote comes in.
const REFRESH: Duration = Duration::from_secs(60);

/// How long a line to a table is given out: long enough for a client whose
/// lobby socket just broke to dial again.
const TOLD_FOR: Duration = Duration::from_mins(2);

/// Lines held at once; past this many the oldest go.
const MOST: usize = 256;

/// Something the administration tells everybody here.
///
/// @description An announcement of this gateway's administration to everybody
/// on it. Plain text: no markup, no link.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Announcement {
    /// @description Its id. The list comes with every push, so a client knows by
    /// it what it has shown.
    pub(crate) id: String,
    /// @description How grave it is. `maintenance` has a beginning to count down
    /// to.
    /// @openapi enum: [note, warning, maintenance]
    pub(crate) weight: String,
    /// @description The text: one line of at most 300 characters.
    pub(crate) text: String,
    /// @description What it says, where that is something a client has words of
    /// its own for: `maintenance_keeps` (from the beginning on no new game
    /// starts, and running games go on) or `maintenance_ends` (games in rooms
    /// and against the AI are ended then). Else `null`, and `text` is shown.
    /// @openapi
    /// ```yaml
    /// enum: [maintenance_keeps, maintenance_ends]
    /// ```
    pub(crate) words: Option<&'static str>,
    /// @description When what it speaks of begins; `null` for all but a
    /// maintenance.
    /// @openapi format: date-time
    pub(crate) starts_at: Option<String>,
    /// @description Until when it is shown.
    /// @openapi format: date-time
    pub(crate) until: String,
}

impl From<&notices::Announcement> for Announcement {
    fn from(row: &notices::Announcement) -> Self {
        Self {
            id: row.id.to_string(),
            weight: row.weight.clone(),
            text: row.said.clone(),
            words: crate::maintenance::words(&row.said),
            starts_at: row.starts_at.map(iso),
            until: iso(row.until),
        }
    }
}

/// A line the administration said to a table.
///
/// @description A plain line from this gateway's administration for the
/// caller's table or for the caller alone.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct TableLine {
    /// @description Only the addressed account receives a private line.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) private: bool,
    /// @description Its id.
    /// @openapi format: uuid
    pub(crate) id: String,
    /// @description The game or room, empty for a private line.
    pub(crate) game_id: String,
    /// @description At most 200 characters for a table or 240 bytes for a private line.
    pub(crate) text: String,
    /// @description When it was said.
    /// @openapi format: date-time
    pub(crate) at: String,
}

struct Line {
    at: Instant,
    said: TableLine,
    people: Vec<String>,
}

/// An announcement and when it stops being shown.
type Shown = (OffsetDateTime, Announcement);

/// What is told now.
#[derive(Default)]
pub(crate) struct Board {
    announced: RwLock<Arc<Vec<Shown>>>,
    lines: Mutex<Vec<Line>>,
}

impl Board {
    /// An empty table id marks a private notice. Its only reader is the
    /// addressed account, even while sitting at a table.
    pub(crate) fn private(&self, account: String, text: String) {
        let line = TableLine {
            id: crate::auth::new_id(),
            game_id: String::new(),
            private: true,
            text,
            at: iso(OffsetDateTime::now_utc()),
        };
        self.say_at(Instant::now(), line, vec![account]);
    }

    /// The announcements that hold, the newest first.
    pub(crate) fn announced(&self) -> Vec<Announcement> {
        self.announced_at(OffsetDateTime::now_utc())
    }

    fn announced_at(&self, now: OffsetDateTime) -> Vec<Announcement> {
        let all = Arc::clone(&self.announced.read());
        all.iter()
            .filter(|(until, _)| *until > now)
            .map(|(_, said)| said.clone())
            .collect()
    }

    /// Reads from the store what holds now. Says whether the lists that are
    /// open show something else than that.
    ///
    /// # Errors
    ///
    /// When the store does not answer; what was held stays.
    pub(crate) async fn reload(
        &self,
        db: &sea_orm::DatabaseConnection,
    ) -> Result<bool, sea_orm::DbErr> {
        let rows = notices::holding(db, OffsetDateTime::now_utc()).await?;
        Ok(self.set(rows.iter().map(|row| (row.until, row.into())).collect()))
    }

    fn set(&self, now: Vec<Shown>) -> bool {
        let mut held = self.announced.write();
        let changed = **held != now;
        if changed {
            *held = Arc::new(now);
        }
        changed
    }

    /// Says `text` to everybody at `game`.
    pub(crate) fn tell(&self, game: &crate::lobby::LobbyGame, text: String) {
        let line = TableLine {
            id: crate::auth::new_id(),
            game_id: game.id.clone(),
            private: false,
            text,
            at: iso(OffsetDateTime::now_utc()),
        };
        self.say_at(Instant::now(), line, crate::moderation::people(game));
    }

    fn say_at(&self, at: Instant, said: TableLine, people: Vec<String>) {
        let mut lines = self.lines.lock();
        lines.retain(|line| at.saturating_duration_since(line.at) < TOLD_FOR);
        if lines.len() >= MOST {
            lines.remove(0);
        }
        lines.push(Line { at, said, people });
    }

    /// The lines said to `account` or its tables, the oldest first.
    pub(crate) fn lines(&self, account: &str) -> Vec<TableLine> {
        self.lines_at(Instant::now(), account)
    }

    fn lines_at(&self, now: Instant, account: &str) -> Vec<TableLine> {
        self.lines
            .lock()
            .iter()
            .filter(|line| now.saturating_duration_since(line.at) < TOLD_FOR)
            .filter(|line| line.people.iter().any(|who| who == account))
            .map(|line| line.said.clone())
            .collect()
    }
}

/// Reads the announcements every [`REFRESH`], and tells the lists when what
/// holds is another.
pub(crate) fn spawn_refresh(state: crate::Shared) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(REFRESH);
        interval.tick().await;
        loop {
            interval.tick().await;
            match state.board.reload(&state.db).await {
                Ok(true) => state.lobby_moved(),
                Ok(false) => {}
                Err(e) => tracing::warn!("announcements: could not read them again: {e}"),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(id: &str) -> Announcement {
        Announcement {
            id: id.into(),
            weight: "note".into(),
            text: "Tournament tonight".into(),
            words: None,
            starts_at: None,
            until: "2027-01-15T08:00:00Z".into(),
        }
    }

    fn line(id: &str) -> TableLine {
        TableLine {
            id: id.into(),
            game_id: "table".into(),
            private: false,
            text: "Please finish your turn".into(),
            at: "2027-01-15T08:00:00Z".into(),
        }
    }

    #[test]
    fn an_announcement_is_told_until_its_end_and_a_change_is_noticed_once() {
        let end = OffsetDateTime::from_unix_timestamp(1_800_000_000).expect("a moment");
        let board = Board::default();
        assert!(board.set(vec![(end, said("one"))]));
        assert!(!board.set(vec![(end, said("one"))]), "as it was");
        let before = end - time::Duration::seconds(1);
        assert_eq!(board.announced_at(before), [said("one")]);
        assert!(board.announced_at(end).is_empty());
        assert!(board.set(Vec::new()));
    }

    #[test]
    fn a_line_reaches_the_people_of_its_table_for_a_while() {
        let board = Board::default();
        let now = Instant::now();
        board.say_at(now, line("one"), vec!["ava".into(), "bruno".into()]);
        board.say_at(now, line("two"), vec!["ava".into()]);
        assert_eq!(board.lines_at(now, "ava"), [line("one"), line("two")]);
        assert_eq!(board.lines_at(now, "bruno"), [line("one")]);
        assert!(board.lines_at(now, "clio").is_empty());
        assert!(board.lines_at(now + TOLD_FOR, "ava").is_empty());
        for n in 0..MOST {
            board.say_at(now, line(&n.to_string()), vec!["dana".into()]);
        }
        assert_eq!(board.lines.lock().len(), MOST);
        assert!(board.lines_at(now, "ava").is_empty(), "the oldest go first");
        board.say_at(now + TOLD_FOR, line("next"), vec!["dana".into()]);
        assert_eq!(board.lines.lock().len(), 1);
    }
}
