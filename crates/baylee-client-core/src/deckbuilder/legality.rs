//! The deck's standing while it is built: the format and list it is held to,
//! what [`baylee_cards::formats::validate`] finds, and how the builder says so.
//!
//! The check runs after every edit and the answer is kept, because a row asks
//! it as it is drawn. A sixty-card deck took 12 µs in a debug build (measured
//! 4.11.2026), so "after every edit" is what is true and no debounce stands
//! between a press and its answer. Nothing here refuses anything: saving a
//! deck is never refused for being illegal (`docs/banlists-and-formats.md`),
//! and the gateway's own verdict is the one a table reads.

use super::{BuildField, DeckBuilder, PoolCard, Zone};
use crate::banlist::ListEditor;
use crate::cardquery::ListShelf;
use crate::deckcheck;
use crate::i18n::{Lang, Phrase};
use baylee_cards::formats::{self, DeckCards, FREEFORM, Rules, SHAPES};
use baylee_cardtext::{ListBody, ListRow, ListRules, Problem, Report, Standing};
use baylee_core::ids::CardIndex;
use std::sync::Arc;

/// Ranked's Highlander, by the key a deck stores and the ranked desk asks
/// (`baylee_cards::ranked::admit`).
pub const HIGHLANDER: &str = "highlander";

/// The list a deck is being held to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChosenList {
    /// Its id at the gateway.
    pub id: String,
    /// What it is called; an official list's is its format's key.
    pub name: String,
    /// Whether it is an official list.
    pub builtin: bool,
    /// The format it keeps to, `freeform` for none.
    pub format: String,
    /// What it says, shared with whoever else reads it.
    pub rules: Arc<ListRules>,
}

/// One line of the overview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What is wrong, as one sentence.
    pub text: String,
    /// The pool slot of the card it is about, which a press opens.
    pub slot: Option<usize>,
}

/// What the builder says about the deck, in one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overview {
    /// The deck's standing; [`Standing::Unknown`] is never drawn as legal.
    pub standing: Standing,
    /// Legal or not, and for what.
    pub headline: String,
    /// How many cards it holds and how many the format takes.
    pub count: String,
    /// Every problem, each pointing at its card where it has one.
    pub problems: Vec<Line>,
    /// What could not be checked, and the cards with no script.
    pub notices: Vec<String>,
}

impl DeckBuilder {
    /// The format the deck is held to: the one chosen, else what its leaders
    /// make it, as the gateway reads a deck that does not say.
    #[must_use]
    pub fn format(&self) -> &str {
        if self.format.is_empty() {
            if self.commanders.is_empty() {
                FREEFORM
            } else {
                "commander"
            }
        } else {
            &self.format
        }
    }

    /// The format the check asks: a list's where it keeps to one, as a table
    /// holding that list would ask, else the deck's own.
    fn held_format(&self) -> &str {
        self.list
            .as_ref()
            .map(|list| list.format.as_str())
            .filter(|format| *format != FREEFORM)
            .unwrap_or_else(|| self.format())
    }

    /// Chooses the format. It is saved with the deck, so it is an edit.
    pub fn set_format(&mut self, format: &str) {
        if self.format != format {
            self.format = format.to_string();
            self.touch();
        }
    }

    /// Takes the format a stored deck says. Not an edit.
    pub fn keep_format(&mut self, format: &str) {
        self.format = format.to_string();
        self.recheck();
    }

    /// The formats a deck can be held to, in the order a picker offers them:
    /// none, then the ones a player reaches for first, then the rest. The
    /// gateway's table names them; without one, the shapes this build knows.
    /// Ranked's Highlander stands among them always: no catalog names it
    /// (its cards are Vintage's, its shape its own), and a deck the editor
    /// could not set to it was a deck ranked never offered (QA 06.12.2026,
    /// #11).
    #[must_use]
    pub fn format_choices(&self) -> Vec<String> {
        let mut keys: Vec<String> = match self.pool_facts.as_deref() {
            Some(table) if !table.is_empty() => table.formats().to_vec(),
            _ => SHAPES.iter().map(|(key, _)| (*key).to_string()).collect(),
        };
        if !keys.iter().any(|key| key == HIGHLANDER) {
            keys.push(HIGHLANDER.to_string());
        }
        keys.sort_by_key(|key| crate::filterdialog::format_rank(key));
        keys.insert(0, FREEFORM.to_string());
        keys
    }

    /// The list the deck is held to.
    #[must_use]
    pub const fn list(&self) -> Option<&ChosenList> {
        self.list.as_ref()
    }

