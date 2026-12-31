//! The page of ban lists over the lobby (`docs/client/search.md` §"The ban
//! lists' page"): what was read of `GET /bans`, the format shown and the
//! search.

use super::{Field, Lobby, Screen};
use crate::bans::{self, Mark, Page};
use crate::i18n::Lang;
use crate::textbuf::TextBuffer;
use baylee_cardtext::BansBody;
use std::sync::Arc;

/// The page and what it reads.
#[derive(Clone, Default)]
pub(super) struct Bans {
    body: Option<Arc<BansBody>>,
    /// The last question went unanswered, or no answer could be read.
    missed: bool,
    /// The format shown while the page is open.
    open: Option<String>,
    pub(super) search: TextBuffer,
    /// Where the caret was before the page, and whether it was parked.
    before: Option<(Field, bool)>,
}

impl Bans {
    pub(super) fn read(&mut self, body: Option<Arc<BansBody>>) {
        self.missed = body.is_none();
        // A question that failed leaves the lists read before it.
        if body.is_some() {
            self.body = body;
        }
    }
}

impl Lobby {
    /// Opens the page at the format `key`; one it does not list shows the
    /// first it does. The caret goes into the search.
    pub fn open_bans(&mut self, key: &str) {
        if self.bans.open.is_none() {
            self.bans.before = Some((self.focus, self.caret_parked));
        }
        self.bans.open = Some(key.to_owned());
        self.bans.search.clear();
        self.focus_on(Field::BanSearch);
    }

    /// Shows another format, by its place in [`Self::ban_formats`].
    pub fn choose_bans(&mut self, at: usize) {
        let key = self.bans.body.as_ref().and_then(|body| {
            let format = body.formats.get(at)?;
            Some(format.key.clone())
        });
        if key.is_some() && self.bans_open() {
            self.bans.open = key;
        }
    }

    /// Closes the page; the caret goes back to where it was.
    pub fn close_bans(&mut self) {
        self.bans.open = None;
        if let Some((field, parked)) = self.bans.before.take() {
            self.focus = field;
            self.caret_parked = parked;
            self.focus_epoch += 1;
        }
    }

    /// Whether the page stands over the screen. A game that begins under it
    /// puts it away, and its keys are the table's.
    #[must_use]
    pub const fn bans_open(&self) -> bool {
        self.bans.open.is_some() && !matches!(self.screen, Screen::Seated(_) | Screen::Replay(_))
    }

    /// Whether the lists were asked for and did not come.
    #[must_use]
    pub const fn bans_missed(&self) -> bool {
        self.bans.missed && self.bans.body.is_none()
    }

    /// The version of the lists read, for what is drawn from them.
    #[must_use]
    pub fn bans_version(&self) -> Option<&str> {
        let body = self.bans.body.as_ref()?;
        Some(body.version.as_str())
    }

    /// The formats to choose from: name, and whether it is the one shown.
    #[must_use]
    pub fn ban_formats(&self) -> Vec<(&str, bool)> {
        let Some(body) = &self.bans.body else {
            return Vec::new();
        };
        let shown = self.shown_bans(body);
        bans::formats(body, self.lang())
            .into_iter()
            .map(|(key, name)| (name, shown == Some(key)))
            .collect()
    }

    /// The open page, once the lists were read.
    #[must_use]
    pub fn ban_page(&self) -> Option<Page> {
        let body = self.bans.body.as_ref()?;
        let name = |index| {
            let slot = self.builder.slot_of_index(index)?;
            Some(self.builder.card(slot)?.name.clone())
        };
        let key = self.shown_bans(body)?;
        bans::page(body, key, self.bans.search.text(), &name, self.lang())
    }

    /// What the deck's format says of a pool card, by its registry index.
    #[must_use]
    pub fn ban_mark(&self, index: u32, lang: Lang) -> Option<Mark> {
        let body = self.bans.body.as_ref()?;
        bans::mark(body, self.builder.format(), index, lang)
    }

    fn shown_bans<'a>(&'a self, body: &'a BansBody) -> Option<&'a str> {
        let open = self.bans.open.as_deref()?;
        let listed = body.formats.iter().find(|format| format.key == open);
        let format = listed.or_else(|| body.formats.first())?;
        Some(format.key.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::SeatHandover;
    use baylee_cardtext::FormatBans;

    fn lobby() -> Lobby {
        let format = |key: &str| FormatBans {
            key: key.into(),
            name: key.into(),
            ..FormatBans::default()
        };
        let mut lobby = Lobby::new();
        lobby.screen = Screen::Table;
        lobby.bans.read(Some(Arc::new(BansBody {
            version: "v1".into(),
            formats: vec![format("standard"), format("modern")],
            ..BansBody::default()
        })));
        lobby
    }

    fn shown(lobby: &Lobby) -> Vec<bool> {
        lobby.ban_formats().iter().map(|(_, on)| *on).collect()
    }

    #[test]
    fn it_opens_at_the_format_asked_for_or_the_first() {
        let mut lobby = lobby();
        lobby.open_bans("modern");
        assert_eq!(shown(&lobby), [false, true]);
        lobby.open_bans("historic");
        assert_eq!(shown(&lobby), [true, false]);
        lobby.choose_bans(1);
        assert_eq!(shown(&lobby), [false, true]);
        lobby.choose_bans(7);
        assert_eq!(shown(&lobby), [false, true]);
    }

    #[test]
    fn it_takes_the_caret_and_gives_it_back() {
        let mut lobby = lobby();
        lobby.focus_on(Field::DeckSearch);
        lobby.open_bans("modern");
        assert!(lobby.typing_here());
        assert_eq!(lobby.focus(), Field::BanSearch);
        lobby.close_bans();
        assert_eq!(lobby.focus(), Field::DeckSearch);
        assert!(lobby.typing_here());
    }

    #[test]
    fn a_game_that_begins_puts_it_away() {
        let mut lobby = lobby();
        lobby.open_bans("modern");
        lobby.screen = Screen::Seated(SeatHandover {
            game_id: "g1".to_owned(),
            seat: 0,
            seat_token: "t".to_owned(),
            local: false,
        });
        assert!(!lobby.bans_open());
        assert!(!lobby.typing_here());
    }

    #[test]
    fn lists_once_read_outlive_a_question_that_failed() {
        let mut lobby = Lobby::new();
        lobby.bans.read(None);
        assert!(lobby.bans_missed());
        let mut lobby = self::lobby();
        lobby.bans.read(None);
        assert!(!lobby.bans_missed());
        assert_eq!(lobby.bans_version(), Some("v1"));
    }
}
