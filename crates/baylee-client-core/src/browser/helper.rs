//! The assistant beside the list: words into a filter, and a question about
//! the cards (`docs/client/zones.md` §"The zone dialog").
//!
//! It holds what the player wrote, what is out and what came back. It sends
//! nothing: the client crate carries an ask to Central and brings its answer
//! ([`crate::assistant::zone`] builds the one and reads the other). An answer
//! chooses nothing. It marks cards, says a few sentences or fills the search
//! box, and all of that goes with the question it was asked under.

use super::{Browser, Names, ObjectId, PlayerView};
use crate::Interaction;
use crate::assistant::zone::{Asked, Question, Said, Table, ZoneAnswer};
use crate::assistant::{self, Ask, SearchPlan, Task};
use crate::i18n::Phrase;
use crate::textbuf::TextBuffer;
use baylee_view::GameStatic;

/// What the assistant is asked for here.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Door {
    /// Words into a filter.
    #[default]
    Filter,
    /// A question about the cards.
    Cards,
}

/// What an ask about cards takes with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The question and the cards pointed at.
    Explain,
    /// The offer, the own hand and the board too: only where no other person
    /// plays.
    Advise,
}

/// What is out.
#[derive(Clone, PartialEq, Eq)]
enum Out {
    /// A filter; what the search box held when it was asked for.
    Filter(String),
    /// A question about cards, and whether it went a second time already.
    Cards(Box<Asked>, bool),
}

/// A filter the assistant put into the search box.
#[derive(Clone, PartialEq, Eq)]
struct Landed {
    before: String,
    filter: String,
    note: Option<String>,
}

/// The assistant's place in the dialog.
#[derive(Clone, Default)]
pub(super) struct Helper {
    open: Option<Door>,
    prompt: TextBuffer,
    writing: bool,
    /// The ready question the prompt still is, word for word.
    ready: Option<(String, Kind)>,
    /// Counts the ready questions taken, for the gate.
    taken: u32,
    /// The player asked to send it.
    sends: bool,
    out: Option<Out>,
    /// Counts the asks, so that an answer finds its own.
    serial: u32,
    said: Option<Said>,
    /// How many cards of the list the answer does not know of.
    unseen: usize,
    trouble: Option<Phrase>,
    landed: Option<Landed>,
}

/// The player's words stay out of a log.
impl std::fmt::Debug for Helper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Helper")
            .field("open", &self.open)
            .field("out", &self.out.is_some())
            .field("said", &self.said.is_some())
            .finish_non_exhaustive()
    }
}

/// What of the assistant is drawn: when it moves, the dialog is drawn again.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Seen {
    door: Option<Door>,
    /// The field writes itself; the button beside it only knows whether there
    /// is anything to send.
    written: bool,
    /// The ready question that stands in the field: its button is lit, and
    /// it may take less with it than words of one's own.
    ready: Option<u32>,
    writing: bool,
    waits: Option<(u32, Task)>,
    answer: Option<u32>,
    trouble: Option<Phrase>,
    filter: bool,
}

/// A question to press rather than to write.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Ready {
    /// Its words.
    pub words: Phrase,
    /// The card it is about, where it names one.
    pub card: Option<ObjectId>,
    /// What it takes with it.
    pub kind: Kind,
}

/// What the ready questions are made from.
#[derive(Clone, Copy, Debug)]
pub struct Situation {
    /// What the game asks; [`Question::Look`] where it asks nothing.
    pub question: Question,
    /// Whether advice may be given here at all.
    pub advice: bool,
    /// The card pointed at.
    pub card: Option<ObjectId>,
    /// Whether exactly two cards are chosen.
    pub two: bool,
}

/// The most ready questions shown.
const MOST_READY: usize = 3;

