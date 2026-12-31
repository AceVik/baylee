//! The ranked games Central shows: the account's own through its session,
//! those of a player whose book is open through their public page.
//!
//! They come a page at a time, the newest first, and older ones only when
//! somebody asks for them. An answer belongs to the player it was asked for:
//! whoever turns to another book in between never sees it. A Central that has
//! no such question refuses it (`Rejected`), and so does one that knows no
//! such player; there is no list to show then, and that is no failure.

use super::{Book, Inbox, LIFETIME, RETRY, central, delivered, valid_handle};
use crate::lobby::profilebook::Listed;
use baylee_account::Error;
use baylee_client_core::lobby::profilebook::story::{Game, GameCursor, GamePage};
use std::sync::{Mutex, mpsc};

type Answer = Result<GamePage, Error>;

/// The games of one player, as far as they were read.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // independent facts of one question
pub(super) struct Games {
    /// The handle or the account key they were asked for.
    whose: String,
    known: Vec<Game>,
    /// Where the older ones begin.
    next: Option<GameCursor>,
    /// Central has a list for this player.
    told: bool,
    /// An answer to the first page has come.
    answered: bool,
    failed: bool,
    /// Somebody asked for older ones.
    older: bool,
    /// When the first page is read again.
    due: f64,
    /// The question that is out, and whether it was for older ones.
    inbox: Option<(bool, Inbox<Answer>)>,
}

impl Games {
    fn of(whose: &str) -> Self {
        Self {
            whose: whose.to_owned(),
            ..Self::default()
        }
    }

    /// The games of this player after one answer.
    #[cfg(test)]
    pub fn answered(whose: &str, answer: Answer) -> Self {
        let mut games = Self::of(whose);
        games.merge(false, answer);
        games
    }

    /// What the book is told. The reader's own has nothing to say of a
    /// Central that keeps no list; in a visitor's that is an answer, and the
    /// same one as for a player who shows their games to nobody.
    pub fn listed(&self, own: bool) -> Option<Listed> {
        let waits = !self.answered || self.failed;
        let closed = !self.told && !waits;
        (!own || !closed).then(|| Listed {
            games: self.known.clone(),
            more: self.next.is_some(),
            reading: self.inbox.as_ref().is_some_and(|(older, _)| *older) || !self.answered,
            failed: self.failed,
            closed,
        })
    }

    /// A page of nothing but wins is a lower bound if the next page is missing.
    pub(super) fn streak(&self, key: &str) -> Option<usize> {
        use baylee_client_core::lobby::profilebook::story::Verdict;
        if self.whose != key || !self.told || self.failed {
            return None;
        }
        let wins = self
            .known
            .iter()
            .take_while(|game| game.result == Verdict::Won)
            .count();
        (wins < self.known.len() || self.next.is_none()).then_some(wins)
    }

    /// The first page is out of date.
    pub fn stale(&mut self) {
        self.due = 0.0;
    }

    /// Reads on: the older games, or once more what did not come.
    pub fn read_on(&mut self) {
        if self.told && self.next.is_some() {
            self.older = true;
        } else {
            self.due = 0.0;
        }
    }

    /// Takes an answer in and says whether anything changed.
    fn merge(&mut self, older: bool, answer: Answer) -> bool {
        let before = (self.known.len(), self.next, self.told, self.failed);
        let first = !std::mem::replace(&mut self.answered, true);
        self.failed = false;
        let mut anew = false;
        match answer {
            Ok(page) if older => {
                self.known.extend(page.games);
                self.next = page.next;
            }
            Ok(page) => {
                self.told = true;
                anew = self.renew(page);
            }
            Err(Error::Rejected) if older => self.next = None,
            Err(Error::Rejected) => {
                *self = Self {
                    answered: true,
                    ..Self::of(&self.whose)
                };
            }
            // What stood before stays, and can be asked for again.
            Err(_) => self.failed = true,
        }
        first || anew || before != (self.known.len(), self.next, self.told, self.failed)
    }

    /// Lays a first page over the list. The older ones behind it stay where
    /// the two hang together, and are read again where they do not.
    fn renew(&mut self, page: GamePage) -> bool {
        let hangs = |new: usize| {
            let rest = &page.games[new..];
            !rest.is_empty() && self.known.starts_with(rest)
        };
        match (0..page.games.len()).find(|new| hangs(*new)) {
            Some(new) if page.next.is_some() => {
                self.known.splice(0..0, page.games[..new].iter().cloned());
                new > 0
            }
            _ => {
                let changed = self.known != page.games;
                (self.known, self.next) = (page.games, page.next);
                changed
            }
        }
    }

    /// Takes the answer that came, or asks the question that is due. Says
    /// whether the book has anything new to say.
    fn run(
        &mut self,
        now: f64,
        ask: impl FnOnce(Option<GameCursor>, mpsc::SyncSender<Answer>) -> bool,
    ) -> bool {
        if let Some((older, inbox)) = &mut self.inbox {
            let older = *older;
            let Some(answer) = delivered(inbox, || Err(Error::Unavailable)) else {
                return false;
            };
            self.inbox = None;
            let changed = self.merge(older, answer);
            if !older {
                self.due = now + if self.failed { RETRY } else { LIFETIME };
            }
            return changed || older;
        }
        let older = std::mem::take(&mut self.older) && self.next.is_some();
        if !older && now < self.due {
            return false;
        }
        let (tx, rx) = mpsc::sync_channel(1);
        let after = self.next.filter(|_| older);
        if ask(after, tx) {
            self.inbox = Some((older, Mutex::new(rx)));
        } else {
            self.answered = true;
            self.failed = true;
            self.due = now + RETRY;
        }
        // That older ones are on their way is worth a word.
        older || self.failed
    }
}

