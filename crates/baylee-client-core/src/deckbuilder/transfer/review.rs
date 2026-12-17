//! The import's review: the deck a paste was read as, as a list the player
//! may still change before taking it.
//!
//! A read deck used to be taken whole or not at all, and one card the pool
//! did not know made a deck nobody could save. The review stands between
//! reading and taking: every row can be counted up or down, moved to another
//! list, made the commander or removed; a name the pool does not know can be
//! answered with the card that was meant (a near spelling is offered, and
//! the search finds any other); a card can be added from the pool by the
//! search the builder has; and the deck is named here. What the player takes
//! is the review, not the paste.
//!
//! Nothing here touches the builder's deck. [`DeckBuilder::import_confirm`]
//! writes the review out as a [`Document`] and takes that through the
//! held-rows path every deck is loaded through.

use super::super::{BuildField, DeckBuilder, Named};
use super::{Stage, Transfer};
use crate::cardsearch::{SearchBox, pool_card_matches};
use crate::textbuf::TextBuffer;
use baylee_deckio::{Card, Document, Zone};

/// The most copies a row of the review is counted up to. A file may name
/// more ([`baylee_core::deckrow::MAX_COUNT`]); the stepper stops here.
pub const MOST_COPIES: u32 = 999;

/// The most pool cards the review's search lists.
pub const RESULTS: usize = 120;

/// The most near spellings offered for a name being replaced.
pub const NEAREST: usize = 12;

/// The most unknown names a near spelling is looked up for when a deck is
/// read: each asks the whole pool, and a paste of two hundred unknown names
/// is a list in another game's cards, not two hundred typing mistakes.
const GUESSES: usize = 40;

/// Which rows the review shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shown {
    /// Every row.
    #[default]
    All,
    /// The rows whose name the pool does not know.
    Unknown,
    /// The rows whose card the engine does not play yet
    /// ([`super::super::Coverage::Unimplemented`]).
    Stubs,
}

/// One row of the review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewRow {
    /// The row as it will be taken: its list, its count, its name and the
    /// printing the file chose.
    pub card: Card,
    /// The pool card its name resolves to, once the pool has arrived and
    /// knows it.
    pub slot: Option<usize>,
    /// A pool card whose name is a letter or two away from this unknown
    /// one: "did you mean". Offered, never taken unasked.
    pub guess: Option<usize>,
    /// What a flavor name had to do with reading this row.
    pub flavor: Flavor,
}

/// What a flavor name had to do with a row of the review.
///
/// A flavor name only ever leads *in*: a row read through one carries its
/// card's own name from then on, and not the printing the name was read off
/// (a Universes Beyond or Secret Lair print;
/// [`crate::deckbuilder::without_flavor_printing`] says what that does and
/// does not promise).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Flavor {
    /// Nothing: the row names its card by a name of its own, or no card.
    #[default]
    None,
    /// The file named the card by this flavor name.
    Read(String),
    /// The name is a flavor name more than one card prints, so the row
    /// names neither.
    Shared,
    /// The guess is a near spelling of one of the guessed card's flavor
    /// names, so taking it reads the row as that name would have been.
    Guessed,
}

/// One list of the review, as it is drawn: the rows the filter shows, and
/// the copies in all of its rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// Which list.
    pub zone: Zone,
    /// Copies across every row of the list, shown or not.
    pub copies: u64,
    /// The shown rows, as indices into [`Review::rows`].
    pub rows: Vec<usize>,
}

/// What the review holds, counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    /// Rows, in every list.
    pub rows: usize,
    /// Copies the import would take: every list but the maybeboard, without
    /// the names the pool does not know.
    pub taking: u64,
    /// Copies in the commander's list.
    pub commander: u64,
    /// Copies in the main deck.
    pub main: u64,
    /// Copies in the sideboard.
    pub side: u64,
    /// Copies in the maybeboard, which no deck stores.
    pub maybe: u64,
    /// Rows whose name the pool does not know (none until it has arrived).
    pub unknown: usize,
    /// Rows whose card the engine does not play yet.
    pub stubs: usize,
}

/// What taking the review would do that the player is asked about first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asking {
    /// Rows left out because the pool does not know their names.
    pub unknown: usize,
    /// Whether the deck in the builder has changes nobody saved, which the
    /// new deck replaces.
    pub unsaved: bool,
}

/// A read-only view of a review row or a search hit. It lives inside the
/// review so closing the import cannot leave another card pinned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardRead {
    /// Pool slot the row resolved to at the time of the tap.
    pub slot: usize,
    /// Original import row, including its print and finish. None for search.
    pub row: Option<usize>,
    /// Show the reverse of a two-sided print.
    pub back: bool,
}