    /// Holds the deck to a list, or to none. Not saved with the deck: a list
    /// is a question put to it, and the same deck meets another at the next
    /// table.
    pub fn set_list(&mut self, list: Option<ChosenList>) {
        self.list = list;
        self.recheck();
    }

    /// Takes the list `body` as what the deck is held to.
    pub fn hold_to(&mut self, body: &ListBody) {
        self.set_list(Some(ChosenList {
            id: body.row.id.clone(),
            name: body.row.name.clone(),
            builtin: body.row.builtin,
            format: body.row.format.clone(),
            rules: Arc::new(body.rules()),
        }));
    }

    /// What a list is called: an own list by its name, an official one by its
    /// format's.
    #[must_use]
    pub fn list_name(&self, row: &ListRow, lang: Lang) -> String {
        if row.builtin {
            deckcheck::format_name(&row.format, lang).to_string()
        } else {
            row.name.clone()
        }
    }

    /// The lists this account may use.
    #[must_use]
    pub fn lists(&self) -> &[ListRow] {
        &self.lists
    }

    /// Takes what `GET /banlists` answered, and rebuilds the results: a
    /// `list:` that said nothing a moment ago may now say something.
    pub fn set_lists(&mut self, lists: Vec<ListRow>, lang: Lang) {
        self.lists = lists;
        self.shelve_lists(lang);
    }

    /// Reads the lists again in another language, where a gateway has told
    /// them: an official list answers to what its format is called in it.
    pub fn relabel_lists(&mut self, lang: Lang) {
        if self.list_shelf.is_some() {
            self.shelve_lists(lang);
        }
    }

    fn shelve_lists(&mut self, lang: Lang) {
        self.list_shelf = Some(Arc::new(ListShelf::of(&self.lists, lang)));
        self.pool_revision = self.pool_revision.wrapping_add(1);
        self.refilter();
        self.refilter_list();
    }

    /// The lists a search may name, as a table is lent them; `None` until a
    /// gateway has told them.
    #[must_use]
    pub const fn list_shelf(&self) -> Option<&Arc<ListShelf>> {
        self.list_shelf.as_ref()
    }

    /// The list open in the editor.
    #[must_use]
    pub const fn list_editor(&self) -> Option<&ListEditor> {
        self.list_editor.as_ref()
    }

    /// Opens a list in the editor, keeping the search of one being saved.
    pub fn open_list(&mut self, body: &ListBody) {
        let search = self
            .list_editor
            .as_ref()
            .filter(|open| open.id() == Some(&body.row.id) || open.id().is_none())
            .map(|open| open.search.clone());
        let mut editor = ListEditor::of(body);
        if let Some(search) = search {
            editor.search = search;
        }
        self.list_editor = Some(editor);
        self.refilter_list();
        // A deck held to a list hears what the list now says.
        if self
            .list
            .as_ref()
            .is_some_and(|held| held.id == body.row.id)
        {
            self.hold_to(body);
        }
    }

    /// Opens a new empty list for the deck's format.
    pub fn open_new_list(&mut self, name: &str) {
        self.list_editor = Some(ListEditor::blank(name, self.format()));
        self.focus_on(BuildField::ListName);
    }

    /// Shuts the editor; what was not saved goes.
    pub fn close_list(&mut self) {
        self.list_editor = None;
        if matches!(self.focus, BuildField::ListName | BuildField::ListSearch) {
            self.focus_on(BuildField::Search);
        }
    }

    /// One change to the list in the editor.
    pub fn edit_list(&mut self, edit: impl FnOnce(&mut ListEditor, &[PoolCard])) {
        if let Some(list) = &mut self.list_editor {
            edit(list, &self.pool);
        }
    }

    /// The list's search, asked again.
    pub(super) fn refilter_list(&mut self) {
        let surface = crate::cardquery::Surface::POOL.with_pool_facts(self.pool_facts.as_deref());
        if let Some(list) = &mut self.list_editor {
            list.refilter(&self.pool, surface);
        }
    }

    /// A list went: out of the editor, and from under the deck.
    pub fn list_gone(&mut self, id: &str) {
        if self
            .list_editor
            .as_ref()
            .is_some_and(|list| list.id() == Some(id))
        {
            self.close_list();
        }
        if self.list.as_ref().is_some_and(|held| held.id == id) {
            self.set_list(None);
        }
    }

    /// What the last check found.
    #[must_use]
    pub const fn report(&self) -> &Report {
        &self.report
    }