/// Reads the account's own games, while its book lies open.
pub(super) fn own(book: &mut Book, now: f64) {
    let (Some(mine), Some(owner)) = (&book.mine, &book.owner) else {
        return;
    };
    if book.games.whose != *mine {
        book.games = Games::of(mine);
    }
    let news = book.games.run(now, |after, tx| {
        owner.submit(async move |account| {
            let _ = tx.send(account.own_games(after).await);
        })
    });
    if news {
        book.revision = book.revision.wrapping_add(1);
    }
}

/// Reads the games of the player whose book lies over the page, unless it is
/// the reader's own.
pub(super) fn visit(book: &mut Book, handle: Option<&str>, now: f64) {
    let handle = handle.filter(|h| valid_handle(h));
    let Some(handle) = handle else {
        return;
    };
    if book.visited_games.whose != handle {
        book.visited_games = Games::of(handle);
    }
    if book.visited_games.inbox.is_none() && book.visited_games.due > 0.0 {
        return;
    }
    let who = handle.to_owned();
    let news = book.visited_games.run(now, |after, tx| {
        // Nobody who takes it up drops the sender, which reads as a failure.
        let _ = crate::beside::run("public-games-read", async move || {
            let answer = match central::errands() {
                Ok(errands) => errands.player_games(who, after).await,
                Err(error) => Err(error),
            };
            let _ = tx.send(answer.map(|player| player.page));
        });
        true
    });
    if news {
        book.revision = book.revision.wrapping_add(1);
    }
}

/// The games of this visitor's book.
pub(super) fn visited(book: &Book, handle: &str) -> Option<Listed> {
    let games = &book.visited_games;
    (games.whose == handle).then(|| games.listed(false))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::lobby::profilebook::story::{Opponent, Verdict};
    use baylee_client_core::ranks::api::Format;

    fn game(day: i64) -> Game {
        Game {
            day,
            format: Format::Standard,
            season: "Season 1".into(),
            result: Verdict::Won,
            delta: 12,
            elo: 1500 + i32::try_from(day).expect("a small day"),
            opponent: Opponent::Unnamed,
        }
    }

    fn page(days: std::ops::Range<i64>, more: bool) -> GamePage {
        let next = GameCursor {
            day: days.start,
            left: 0,
        };
        GamePage {
            games: days.rev().map(game).collect(),
            next: more.then_some(next),
        }
    }

    /// Runs a list against answers that are there at once.
    fn read(list: &mut Games, now: f64, answer: Answer) -> bool {
        let mut answer = Some(answer);
        let asked = list.run(now, |_, tx| tx.send(answer.take().expect("one")).is_ok());
        list.run(now, |_, _| unreachable!("the answer is there")) || asked
    }

    #[test]
    fn older_games_follow_and_a_new_first_page_keeps_them() {
        let mut list = Games::of("Mira#0007");
        let waits = |list: Option<Listed>| list.is_some_and(|l| l.reading && !l.closed);
        assert!(waits(list.listed(false)), "nothing is known yet");
        assert!(waits(list.listed(true)));
        assert!(read(&mut list, 0.0, Ok(page(50..75, true))));
        list.read_on();
        assert!(read(&mut list, 1.0, Ok(page(25..50, true))));
        assert_eq!(list.known.len(), 50);
        // Two games later the first page is read again.
        list.stale();
        assert!(read(&mut list, 2.0, Ok(page(52..77, true))));
        assert_eq!(list.known.len(), 52);
        assert!(list.known.windows(2).all(|two| two[0].day > two[1].day));
        list.stale();
        assert!(!read(&mut list, 3.0, Ok(page(52..77, true))), "no news");
        // One that does not hang together with it takes its place.
        list.stale();
        assert!(read(&mut list, 4.0, Ok(page(90..115, true))));
        assert_eq!(list.known.len(), 25);
    }

    #[test]
    fn a_refusal_is_no_list_and_no_failure_and_a_lost_answer_keeps_what_stood() {
        let mut list = Games::of("Mira#0007");
        read(&mut list, 0.0, Err(Error::Rejected));
        assert_eq!(list.listed(true), None);
        let shut = list.listed(false).expect("it says so");
        assert!(shut.closed && !shut.failed && !shut.reading && shut.games.is_empty());
        list.stale();
        read(&mut list, 1.0, Ok(page(0..3, false)));
        list.stale();
        assert!(read(&mut list, 2.0, Err(Error::Unavailable)));
        let shown = list.listed(false).expect("what stood before");
        assert!(shown.failed && shown.games.len() == 3 && !shown.reading);
        // Asked for again before its time.
        list.read_on();
        assert!(read(&mut list, 3.0, Ok(page(0..3, false))));
        assert!(list.listed(false).is_some_and(|l| !l.failed));
    }

    #[test]
    fn an_answer_is_dropped_with_the_player_it_was_asked_for() {
        let mut book = Book {
            visited_games: Games::of("Mira#0007"),
            ..Book::default()
        };
        read(&mut book.visited_games, 0.0, Ok(page(0..3, false)));
        assert!(visited(&book, "Mira#0007").is_some());
        assert_eq!(visited(&book, "Ben#0002"), None);
    }
}