/// The read deck, under the player's hands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Review {
    /// The deck's name, as it will be taken.
    name: TextBuffer,
    /// The game format the file named, carried through unchanged.
    format: Option<String>,
    rows: Vec<ReviewRow>,
    /// The search over the pool: adds a card, or answers [`Self::replacing`].
    search: SearchBox,
    /// What the search found, as pool slots.
    results: Vec<usize>,
    /// The row whose unknown name the next pick replaces.
    replacing: Option<usize>,
    shown: Shown,
    /// Whether the rows are added to the deck in the builder instead of
    /// replacing it.
    merge: bool,
    /// Whether the pasted text is shown under the list.
    raw: bool,
    /// Changes made since the deck was read.
    edits: u32,
    /// The question standing between the player and the import.
    asking: Option<Asking>,
    reading: Option<CardRead>,
}

impl Review {
    /// The review of a read deck, nothing resolved yet.
    pub(super) fn of(document: &Document) -> Self {
        Self {
            name: TextBuffer::new(document.name.as_deref().unwrap_or_default().trim()),
            format: document.format.clone(),
            rows: document
                .cards
                .iter()
                .cloned()
                .map(|card| ReviewRow {
                    card,
                    slot: None,
                    guess: None,
                    flavor: Flavor::None,
                })
                .collect(),
            ..Self::default()
        }
    }

    /// The deck's name.
    #[must_use]
    pub fn name(&self) -> &TextBuffer {
        &self.name
    }

    /// The search box.
    #[must_use]
    pub fn search(&self) -> &TextBuffer {
        &self.search.field
    }

    /// Every row, in the order the file had them; added rows last.
    #[must_use]
    pub fn rows(&self) -> &[ReviewRow] {
        &self.rows
    }

    /// What the search found, as pool slots.
    #[must_use]
    pub fn results(&self) -> &[usize] {
        &self.results
    }

    /// The row whose name the next pick replaces.
    #[must_use]
    pub fn replacing(&self) -> Option<usize> {
        self.replacing
    }

    /// Whether the search stands in the list's place: something is typed, or
    /// a name is being replaced.
    #[must_use]
    pub fn searching(&self) -> bool {
        self.replacing.is_some() || !self.search.field.text().trim().is_empty()
    }

    /// Which rows are shown.
    #[must_use]
    pub fn shown(&self) -> Shown {
        self.shown
    }

    /// Whether the rows are added to the deck in the builder.
    #[must_use]
    pub fn merge(&self) -> bool {
        self.merge
    }

    /// Whether the pasted text is shown.
    #[must_use]
    pub fn raw(&self) -> bool {
        self.raw
    }

    /// Whether anything was changed since the deck was read.
    #[must_use]
    pub fn edited(&self) -> bool {
        self.edits > 0
    }

    /// The question asked before the import, while it stands.
    #[must_use]
    pub fn asking(&self) -> Option<Asking> {
        self.asking
    }

    /// A card opened for inspection. This does not edit the review.
    #[must_use]
    pub fn reading(&self) -> Option<CardRead> {
        self.reading
    }

    /// Whether a row is one the pool was asked about and does not know.
    #[must_use]
    pub fn unknown(row: &ReviewRow, loaded: bool) -> bool {
        loaded && row.slot.is_none()
    }

    /// The main deck's cards that will not play as printed, by the name the
    /// player reads, once each, and how many copies: what the deck check will
    /// say of the same list once it is taken (`DeckBuilder::shaky_names`),
    /// so the review does not call it all playable where the check then
    /// counts eight cards short (QA 07.12.2026).
    #[must_use]
    pub fn shaky(&self, deck: &DeckBuilder) -> (Vec<String>, u64) {
        let mut names: Vec<String> = Vec::new();
        let mut copies = 0;
        for row in self.rows.iter().filter(|row| row.card.zone == Zone::Main) {
            let Some(card) = row.slot.and_then(|slot| deck.card(slot)) else {
                continue;
            };
            if card.coverage.trustworthy() {
                continue;
            }
            copies += u64::from(row.card.count);
            if !names.contains(&card.name) {
                names.push(card.name.clone());
            }
        }
        (names, copies)
    }

    /// The lists in drawing order (commander, main deck, sideboard,
    /// maybeboard), each with the rows the filter shows. A list with no row
    /// to show is left out.
    #[must_use]
    pub fn sections(&self, deck: &DeckBuilder) -> Vec<Section> {
        let loaded = deck.loaded();
        [Zone::Commander, Zone::Main, Zone::Side, Zone::Maybe]
            .into_iter()
            .filter_map(|zone| {
                let mut copies = 0;
                let mut rows = Vec::new();
                for (at, row) in self.rows.iter().enumerate() {
                    if row.card.zone != zone {
                        continue;
                    }
                    copies += u64::from(row.card.count);
                    let show = match self.shown {
                        Shown::All => true,
                        Shown::Unknown => Self::unknown(row, loaded),
                        Shown::Stubs => stub(deck, row),
                    };
                    if show {
                        rows.push(at);
                    }
                }
                (!rows.is_empty()).then_some(Section { zone, copies, rows })
            })
            .collect()
    }

