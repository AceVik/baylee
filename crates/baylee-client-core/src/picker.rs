//! The one question a system's own picker has open, where the answer comes
//! later, on another thread, and to nobody in particular (Android's
//! `onActivityResult`).
//!
//! `K` is what a file is chosen for and `A` the answer. Every question has a
//! number, which the system hands back with the answer: an answer to an older
//! one, or to a client the system ended meanwhile, is told by it and dropped.

/// The last question, and what became of it.
#[derive(Debug)]
pub struct Question<K, A> {
    asked: i32,
    now: Now<K, A>,
}

#[derive(Debug)]
enum Now<K, A> {
    /// Nothing was asked, or the answer was taken.
    Nothing,
    /// The picker is on the screen.
    Choosing(K),
    /// The document is being read, which can take as long as a download.
    Reading(K),
    /// The answer waits to be taken.
    Answered(K, A),
}

impl<K: Copy, A> Question<K, A> {
    /// Nothing was asked yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            asked: 0,
            now: Now::Nothing,
        }
    }

    /// Asks for `kind`, and gives the question's number to show the picker
    /// with; `None` while one is on the screen. A document still being read
    /// gives way: the app that keeps it may never deliver it.
    pub fn ask(&mut self, kind: K) -> Option<i32> {
        if matches!(self.now, Now::Choosing(_)) {
            return None;
        }
        // A request code is a small number to some Android versions.
        self.asked = self.asked % 0x7fff + 1;
        self.now = Now::Choosing(kind);
        Some(self.asked)
    }

    /// The picker answered question `asked`, and its document is to be read:
    /// what it was chosen for, if that is the question on the screen.
    pub fn chosen(&mut self, asked: i32) -> Option<K> {
        match self.now {
            Now::Choosing(kind) if self.asked == asked => {
                self.now = Now::Reading(kind);
                Some(kind)
            }
            _ => None,
        }
    }

    /// Answers question `asked`, unless it was answered or a newer one took
    /// its place.
    pub fn answer(&mut self, asked: i32, answer: A) {
        if self.asked == asked
            && let Now::Choosing(kind) | Now::Reading(kind) = self.now
        {
            self.now = Now::Answered(kind, answer);
        }
    }

    /// The answer, once.
    pub fn take(&mut self) -> Option<(K, A)> {
        if !matches!(self.now, Now::Answered(..)) {
            return None;
        }
        match std::mem::replace(&mut self.now, Now::Nothing) {
            Now::Answered(kind, answer) => Some((kind, answer)),
            _ => None,
        }
    }
}

impl<K: Copy, A> Default for Question<K, A> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Asked = Question<char, &'static str>;

    #[test]
    fn a_question_is_read_and_answered_once() {
        let mut open = Asked::new();
        let asked = open.ask('d').expect("nothing is open");
        assert_eq!(open.take(), None);
        assert_eq!(open.ask('p'), None, "one picker at a time");
        assert_eq!(open.chosen(asked), Some('d'));
        assert_eq!(open.chosen(asked), None, "answered twice");
        open.answer(asked, "read");
        open.answer(asked, "again");
        assert_eq!(open.take(), Some(('d', "read")));
        assert_eq!(open.take(), None);
        // The picker closed without a document, or never opened.
        let asked = open.ask('p').expect("the last is over");
        open.answer(asked, "closed");
        assert_eq!(open.take(), Some(('p', "closed")));
    }

    /// The app that keeps a document may be slow, or never answer.
    #[test]
    fn a_document_being_read_gives_way_to_a_new_question() {
        let mut open = Asked::new();
        let old = open.ask('d').expect("nothing is open");
        assert_eq!(open.chosen(old), Some('d'));
        let new = open.ask('p').expect("reading gives way");
        assert_ne!(old, new);
        open.answer(old, "late");
        assert_eq!(open.take(), None);
        assert_eq!(open.chosen(old), None);
        assert_eq!(open.chosen(new), Some('p'));
        open.answer(new, "read");
        assert_eq!(open.take(), Some(('p', "read")));
    }

    /// Android may end the client while its picker is on the screen, and
    /// hands the answer to the one it starts afterwards.
    #[test]
    fn an_answer_to_a_client_that_is_gone_is_nobodys() {
        let mut open = Asked::new();
        assert_eq!(open.chosen(1), None);
        open.answer(1, "stranger");
        open.answer(0, "stranger");
        assert_eq!(open.take(), None);
    }

    /// The number stays one Android takes, and never is no question's.
    #[test]
    fn the_numbers_go_round() {
        let mut open = Asked::new();
        let mut last = 0;
        for _ in 0..0x1_0000 {
            let asked = open.ask('d').expect("the last was answered");
            assert!((1..=0x7fff).contains(&asked) && asked != last);
            open.answer(asked, "closed");
            assert!(open.take().is_some());
            last = asked;
        }
    }
}