impl Situation {
    /// The questions that fit, the most useful first.
    #[must_use]
    pub fn ready(self) -> Vec<Ready> {
        let plain = |words, kind| Ready {
            words,
            card: None,
            kind,
        };
        let mut all = Vec::new();
        if self.advice {
            match self.question {
                Question::Look => all.push(plain(Phrase::ZoneHelpBack, Kind::Advise)),
                Question::Discard | Question::Pay | Question::Sacrifice => {
                    all.push(plain(Phrase::ZoneHelpLeast, Kind::Advise));
                }
                Question::Arrange => all.push(plain(Phrase::ZoneHelpTop, Kind::Advise)),
                _ => {
                    all.push(plain(Phrase::ZoneHelpTake, Kind::Advise));
                    all.push(plain(Phrase::ZoneHelpAgainst, Kind::Advise));
                }
            }
        }
        if self.two {
            all.push(plain(Phrase::ZoneHelpTogether, Kind::Explain));
        }
        if let Some(card) = self.card {
            all.push(Ready {
                words: Phrase::ZoneHelpExplain,
                card: Some(card),
                kind: Kind::Explain,
            });
        }
        if self.question != Question::Look {
            all.push(plain(Phrase::ZoneHelpAsked, Kind::Explain));
        }
        all.truncate(MOST_READY);
        all
    }
}

/// The filters to press rather than to write.
pub const FILTERS: [Phrase; MOST_READY] = [
    Phrase::ZoneHelpUntapped,
    Phrase::ZoneHelpFliers,
    Phrase::ZoneHelpAnswers,
];

impl Browser {
    /// What the assistant is open for.
    #[must_use]
    pub const fn helper(&self) -> Option<Door> {
        self.helper.open
    }

    /// Opens the assistant at `door`, or shuts it when it stands there. It
    /// and the statistics share one place.
    pub fn toggle_helper(&mut self, door: Door) {
        if self.helper.open == Some(door) {
            self.close_helper();
            return;
        }
        self.figures = None;
        if self.helper.open.is_some() {
            self.drop_ask();
            self.helper.trouble = None;
            if self.ready_kind().is_some() {
                // A ready question of the other kind is none here.
                self.helper.prompt.clear();
            }
        }
        self.helper.open = Some(door);
        self.write_to_helper();
    }

    /// Shuts the assistant: what is out is nobody's any more. The marks stay
    /// on their cards.
    pub fn close_helper(&mut self) {
        self.drop_ask();
        self.helper.open = None;
        self.helper.writing = false;
    }

    /// Everything of it goes: another question.
    pub(super) fn forget_helper(&mut self) {
        self.helper = Helper {
            serial: self.helper.serial,
            ..Helper::default()
        };
    }

    /// What is written to it.
    #[must_use]
    pub const fn helper_field(&self) -> &TextBuffer {
        &self.helper.prompt
    }

    /// Whether it has the keyboard.
    #[must_use]
    pub const fn writes_to_helper(&self) -> bool {
        self.helper.open.is_some() && self.helper.writing
    }

    /// Gives its field the keyboard.
    pub fn write_to_helper(&mut self) {
        if self.helper.open.is_some() {
            // The card the keys stood on is still the one meant.
            self.pointed = self.pointed_out();
            self.typing = false;
            self.spot = None;
            self.close_builder();
            self.helper.writing = true;
        }
    }

    /// Takes the keyboard back. The words stay.
    pub const fn stop_writing_to_helper(&mut self) {
        self.helper.writing = false;
    }

    /// Edits what is written, by a key or a paste.
    pub fn edit_helper(&mut self, edit: impl FnOnce(&mut TextBuffer)) {
        let before = self.helper.prompt.revision();
        edit(&mut self.helper.prompt);
        if self.helper.prompt.revision() != before {
            self.helper.trouble = None;
        }
    }