    /// The review, counted.
    #[must_use]
    pub fn totals(&self, deck: &DeckBuilder) -> Totals {
        let loaded = deck.loaded();
        let mut totals = Totals {
            rows: self.rows.len(),
            ..Totals::default()
        };
        for row in &self.rows {
            let copies = u64::from(row.card.count);
            match row.card.zone {
                Zone::Commander => totals.commander += copies,
                Zone::Main => totals.main += copies,
                Zone::Side => totals.side += copies,
                Zone::Maybe => totals.maybe += copies,
            }
            let unknown = Self::unknown(row, loaded);
            if unknown {
                totals.unknown += 1;
            }
            if stub(deck, row) {
                totals.stubs += 1;
            }
            if row.card.zone != Zone::Maybe && !unknown {
                totals.taking += copies;
            }
        }
        totals
    }

    /// The review as the document that is taken, the names left out of it
    /// because the pool does not know them, and the flavor names among them
    /// that more than one card prints.
    ///
    /// Before the pool has arrived nothing is known to be unknown, so every
    /// row is taken and held by name, as a stored deck's rows are.
    fn document(&self, loaded: bool) -> (Document, Vec<String>, Vec<String>) {
        let mut left_out = Vec::new();
        let mut shared = Vec::new();
        let mut cards = Vec::new();
        for row in &self.rows {
            if Self::unknown(row, loaded) && row.card.zone != Zone::Maybe {
                if row.flavor == Flavor::Shared {
                    shared.push(row.card.name.clone());
                } else {
                    left_out.push(row.card.name.clone());
                }
            } else {
                cards.push(row.card.clone());
            }
        }
        let name = self.name.text().trim();
        (
            Document {
                name: (!name.is_empty()).then(|| name.to_string()),
                format: self.format.clone(),
                cards,
                ..Document::default()
            },
            left_out,
            shared,
        )
    }

    /// Every row the file named by a flavor name, as that name and the
    /// card's own: what the import says it read them as.
    fn flavor_read(&self, deck: &DeckBuilder) -> Vec<(String, String)> {
        self.rows
            .iter()
            .filter(|row| row.card.zone != Zone::Maybe)
            .filter_map(|row| {
                let Flavor::Read(typed) = &row.flavor else {
                    return None;
                };
                let card = row.slot.and_then(|slot| deck.card(slot))?;
                Some((typed.clone(), card.english_name.clone()))
            })
            .collect()
    }
}

/// Whether a row's card is one the engine does not play yet.
fn stub(deck: &DeckBuilder, row: &ReviewRow) -> bool {
    row.slot
        .and_then(|slot| deck.card(slot))
        .is_some_and(|card| card.coverage == super::super::Coverage::Unimplemented)
}

/// A printing choice says nothing: the row plays the default printing.
fn plain(card: &Card) -> bool {
    card.set.is_none()
        && card.collector_number.is_none()
        && card.lang.is_none()
        && card.finish.is_none()
        && card.scryfall_id.is_none()
        && card.note.is_none()
        && card.choices == baylee_core::card_metadata::DeckChoices::default()
}

/// How far two folded names are apart: the fewest single-letter edits
/// (insert, delete, replace, swap two neighbours) that turn one into the
/// other, or `None` when that is more than `most`.
fn distance(a: &[char], b: &[char], most: usize, rows: &mut [Vec<usize>; 3]) -> Option<usize> {
    if a.len().abs_diff(b.len()) > most {
        return None;
    }
    let [before, last, row] = rows;
    last.clear();
    last.extend(0..=b.len());
    before.clear();
    before.resize(b.len() + 1, 0);
    row.clear();
    row.resize(b.len() + 1, 0);
    for i in 1..=a.len() {
        row[0] = i;
        let mut least = i;
        for j in 1..=b.len() {
            let replace = last[j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut cost = (last[j] + 1).min(row[j - 1] + 1).min(replace);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                cost = cost.min(before[j - 2] + 1);
            }
            row[j] = cost;
            least = least.min(cost);
        }
        // Every later row costs at least this one's least.
        if least > most {
            return None;
        }
        std::mem::swap(before, last);
        std::mem::swap(last, row);
    }
    (last[b.len()] <= most).then_some(last[b.len()])
}

/// Reads a row as the card its flavor name names: the card's English name,
/// none of the flavor printing, and the name the file gave kept aside.
///
/// The printing goes as a held row's does (`without_flavor_printing`): the
/// set, number and id are the flavor printing's, and its language, finish
/// and choices stay.
fn read_as_flavor(row: &mut ReviewRow, english: &str) {
    let typed = std::mem::replace(&mut row.card.name, english.to_string());
    row.card.set = None;
    row.card.collector_number = None;
    row.card.scryfall_id = None;
    row.flavor = Flavor::Read(typed);
}