    /// Asks the question again. Every edit lands here.
    pub(super) fn recheck(&mut self) {
        let report = self.check();
        if report != self.report {
            self.report = report;
        }
        self.refilter();
    }

    /// The deck as a check reads it: a leader sits among the main rows here
    /// (`set_commander` puts it there) and is one card, not a card in two
    /// places, so one copy of each is taken out, as the gateway's
    /// `loaded_deck` does.
    pub(super) fn cards(&self) -> (Vec<CardIndex>, Vec<CardIndex>, Vec<CardIndex>) {
        let copies = |zone: Zone| -> Vec<CardIndex> {
            self.entries(zone)
                .iter()
                .filter_map(|entry| {
                    self.pool
                        .get(entry.slot)
                        .map(|card| (CardIndex::new(card.index), entry.count))
                })
                .flat_map(|(card, count)| std::iter::repeat_n(card, usize::from(count)))
                .collect()
        };
        let mut main = copies(Zone::Main);
        let side = copies(Zone::Side);
        let leaders: Vec<CardIndex> = self
            .commanders
            .iter()
            .filter_map(|slot| self.pool.get(*slot))
            .map(|card| CardIndex::new(card.index))
            .collect();
        for leader in &leaders {
            if let Some(at) = main.iter().position(|card| card == leader) {
                main.swap_remove(at);
            }
        }
        (main, side, leaders)
    }

    fn check(&self) -> Report {
        let (main, side, leaders) = self.cards();
        if let Some(limits) = &self.limited {
            return limits.check(&main, &side, &leaders);
        }
        self.check_format(
            DeckCards {
                main: &main,
                side: &side,
                leaders: &leaders,
            },
            self.held_format(),
            self.list.as_ref().map(|list| &*list.rules),
        )
    }

    /// The open deck and saved variants must use the same catalog key and
    /// shape. Keep the saved format for the title and problem descriptions.
    fn check_format(&self, deck: DeckCards<'_>, format: &str, list: Option<&ListRules>) -> Report {
        let facts = self.pool_facts.as_deref();
        if format.eq_ignore_ascii_case(HIGHLANDER) {
            formats::validate_highlander(deck, facts, list)
        } else {
            formats::validate(
                deck,
                Rules {
                    format,
                    facts,
                    list,
                },
            )
        }
    }

    /// Whether the deck can be called anything yet: rows waiting for the
    /// pool, or a card it lost, stand between it and every word but this.
    fn undecided(&self) -> bool {
        !self.pending.is_empty() || !self.missing.is_empty() || !self.loaded()
    }

    /// The deck's standing, which [`Self::undecided`] holds back from legal.
    #[must_use]
    pub fn standing(&self) -> Standing {
        match self.report.standing() {
            Standing::Legal if self.undecided() => Standing::Unknown,
            standing => standing,
        }
    }

    /// The word a deck row wears: the first thing wrong with the card it
    /// shows, or `None` for a row with nothing against it.
    #[must_use]
    pub fn badge(&self, slot: usize) -> Option<Phrase> {
        let card = self.pool.get(slot)?.index;
        self.report.of(card).find_map(deckcheck::badge)
    }

    /// What is wrong with one card, for the card window.
    #[must_use]
    pub fn card_problems(&self, slot: usize, lang: Lang) -> Vec<String> {
        let Some(card) = self.pool.get(slot) else {
            return Vec::new();
        };
        self.report
            .of(card.index)
            .map(|problem| self.sentence(problem, lang))
            .collect()
    }

    /// The pool slot of the card with this registry index.
    fn slot_of_index(&self, index: u32) -> Option<usize> {
        self.slots.get(&index).copied()
    }

    /// A problem as the player reads it, cards by the names the pool gives
    /// them in the client's language.
    fn sentence(&self, problem: Problem, lang: Lang) -> String {
        let name = |card: u32| {
            self.slot_of_index(card)
                .and_then(|slot| self.pool.get(slot))
                .map_or_else(|| deckcheck::english_name(card), |card| card.name.clone())
        };
        deckcheck::problem(
            problem,
            deckcheck::Context {
                format: self.held_format(),
                list: &self.list_called(lang),
                lang,
            },
            &name,
        )
    }

    /// What the list the deck is held to is called: an official one by its
    /// format's name in this language, an own one as its owner wrote it.
    fn list_called(&self, lang: Lang) -> String {
        self.list.as_ref().map_or_else(String::new, |list| {
            if list.builtin {
                deckcheck::format_name(&list.name, lang).to_string()
            } else {
                list.name.clone()
            }
        })
    }