    /// Writes a ready question. Whether it stood there already: then a press
    /// sends it.
    pub fn take_ready(&mut self, words: &str, kind: Kind) -> bool {
        let again = self.helper.prompt.text() == words;
        self.helper.prompt.set(words, words.len(), None);
        self.helper.ready = Some((words.to_owned(), kind));
        self.helper.taken = self.helper.taken.wrapping_add(1);
        self.helper.trouble = None;
        again
    }

    /// What the words take with them: a ready question what it needs, and
    /// words of the player's own everything they may.
    #[must_use]
    pub fn helper_kind(&self, advice: bool) -> Kind {
        match self.ready_kind() {
            Some(Kind::Explain) => Kind::Explain,
            _ if advice => Kind::Advise,
            _ => Kind::Explain,
        }
    }

    /// What the ready question takes with it, while the field still holds it
    /// word for word.
    fn ready_kind(&self) -> Option<Kind> {
        let (words, kind) = self.helper.ready.as_ref()?;
        (words == self.helper.prompt.text()).then_some(*kind)
    }

    /// The cards the next question is about: the chosen ones, and the one
    /// pointed at.
    #[must_use]
    pub fn helper_focus(&self, interaction: Option<&Interaction>) -> Vec<ObjectId> {
        let mut focus: Vec<ObjectId> = self.pointed_out().into_iter().collect();
        for card in interaction.into_iter().flat_map(Interaction::selected) {
            if !focus.contains(&card) {
                focus.push(card);
            }
        }
        focus
    }

    /// Sends what is written, as soon as it can go.
    pub const fn send_to_helper(&mut self) {
        self.helper.sends = true;
    }

    /// Whether it is to be sent, once.
    pub const fn takes_helper_send(&mut self) -> bool {
        std::mem::replace(&mut self.helper.sends, false)
    }

    /// Whether it waits to be sent.
    #[must_use]
    pub const fn sends_to_helper(&self) -> bool {
        self.helper.sends
    }

    /// The ask for what is written, on its way from now on. `None` without
    /// words, or while one is out. `listed` are the cards the list shows.
    pub fn ask_helper(
        &mut self,
        view: &PlayerView,
        statics: &GameStatic,
        interaction: Option<&Interaction>,
        listed: &[ObjectId],
        advice: bool,
    ) -> Option<(u32, Ask)> {
        let words = self.helper.prompt.text().trim().to_owned();
        if words.is_empty() || self.helper.out.is_some() {
            return None;
        }
        let ask = match self.helper.open? {
            Door::Filter => {
                let current = self.filter().to_owned();
                let ask = assistant::search_ask(&words, &current);
                self.helper.out = Some(Out::Filter(current));
                ask
            }
            Door::Cards => {
                // What the filter leaves: a list too long for one question
                // is narrowed the way a player narrows any list.
                let mut all = self.clone();
                all.search.field.clear();
                let mut rows = all.rows(view, interaction, Names::projected());
                rows.retain(|row| listed.contains(&row.id));
                let focus = self.helper_focus(interaction);
                let table = Table {
                    view,
                    statics,
                    asked: interaction.filter(|it| self.answers_here(Some(it))),
                    rows: &rows,
                    focus: &focus,
                };
                let asked = match self.helper_kind(advice) {
                    Kind::Explain => table.explain(&words),
                    Kind::Advise => table.advise(&words),
                };
                let ask = Ask::ZoneHelp(asked.ask.clone());
                self.helper.out = Some(Out::Cards(Box::new(asked), false));
                ask
            }
        };
        self.helper.trouble = None;
        self.helper.said = None;
        self.helper.landed = None;
        self.helper.serial = self.helper.serial.wrapping_add(1);
        Some((self.helper.serial, ask))
    }

    /// The ask an answer is waited for, and what for.
    #[must_use]
    pub fn helper_waits(&self) -> Option<(u32, Task)> {
        let task = match self.helper.out.as_ref()? {
            Out::Filter(_) => Task::Search,
            Out::Cards(..) => Task::ZoneHelp,
        };
        Some((self.helper.serial, task))
    }