/// A name as it is compared: folded by [`crate::prose::sort_key`], with a
/// typographic apostrophe read as the plain one.
fn folded(name: &str) -> Vec<char> {
    crate::prose::sort_key(name.trim())
        .chars()
        .map(|c| if c == '\u{2019}' { '\'' } else { c })
        .collect()
}

/// One pool card's names, folded for comparing.
struct Spelling {
    english: Vec<char>,
    /// The name the pool shows, where it is not the English one.
    shown: Option<Vec<char>>,
    /// The flavor names only this card prints. Not the shared ones: a near
    /// spelling of a name two cards print would be a guess at one of them.
    flavor: Vec<Vec<char>>,
}

impl DeckBuilder {
    /// The open import's review, while a read deck waits to be taken.
    #[must_use]
    pub fn import_review(&self) -> Option<&Review> {
        match &self.transfer {
            Some(Transfer::Import(importing)) if importing.ready() => importing.review.as_deref(),
            _ => None,
        }
    }

    fn review_mut(&mut self) -> Option<&mut Review> {
        match &mut self.transfer {
            Some(Transfer::Import(importing)) if importing.ready() => {
                importing.review.as_deref_mut()
            }
            _ => None,
        }
    }

    /// Inspect a resolved row or a current search hit without taking it.
    /// Ignore stale taps after a query change or a row replacement.
    pub fn import_read(&mut self, slot: usize, row: Option<usize>) {
        let Some(review) = self.review_mut() else {
            return;
        };
        let shown = match row {
            Some(at) => {
                !review.searching() && review.rows.get(at).and_then(|r| r.slot) == Some(slot)
            }
            None => review.searching() && review.results.contains(&slot),
        };
        if shown && review.asking.is_none() && review.reading.is_none() {
            review.reading = Some(CardRead {
                slot,
                row,
                back: false,
            });
            self.import_blur();
        }
    }

    /// Turn over the card without touching the imported list.
    pub fn import_flip(&mut self) {
        if let Some(reading) = self.review_mut().and_then(|review| review.reading.as_mut()) {
            reading.back = !reading.back;
        }
    }

    /// Return to the review or its search, preserving an unresolved name.
    pub fn import_stop_reading(&mut self) {
        if let Some(review) = self.review_mut() {
            review.reading = None;
        }
    }

    /// One change to the review, with the builder to read: the dialog is
    /// taken out for as long as it lasts, so the pool can be asked.
    fn in_review<R>(&mut self, edit: impl FnOnce(&mut Review, &Self) -> R) -> Option<R> {
        let mut transfer = self.transfer.take();
        let out = match &mut transfer {
            Some(Transfer::Import(importing)) if importing.ready() => importing
                .review
                .as_deref_mut()
                .map(|review| edit(review, &*self)),
            _ => None,
        };
        self.transfer = transfer;
        out
    }

    /// Every pool card's names as they are compared: the English one, the
    /// shown one where it is another, and the flavor names only it prints.
    /// Folded once for a round of asking, because folding the pool again for
    /// every unknown name is most of the work.
    fn spellings(&self) -> Vec<Spelling> {
        self.pool
            .iter()
            .map(|card| Spelling {
                english: folded(&card.english_name),
                shown: (card.name != card.english_name).then(|| folded(&card.name)),
                flavor: card.flavor_names.iter().map(|name| folded(name)).collect(),
            })
            .collect()
    }

    /// The pool cards nearest a name by spelling, nearest first: at most
    /// `most` of them, none further than `far` edits away.
    fn nearest(&self, spellings: &[Spelling], name: &str, most: usize, far: usize) -> Vec<usize> {
        self.nearest_read(spellings, name, most, far)
            .into_iter()
            .map(|(slot, _)| slot)
            .collect()
    }