    /// How the deck's size reads against what the format takes.
    fn count_line(&self, lang: Lang) -> String {
        let have = self.counts().main;
        let have = have.to_string();
        if let Some(limits) = &self.limited {
            return Phrase::CheckCountExactly.fill(lang, &[&have, &limits.total.to_string()]);
        }
        let format = self.held_format();
        let shape = if format.eq_ignore_ascii_case(HIGHLANDER) {
            Some(formats::Shape::Highlander)
        } else {
            formats::shape_of(format)
        };
        match shape {
            Some(formats::Shape::Constructed) => Phrase::CheckCountAtLeast
                .fill(lang, &[&have, &formats::CONSTRUCTED_MIN.to_string()]),
            Some(formats::Shape::Highlander | formats::Shape::Commander) => {
                Phrase::CheckCountExactly.fill(lang, &[&have, &formats::SINGLETON_SIZE.to_string()])
            }
            None => Phrase::CheckCount.fill(lang, &[&have]),
        }
    }

    /// What the builder says about the deck.
    #[must_use]
    pub fn overview(&self, lang: Lang) -> Overview {
        let format = self.held_format();
        let named = if self.limited.is_some() {
            Phrase::EchoesTitle.text(lang).to_string()
        } else if self.list.is_some() {
            self.list_called(lang)
        } else {
            deckcheck::format_name(format, lang).to_string()
        };
        let standing = self.standing();
        let free = format == FREEFORM && self.list.is_none();
        let headline = match standing {
            Standing::Legal if free => Phrase::CheckFree.text(lang).to_string(),
            Standing::Legal => Phrase::CheckLegal.fill(lang, &[&named]),
            Standing::Illegal => {
                Phrase::CheckIllegal.fill_count(lang, self.report.problems.len(), &[&named])
            }
            Standing::Unknown => Phrase::CheckUnknown.fill(lang, &[&named]),
        };
        let problems = self
            .report
            .problems
            .iter()
            .map(|problem| Line {
                text: self.sentence(*problem, lang),
                slot: problem.card().and_then(|card| self.slot_of_index(card)),
            })
            .collect();
        let mut notices = Vec::new();
        let unchecked = &self.report.unchecked;
        if !self.loaded() {
            notices.push(Phrase::CheckWaitsForPool.text(lang).to_string());
        }
        if unchecked.statuses {
            notices.push(Phrase::CheckNoStatuses.text(lang).to_string());
        }
        if unchecked.shape {
            notices.push(Phrase::CheckNoShape.text(lang).to_string());
        }
        if !unchecked.cards.is_empty() {
            notices.push(Phrase::CheckCardsUnknown.fill_count(lang, unchecked.cards.len(), &[]));
        }
        if !self.report.unscripted.is_empty() {
            notices.push(Phrase::CheckUnscripted.fill_count(
                lang,
                self.report.unscripted.len(),
                &[],
            ));
        }
        Overview {
            standing,
            headline,
            count: self.count_line(lang),
            problems,
            notices,
        }
    }

    /// Validates a saved [`crate::prefs::DeckFormatVariant`] against its format
    /// and the currently available pool facts / active banlist.
    #[must_use]
    pub fn validate_variant(&self, variant: &crate::prefs::DeckFormatVariant) -> Report {
        let parse_copies = |rows: &[String]| -> Vec<CardIndex> {
            rows.iter()
                .filter_map(|row| baylee_core::deckrow::parse(row).ok())
                .filter_map(|row| {
                    self.slot_of(&row.name)
                        .and_then(|slot| self.pool.get(slot))
                        .map(|card| (CardIndex::new(card.index), row.count))
                })
                .flat_map(|(card, count)| {
                    std::iter::repeat_n(card, usize::try_from(count).unwrap_or(0))
                })
                .collect()
        };
        let mut main = parse_copies(&variant.cards);
        let side = parse_copies(&variant.sideboard);
        let leaders: Vec<CardIndex> = variant
            .commanders
            .iter()
            .filter_map(|name| self.slot_of(name).and_then(|s| self.pool.get(s)))
            .map(|card| CardIndex::new(card.index))
            .collect();
        for leader in &leaders {
            if let Some(at) = main.iter().position(|card| card == leader) {
                main.swap_remove(at);
            }
        }
        let list_rules = variant
            .banlist_id
            .as_deref()
            .and_then(|id| self.list.as_ref().filter(|l| l.id == id))
            .map(|l| &*l.rules);
        self.check_format(
            DeckCards {
                main: &main,
                side: &side,
                leaders: &leaders,
            },
            &variant.format,
            list_rules,
        )
    }
}