    /// Nobody waits for the answer any more. The words stay.
    pub fn drop_ask(&mut self) {
        self.helper.out = None;
    }

    /// Central lacks these cards of the ask: it goes once more without them.
    /// `None` when it did so already.
    pub fn ask_without(&mut self, lacking: &[u8]) -> Option<Ask> {
        let Some(Out::Cards(asked, false)) = self.helper.out.take() else {
            self.helper_failed(Phrase::AssistFailed);
            return None;
        };
        let asked = asked.without(lacking);
        let ask = Ask::ZoneHelp(asked.ask.clone());
        self.helper.out = Some(Out::Cards(Box::new(asked), true));
        Some(ask)
    }

    /// The ask came to nothing; the sentence says why.
    pub fn helper_failed(&mut self, why: Phrase) {
        self.helper.out = None;
        self.helper.trouble = Some(why);
    }

    /// The answer to a question about cards.
    pub fn helper_said(&mut self, answer: &ZoneAnswer) {
        let Some(Out::Cards(asked, _)) = self.helper.out.take() else {
            return;
        };
        self.helper.unseen = asked.unseen;
        self.helper.said = Some(asked.read(answer));
    }

    /// The filter for the words: into the box, unless this client cannot
    /// read it or the player has typed there since.
    pub fn helper_found(&mut self, plan: &SearchPlan) {
        let Some(Out::Filter(before)) = self.helper.out.take() else {
            return;
        };
        if self.filter() != before {
            self.helper.trouble = Some(Phrase::AdvisorChanged);
            return;
        }
        let Some(filter) = assistant::filter(plan) else {
            self.helper.trouble = Some(Phrase::AssistUnreadable);
            return;
        };
        let filter = filter.to_owned();
        self.set_filter(filter.clone());
        self.helper.landed = Some(Landed {
            before,
            filter,
            note: plan.note.clone(),
        });
    }

    /// What was said of the filter the box still holds: its note, if it has
    /// one.
    #[must_use]
    pub fn helper_filter(&self) -> Option<Option<&str>> {
        let landed = self.helper.landed.as_ref()?;
        (landed.filter == self.filter()).then_some(landed.note.as_deref())
    }

    /// The box as it stood before the assistant filled it.
    pub fn undo_helper(&mut self) {
        if let Some(landed) = self.helper.landed.take()
            && landed.filter == self.filter()
        {
            self.set_filter(landed.before);
        }
    }

    /// The last answer about the cards, and how many of them it was not
    /// told of.
    #[must_use]
    pub fn helper_answer(&self) -> Option<(&Said, usize)> {
        Some((self.helper.said.as_ref()?, self.helper.unseen))
    }

    /// The marks and the text go.
    pub fn clear_marks(&mut self) {
        self.helper.said = None;
    }

    /// Which of its marks a card has, counted from 1, and why.
    #[must_use]
    pub fn helper_mark(&self, card: ObjectId) -> Option<(usize, &str)> {
        let marks = &self.helper.said.as_ref()?.marks;
        marks
            .iter()
            .enumerate()
            .find(|(_, (cards, _))| cards.contains(&card))
            .map(|(at, (_, why))| (at + 1, why.as_str()))
    }

    /// What of it is drawn.
    #[must_use]
    pub fn helper_seen(&self) -> Seen {
        Seen {
            door: self.helper.open,
            written: !self.helper.prompt.text().trim().is_empty(),
            ready: self.ready_kind().map(|_| self.helper.taken),
            writing: self.helper.writing,
            waits: self.helper_waits(),
            answer: self.helper.said.is_some().then_some(self.helper.serial),
            trouble: self.helper.trouble,
            filter: self.helper_filter().is_some(),
        }
    }

    /// The sentence the last ask left.
    #[must_use]
    pub const fn helper_trouble(&self) -> Option<Phrase> {
        self.helper.trouble
    }
}