    /// [`Self::nearest`], and with each card whether it was reached only
    /// through one of its flavor names: nearer to one of those than to any
    /// name of its own.
    fn nearest_read(
        &self,
        spellings: &[Spelling],
        name: &str,
        most: usize,
        far: usize,
    ) -> Vec<(usize, bool)> {
        let wanted = folded(name);
        if wanted.len() < 3 {
            return Vec::new();
        }
        let nearer = |best: Option<usize>, other: Option<usize>| match (best, other) {
            (Some(b), Some(o)) => Some(b.min(o)),
            (b, o) => b.or(o),
        };
        let mut rows = [Vec::new(), Vec::new(), Vec::new()];
        let mut found: Vec<(usize, usize, bool)> = Vec::new();
        for (slot, spelling) in spellings.iter().enumerate() {
            let mut own = distance(&wanted, &spelling.english, far, &mut rows);
            if let Some(shown) = &spelling.shown {
                own = nearer(own, distance(&wanted, shown, far, &mut rows));
            }
            let mut flavor = None;
            for alias in &spelling.flavor {
                flavor = nearer(flavor, distance(&wanted, alias, far, &mut rows));
            }
            match (own, flavor) {
                (Some(own), Some(flavor)) if flavor < own => found.push((flavor, slot, true)),
                (Some(own), _) => found.push((own, slot, false)),
                (None, Some(flavor)) => found.push((flavor, slot, true)),
                (None, None) => {}
            }
        }
        found.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| self.keys[a.1].cmp(&self.keys[b.1]))
        });
        found
            .into_iter()
            .take(most)
            .map(|(_, slot, flavored)| (slot, flavored))
            .collect()
    }

    /// Asks the pool about every row again: when a deck is read, when the
    /// pool arrives and when it learns names in another language.
    ///
    /// A row the file named by a flavor name is read as its card here, once:
    /// it takes the card's English name and drops the flavor printing
    /// (`without_flavor_printing`), and [`Flavor::Read`] keeps the name the
    /// file gave for the import to say. A name more than one card prints as
    /// a flavor name is read as neither and gets no guess, which could only
    /// pick one of them.
    pub(in crate::deckbuilder) fn review_resolve(&mut self) {
        self.in_review(|review, deck| {
            let loaded = deck.loaded();
            let mut spellings = None;
            let mut guessed = 0;
            for row in &mut review.rows {
                let named = deck.named(&row.card.name);
                row.slot = named.slot();
                row.guess = None;
                match named {
                    Named::Flavor(slot) => {
                        if let Some(card) = deck.card(slot) {
                            read_as_flavor(row, &card.english_name);
                        }
                    }
                    Named::Shared => row.flavor = Flavor::Shared,
                    // A row read through a flavor name carries its card's
                    // own name from then on, and still says how it was read.
                    Named::Card(_) if matches!(row.flavor, Flavor::Read(_)) => {}
                    Named::Card(_) | Named::Unknown => row.flavor = Flavor::None,
                }
                if named == Named::Unknown && loaded && guessed < GUESSES {
                    guessed += 1;
                    // A typing mistake: a letter in six, three at most.
                    let far = (folded(&row.card.name).len() / 6).clamp(1, 3);
                    let spellings = spellings.get_or_insert_with(|| deck.spellings());
                    if let Some(&(slot, flavored)) =
                        deck.nearest_read(spellings, &row.card.name, 1, far).first()
                    {
                        row.guess = Some(slot);
                        if flavored {
                            row.flavor = Flavor::Guessed;
                        }
                    }
                }
            }
        });
        self.review_refilter();
    }

    /// Reads the review's search again and asks the pool: the matches by
    /// name, those that begin with what was typed first; or, while a name is
    /// being replaced and nothing is typed, its nearest spellings.
    fn review_refilter(&mut self) {
        self.in_review(|review, deck| {
            let surface =
                crate::cardquery::Surface::POOL.with_pool_facts(deck.pool_facts.as_deref());
            let text = review.search.field.text().trim().to_string();
            review.results = if text.is_empty() {
                review
                    .replacing
                    .and_then(|at| review.rows.get(at))
                    .map_or_default(|row| {
                        let far = (folded(&row.card.name).len() / 3).max(3);
                        deck.nearest(&deck.spellings(), &row.card.name, NEAREST, far)
                    })
            } else {
                let query = review.search.parsed();
                let typed = crate::prose::sort_key(&text);
                let mut found: Vec<usize> = deck
                    .pool
                    .iter()
                    .enumerate()
                    .filter(|(_, card)| pool_card_matches(&query, card, surface))
                    .map(|(slot, _)| slot)
                    .collect();
                found.sort_by(|a, b| {
                    let begins = |slot: &usize| !deck.keys[*slot].starts_with(&typed);
                    begins(a)
                        .cmp(&begins(b))
                        .then_with(|| deck.keys[*a].cmp(&deck.keys[*b]))
                });
                found.truncate(RESULTS);
                found
            };
        });
    }

    /// One edit of the review's own boxes; the search is asked again when
    /// its words changed.
    pub(in crate::deckbuilder) fn edit_review_buffer(
        &mut self,
        field: BuildField,
        edit: impl FnOnce(&mut TextBuffer),
    ) {
        let Some(review) = self.review_mut() else {
            return;
        };
        let buffer = if field == BuildField::ImportName {
            &mut review.name
        } else {
            &mut review.search.field
        };
        let before = buffer.text().to_owned();
        edit(buffer);
        if buffer.text() == before {
            return;
        }
        if field == BuildField::ImportName {
            // A deck's name is one line, and no longer than a file may say.
            let kept: String = buffer
                .text()
                .chars()
                .filter(|c| !c.is_control())
                .take(baylee_deckio::MAX_NAME)
                .collect();
            if kept != buffer.text() {
                let caret = buffer.cursor().min(kept.len());
                let caret = (0..=caret)
                    .rev()
                    .find(|at| kept.is_char_boundary(*at))
                    .unwrap_or(0);
                buffer.set(&kept, caret, None);
            }
            review.edits += 1;
        } else {
            self.review_refilter();
        }
    }

    /// The review's box a builder field names, or `None` when no review is
    /// open or the field is not one of its two.
    pub(in crate::deckbuilder) fn review_buffer(&self, field: BuildField) -> Option<&TextBuffer> {
        let review = self.import_review()?;
        match field {
            BuildField::ImportName => Some(&review.name),
            BuildField::ImportSearch => Some(&review.search.field),
            _ => None,
        }
    }

    /// Whether the caret is in one of the review's boxes.
    #[must_use]
    pub fn import_typing(&self) -> bool {
        matches!(
            self.focus,
            BuildField::ImportName | BuildField::ImportSearch
        ) && self.import_review().is_some()
    }

    /// Takes the caret out of the review's boxes.
    pub fn import_blur(&mut self) {
        if matches!(
            self.focus,
            BuildField::ImportName | BuildField::ImportSearch
        ) {
            self.focus_on(BuildField::Search);
        }
    }

    /// One copy more or fewer of a row; never under one, and a commander
    /// stays the one card it is. Answers whether the count changed.
    pub fn import_row_step(&mut self, at: usize, more: bool) -> bool {
        let Some(review) = self.review_mut() else {
            return false;
        };
        let Some(row) = review.rows.get_mut(at) else {
            return false;
        };
        if row.card.zone == Zone::Commander {
            return false;
        }
        let next = if more {
            row.card
                .count
                .saturating_add(1)
                .min(MOST_COPIES.max(row.card.count))
        } else {
            row.card.count.saturating_sub(1).max(1)
        };
        if next == row.card.count {
            return false;
        }
        row.card.count = next;
        review.edits += 1;
        true
    }

    /// Takes a row out of the review.
    pub fn import_row_remove(&mut self, at: usize) {
        let Some(review) = self.review_mut() else {
            return;
        };
        if at >= review.rows.len() {
            return;
        }
        review.rows.remove(at);
        review.edits += 1;
        review.replacing = match review.replacing {
            Some(row) if row == at => None,
            Some(row) if row > at => Some(row - 1),
            other => other,
        };
        self.review_refilter();
    }

    /// Moves a row to the main deck, the sideboard or the maybeboard. The
    /// commander's list is [`Self::import_row_lead`]'s.
    pub fn import_row_move(&mut self, at: usize, zone: Zone) {
        if zone == Zone::Commander {
            return;
        }
        let Some(review) = self.review_mut() else {
            return;
        };
        if let Some(row) = review.rows.get_mut(at)
            && row.card.zone != zone
        {
            row.card.zone = zone;
            review.edits += 1;
        }
    }

    /// Whether a row's card may be made the commander: one the rules seat as
    /// a leader, or one that pairs with the commander already named.
    #[must_use]
    pub fn import_row_can_lead(&self, at: usize) -> bool {
        let Some(review) = self.import_review() else {
            return false;
        };
        let Some(card) = review
            .rows
            .get(at)
            .and_then(|row| row.slot)
            .and_then(|slot| self.card(slot))
        else {
            return false;
        };
        card.commander
            || review.rows.iter().enumerate().any(|(other, row)| {
                other != at
                    && row.card.zone == Zone::Commander
                    && row
                        .slot
                        .and_then(|slot| self.card(slot))
                        .is_some_and(|leader| leader.partners.contains(&card.index))
            })
    }

    /// Makes a row's card the commander, or takes the mark off again.
    ///
    /// One copy leads: a row of several keeps the rest in the main deck. A
    /// commander already named stays only where the two may lead together
    /// (CR 702.124); otherwise it goes back to the main deck.
    pub fn import_row_lead(&mut self, at: usize) {
        if self
            .import_review()
            .and_then(|review| review.rows.get(at))
            .is_some_and(|row| row.card.zone == Zone::Commander)
        {
            if let Some(review) = self.review_mut() {
                review.rows[at].card.zone = Zone::Main;
                review.edits += 1;
            }
            return;
        }
        if !self.import_row_can_lead(at) {
            return;
        }
        self.in_review(|review, deck| {
            let Some(index) = review.rows[at]
                .slot
                .and_then(|slot| deck.card(slot))
                .map(|card| card.index)
            else {
                return;
            };
            let pairs = |row: &ReviewRow| {
                row.slot
                    .and_then(|slot| deck.card(slot))
                    .is_some_and(|leader| {
                        leader.partners.contains(&index)
                            || review_partner(deck, index, leader.index)
                    })
            };
            let mut kept = false;
            for (other, row) in review.rows.iter_mut().enumerate() {
                if other == at || row.card.zone != Zone::Commander {
                    continue;
                }
                // One partner at most, and only one that pairs.
                if !kept && pairs(row) {
                    kept = true;
                } else {
                    row.card.zone = Zone::Main;
                }
            }
            let row = &mut review.rows[at];
            if row.card.count > 1 {
                let mut rest = row.clone();
                rest.card.count -= 1;
                rest.card.zone = Zone::Main;
                row.card.count = 1;
                review.rows.insert(at + 1, rest);
                if let Some(replacing) = &mut review.replacing
                    && *replacing > at
                {
                    *replacing += 1;
                }
            }
            review.rows[at].card.zone = Zone::Commander;
            review.edits += 1;
        });
    }

    /// Answers an unknown name with the near spelling the review offered.
    /// The printing the file chose stays: it is the same card, misspelled.
    /// A near spelling of a flavor name is read as that name is
    /// ([`Flavor::Read`]), without the flavor printing.
    pub fn import_row_guess(&mut self, at: usize) {
        self.in_review(|review, deck| {
            let Some(row) = review.rows.get_mut(at) else {
                return;
            };
            let Some((slot, card)) = row.guess.and_then(|slot| Some((slot, deck.card(slot)?)))
            else {
                return;
            };
            if row.flavor == Flavor::Guessed {
                read_as_flavor(row, &card.english_name);
            } else {
                row.card.name.clone_from(&card.english_name);
            }
            row.slot = Some(slot);
            row.guess = None;
            review.edits += 1;
            if review.replacing == Some(at) {
                review.replacing = None;
            }
        });
        self.review_refilter();
    }

    /// Starts replacing a row's name: the search stands in the list's place
    /// with the nearest spellings, and the next pick answers the row.
    pub fn import_row_replace(&mut self, at: usize) {
        let Some(review) = self.review_mut() else {
            return;
        };
        if at >= review.rows.len() {
            return;
        }
        review.replacing = Some(at);
        review.search.field.clear();
        self.focus_on(BuildField::ImportSearch);
        self.review_refilter();
    }

    /// A card of the search, picked: it answers the name being replaced, or
    /// one copy of it goes to the main deck (`side`: the sideboard), onto
    /// the row that already holds it there.
    pub fn import_pick(&mut self, slot: usize, side: bool) {
        let replaced = self
            .in_review(|review, deck| {
                let Some(card) = deck.card(slot) else {
                    return false;
                };
                if let Some(at) = review.replacing.take() {
                    if let Some(row) = review.rows.get_mut(at) {
                        // Another card than the file named, so the printing
                        // the file chose is not one of its printings.
                        row.card = Card {
                            zone: row.card.zone,
                            count: row.card.count,
                            name: card.english_name.clone(),
                            set: None,
                            collector_number: None,
                            lang: None,
                            finish: None,
                            scryfall_id: None,
                            choices: baylee_core::card_metadata::DeckChoices::default(),
                            note: row.card.note.clone(),
                        };
                        row.slot = Some(slot);
                        row.guess = None;
                        row.flavor = Flavor::None;
                        review.edits += 1;
                    }
                    review.search.field.clear();
                    return true;
                }
                let zone = if side { Zone::Side } else { Zone::Main };
                match review
                    .rows
                    .iter_mut()
                    .find(|row| row.slot == Some(slot) && row.card.zone == zone && plain(&row.card))
                {
                    Some(row) => {
                        row.card.count = row
                            .card
                            .count
                            .saturating_add(1)
                            .min(MOST_COPIES.max(row.card.count));
                    }
                    None => review.rows.push(ReviewRow {
                        card: Card {
                            zone,
                            count: 1,
                            name: card.english_name.clone(),
                            set: None,
                            collector_number: None,
                            lang: None,
                            finish: None,
                            scryfall_id: None,
                            choices: baylee_core::card_metadata::DeckChoices::default(),
                            note: None,
                        },
                        slot: Some(slot),
                        guess: None,
                        flavor: Flavor::None,
                    }),
                }
                review.edits += 1;
                false
            })
            .unwrap_or(false);
        if replaced {
            self.import_blur();
            self.review_refilter();
        }
    }

    /// How many copies of a pool card the review holds, outside the
    /// maybeboard: the badge on a row of the search.
    #[must_use]
    pub fn import_held(&self, slot: usize) -> u64 {
        self.import_review().map_or(0, |review| {
            review
                .rows
                .iter()
                .filter(|row| row.slot == Some(slot) && row.card.zone != Zone::Maybe)
                .map(|row| u64::from(row.card.count))
                .sum()
        })
    }

    /// Puts the search away: its words, and the name it was replacing.
    pub fn import_search_close(&mut self) {
        if let Some(review) = self.review_mut() {
            review.replacing = None;
            review.search.field.clear();
        }
        self.import_blur();
        self.review_refilter();
    }

    /// Shows every row, or only the ones to look at.
    pub fn import_show(&mut self, shown: Shown) {
        if let Some(review) = self.review_mut()
            && review.shown != shown
        {
            review.shown = shown;
        }
    }

    /// Adds the rows to the deck in the builder, or replaces it with them.
    pub fn import_merge(&mut self, merge: bool) {
        if let Some(review) = self.review_mut()
            && review.merge != merge
        {
            review.merge = merge;
        }
    }

    /// Shows the pasted text under the list, or hides it again.
    pub fn import_raw(&mut self) {
        if let Some(review) = self.review_mut() {
            review.raw = !review.raw;
        }
    }

    /// Puts the review back to what was read: every change goes.
    pub fn import_reset(&mut self) {
        let Some(Transfer::Import(importing)) = &mut self.transfer else {
            return;
        };
        let Stage::Ready { read, .. } = &importing.stage else {
            return;
        };
        let kept = importing.review.take().unwrap_or_default();
        importing.review = Some(Box::new(Review {
            shown: kept.shown,
            merge: kept.merge,
            raw: kept.raw,
            ..Review::of(&read.document)
        }));
        self.import_blur();
        self.review_resolve();
    }

    /// Takes the question away without importing.
    pub fn import_ask_dismiss(&mut self) {
        if let Some(review) = self.review_mut() {
            review.asking = None;
        }
    }

    /// What taking the review now would have to ask first, if anything.
    pub(super) fn review_question(&self) -> Option<Asking> {
        let review = self.import_review()?;
        let unknown = review.totals(self).unknown
            - review
                .rows
                .iter()
                .filter(|row| row.card.zone == Zone::Maybe && Review::unknown(row, self.loaded()))
                .count();
        let unsaved = !review.merge && self.dirty();
        (unknown > 0 || unsaved).then_some(Asking { unknown, unsaved })
    }

    /// Stands the question in front of the import.
    pub(super) fn review_ask(&mut self, asking: Asking) {
        if let Some(review) = self.review_mut() {
            review.asking = Some(asking);
        }
        self.import_blur();
    }

    /// The review as it is taken.
    pub(super) fn review_taken(&self) -> Option<Reviewed> {
        let review = self.import_review()?;
        let (document, left_out, shared) = review.document(self.loaded());
        let totals = review.totals(self);
        Some(Reviewed {
            document,
            left_out,
            shared,
            flavor_read: review.flavor_read(self),
            merge: review.merge,
            leaderless: totals.commander == 0 && totals.main == 100,
        })
    }
}

/// A review, written out to be taken.
pub(super) struct Reviewed {
    /// The rows the pool knows, or all of them before it has arrived.
    pub document: Document,
    /// The names left out because the pool does not know them.
    pub left_out: Vec<String>,
    /// The names left out because more than one card prints them as a
    /// flavor name.
    pub shared: Vec<String>,
    /// The rows the file named by a flavor name: that name, and the card's.
    pub flavor_read: Vec<(String, String)>,
    /// Whether the rows are added to the deck in the builder.
    pub merge: bool,
    /// The list names no commander and its main deck is a Commander deck's
    /// hundred cards, the left-out names counted: the player probably wants
    /// to set one.
    pub leaderless: bool,
}

/// Whether two pool cards, by registry index, may lead a deck together as
/// the pool tells it: either names the other among its partners.
fn review_partner(deck: &DeckBuilder, a: u32, b: u32) -> bool {
    deck.card_by_index(a)
        .is_some_and(|card| card.partners.contains(&b))
        || deck
            .card_by_index(b)
            .is_some_and(|card| card.partners.contains(&a))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(a: &str, b: &str, most: usize) -> Option<usize> {
        let mut rows = [Vec::new(), Vec::new(), Vec::new()];
        distance(&folded(a), &folded(b), most, &mut rows)
    }

    #[test]
    fn a_typing_mistake_is_a_letter_or_two_away_and_another_card_is_not() {
        assert_eq!(apart("Sol Ring", "Sol Ring", 2), Some(0));
        assert_eq!(apart("Sol Rng", "Sol Ring", 2), Some(1), "a letter missing");
        assert_eq!(apart("Sol Rign", "Sol Ring", 2), Some(1), "two swapped");
        assert_eq!(apart("Sol Rinng", "Sol Ring", 2), Some(1), "one too many");
        assert_eq!(apart("Sol Rang", "Sol Ring", 2), Some(1), "one wrong");
        assert_eq!(apart("Soul Ring", "Sol Ring", 1), Some(1));
        assert_eq!(apart("Lightning Helix", "Lightning Bolt", 3), None);
        assert_eq!(apart("Forest", "Sol Ring", 3), None, "too far in length");
    }

    #[test]
    fn a_name_is_compared_without_its_case_accents_and_curly_apostrophe() {
        assert_eq!(apart("LIM-DÛL'S VAULT", "Lim-Dûl's Vault", 0), Some(0));
        assert_eq!(apart("Lim-Dul’s Vault", "Lim-Dûl's Vault", 0), Some(0));
    }
}
