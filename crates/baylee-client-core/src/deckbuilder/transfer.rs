//! Import and export in the deck builder: the decisions, none of the
//! drawing.
//!
//! Formats, detection and URL sources are `baylee_deckio`'s; this is what the
//! builder does with them. An import is read in two steps — the paste is
//! *understood* first (which format, how many rows, which lines were not
//! rows) and taken only when the player confirms — and taking it goes
//! through the same held-rows path a stored deck is loaded through
//! ([`DeckBuilder::load`]), so an imported deck resolves against the pool
//! exactly as a saved one does and the pool may still be on its way.
//!
//! Between the two steps stands the [`review`]: the read deck as a list the
//! player may still change, where a name the pool does not know is answered,
//! removed or knowingly left out. What is left out is named in the report;
//! only a deck taken before the pool arrived can still put a card into
//! [`DeckBuilder::missing`], where the save refuses over it rather than the
//! card disappearing.
//!
//! Export is computed from the deck as it stands, every time it is asked:
//! it is a few hundred rows of string formatting, and a cached copy is one
//! that can disagree with the list beside it.

mod review;

pub use review::{
    Asking, CardRead, Flavor, MOST_COPIES, Review, ReviewRow, Section, Shown, Totals,
};

use super::{DeckBuilder, Zone};
use crate::i18n::{Lang, Phrase};
use baylee_core::deckrow::Row;

/// A saved version of a deck, as the export dialog writes it: its stored
/// rows (`deckrow` strings), and the name the file and the document carry
/// (the deck's, with the version: `Weltenbaum v7`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionRows {
    /// What the document and the file are called.
    pub name: String,
    /// Main-deck rows.
    pub cards: Vec<String>,
    /// Sideboard rows.
    pub sideboard: Vec<String>,
    /// Commander names.
    pub commanders: Vec<String>,
}
/// The list of a deck a row of the import's review is in.
pub use baylee_deckio::Zone as ImportZone;
use baylee_deckio::document::CardError;
use baylee_deckio::source::{Answer, Instruction, SourceId};
use baylee_deckio::{Document, Import, LossKind, Read, ReadError};
pub use baylee_deckio::{FormatId, Written};
pub use baylee_deckio::{MAX_DOCUMENT_BYTES, source::FetchPlan};

/// The import or export dialog, whichever is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Transfer {
    /// Importing a deck.
    Import(Importing),
    /// Exporting the deck.
    Export(Exporting),
}

/// Who read a pasted deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reader {
    /// The format that recognised the text.
    Format(FormatId),
    /// The assistant, through Baylee Central
    /// (`docs/client/assistant.md` §"The assistant"), at the player's
    /// request.
    Assistant,
}

/// The import dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Importing {
    /// What was pasted, as it was pasted.
    pasted: String,
    /// What it turned out to be.
    stage: Stage,
    /// The read deck under the player's hands, while it waits to be taken
    /// (boxed: it is many times the rest of a dialog, the export's included).
    review: Option<Box<Review>>,
}

impl Importing {
    /// The pasted text.
    #[must_use]
    pub fn pasted(&self) -> &str {
        &self.pasted
    }

    /// Where the import stands.
    #[must_use]
    pub fn stage(&self) -> &Stage {
        &self.stage
    }

    /// Only a recognized public file may be requested, and only by a separate click.
    #[must_use]
    pub fn file_request(&self) -> Option<FetchPlan> {
        if !matches!(self.stage, Stage::Unfetched(_)) {
            return None;
        }
        let Answer::Fetch(plan) = baylee_deckio::source::recognise(self.pasted())?.answer else {
            return None;
        };
        Some(plan)
    }

    /// Explicit second opinion on a clean paste is allowed too. Never discard edits
    /// to an active review, or send an address to the text model.
    #[must_use]
    pub fn can_ask(&self) -> bool {
        let text = self.pasted.trim();
        !text.is_empty()
            && !text.contains("://")
            && !self
                .review
                .as_ref()
                .is_some_and(|r| r.edited() || r.asking().is_some())
            && (self.for_the_assistant()
                || matches!(
                    self.stage,
                    Stage::Ready {
                        by: Reader::Format(_),
                        ..
                    }
                ))
    }

    /// Whether the assistant may read the paste: text that no format read
    /// whole (none read it, or one skipped lines) and that is no link. A
    /// clean export never costs a request, and neither does a paste the
    /// assistant could not do better with: too much, or a newer build's own
    /// document. (Text no format recognises at all is refused as
    /// [`ReadError::Empty`]: prose, the assistant's best case.)
    #[must_use]
    pub fn for_the_assistant(&self) -> bool {
        match &self.stage {
            Stage::Refused(error) => !matches!(
                error,
                ReadError::TooLarge { .. } | ReadError::TooManyRows(_) | ReadError::Version(_)
            ),
            Stage::Ready {
                by: Reader::Format(_),
                read,
            } => !read.skipped.is_empty(),
            _ => false,
        }
    }

    /// Whether confirming would take a deck.
    #[must_use]
    pub fn ready(&self) -> bool {
        matches!(self.stage, Stage::Ready { .. })
    }
}

/// Where an import stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// Nothing pasted yet.
    #[default]
    Empty,
    /// A deck, read and waiting for the player to take it.
    Ready {
        /// Who read it.
        by: Reader,
        /// What it read.
        read: Read,
    },
    /// A link to a deck on a site that cannot be read from here, and what to
    /// do instead.
    Instruction(SourceId, Instruction),
    /// A public file awaiting a separate fetch action.
    Unfetched(SourceId),
    /// A link to a site no source knows.
    UnknownLink(String),
    /// Text that is no deck, and why.
    Refused(ReadError),
    /// A dropped file that is no text at all (a picture, an archive).
    NotText,
    /// Taken into the builder.
    Done(Report),
}

/// What an import did, for the player to check.
///
/// The cards the pool does not know are **not** here: they are the
/// builder's [`DeckBuilder::missing`], read when the report is drawn,
/// because the pool may arrive after the import did and resolve more of
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// Who read it.
    pub by: Reader,
    /// Rows taken.
    pub rows: usize,
    /// Copies across those rows.
    pub copies: u64,
    /// Lines that were not rows, by number.
    pub skipped: Vec<baylee_deckio::Skipped>,
    /// Maybeboard rows, which a stored deck has no place for.
    pub maybe: usize,
    /// Whether the file named the deck; if not, a name was made up.
    pub named: bool,
    /// Rows that chose no printing, which play the pool's default one.
    pub unprinted: usize,
    /// Rows that named no language, which are English.
    pub unlanguaged: usize,
    /// The file named no commander, and its main deck is a Commander deck's
    /// hundred cards: the player probably wants to set one.
    pub no_commander: bool,
    /// Names the pool did not know when the deck was taken, which the
    /// player chose to leave out of it.
    pub left_out: Vec<String>,
    /// Names left out because more than one card prints them as a flavor
    /// name, so they name neither.
    pub shared: Vec<String>,
    /// Rows the file named by a flavor name: that name, and the English
    /// name of the card it was read as.
    pub flavor_read: Vec<(String, String)>,
    /// The rows were added to the deck in the builder, not taken as a new
    /// one.
    pub merged: bool,
}

/// The export dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exporting {
    /// The format being shown.
    pub format: FormatId,
    /// What the last copy or save did, if anything.
    pub said: Option<Said>,
}

/// What happened to the exported text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// It is on the clipboard.
    Copied,
    /// It could not be put on the clipboard.
    CopyFailed,
    /// It was written to this file.
    Saved(String),
    /// It was handed to the browser as a download.
    Downloaded(String),
    /// It could not be saved, and why (the system's words).
    SaveFailed(String),
}

/// One line of what a dialog tells the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// How it should look.
    pub tone: Tone,
    /// What it says.
    pub text: String,
}

/// How a line of the report should look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Plain information.
    Info,
    /// Done as asked.
    Good,
    /// Something the player should look at.
    Warn,
}

impl Line {
    fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
        }
    }
}

/// The most skipped lines, unknown cards or losses a report lists one by
/// one; past that it says how many more.
pub const LISTED: usize = 8;

/// A pasted text is cut to this before it is kept: one byte past the
/// document limit, so a paste that was too large is still refused as too
/// large, and a clipboard holding a film is not copied into the builder.
const KEPT: usize = baylee_deckio::MAX_DOCUMENT_BYTES + 1;

/// The largest deck file that is read.
pub const MAX_FILE: u64 = baylee_deckio::MAX_DOCUMENT_BYTES as u64;

/// The format's name as a player would say it.
#[must_use]
pub fn format_label(format: FormatId, lang: Lang) -> &'static str {
    match format {
        FormatId::Baylee => Phrase::FormatBaylee.text(lang),
        FormatId::Json => "JSON",
        FormatId::Yaml => "YAML",
        FormatId::Moxfield => "Moxfield",
    }
}

impl DeckBuilder {
    /// The open import or export dialog.
    #[must_use]
    pub fn transfer(&self) -> Option<&Transfer> {
        self.transfer.as_ref()
    }

    /// Opens the import dialog, empty.
    pub fn open_import(&mut self) {
        if self.adventure() {
            return;
        }
        self.export_version = None;
        self.transfer = Some(Transfer::Import(Importing::default()));
    }

    /// Opens the export dialog on Baylee's own format, or on the last one
    /// chosen this session.
    pub fn open_export(&mut self) {
        if self.adventure() {
            return;
        }
        let format = self.export_format.unwrap_or(FormatId::Baylee);
        self.export_version = None;
        self.transfer = Some(Transfer::Export(Exporting { format, said: None }));
    }

    /// Opens the export dialog on a saved version's rows (History's
    /// Export…): "I want v7 as text to show someone". The deck in hand is
    /// not touched; closing the dialog forgets the version.
    pub fn open_version_export(&mut self, version: VersionRows) {
        if self.adventure() {
            return;
        }
        self.open_export();
        self.export_version = Some(version);
    }

    /// The saved version the open export dialog writes, if it is one.
    #[must_use]
    pub fn export_version(&self) -> Option<&VersionRows> {
        self.export_version.as_ref()
    }

    /// Closes whichever dialog is open.
    pub fn close_transfer(&mut self) {
        self.import_blur();
        self.transfer = None;
        self.export_version = None;
    }

    /// Whether the builder holds a deck an import would replace, or could
    /// add its rows to.
    #[must_use]
    pub fn import_has_deck(&self) -> bool {
        self.dirty() || !self.main.is_empty() || !self.side.is_empty()
    }

    /// Takes a paste into the import dialog and reads it.
    ///
    /// The whole text is replaced, not appended to: a paste box that grew
    /// with every paste would import a deck twice the second time somebody
    /// pressed the key.
    pub fn import_paste(&mut self, text: &str) {
        let Some(Transfer::Import(importing)) = &mut self.transfer else {
            return;
        };
        let mut end = text.len().min(KEPT);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        importing.pasted = text[..end].to_string();
        importing.stage = understand(&importing.pasted);
        importing.review = match &importing.stage {
            Stage::Ready { read, .. } => Some(Box::new(Review::of(&read.document))),
            _ => None,
        };
        self.import_blur();
        self.review_resolve();
    }

    /// Takes a file dropped on the import dialog ([`file_text`]): its
    /// text is read as a paste is. A file that is no text is said to be
    /// none, and never costs a list that was already read.
    pub fn import_file(&mut self, text: Option<&str>) {
        match text {
            Some(text) => self.import_paste(text),
            None => self.refuse_file(Stage::NotText),
        }
    }

    /// Says that a file is larger than any deck ([`MAX_FILE`]). As with a file
    /// that is no text, a list that was already read stays.
    pub fn import_too_large(&mut self) {
        self.refuse_file(Stage::Refused(ReadError::TooLarge { bytes: KEPT }));
    }

    fn refuse_file(&mut self, why: Stage) {
        let Some(Transfer::Import(importing)) = &mut self.transfer else {
            return;
        };
        if matches!(importing.stage, Stage::Ready { .. } | Stage::Done(_)) {
            return;
        }
        *importing = Importing {
            stage: why,
            ..Importing::default()
        };
        self.import_blur();
    }

    /// Empties the import dialog.
    pub fn import_clear(&mut self) {
        if let Some(Transfer::Import(importing)) = &mut self.transfer {
            *importing = Importing::default();
        }
        self.import_blur();
    }

    /// Keep every identified source row, including its section, copies and
    /// explicit printing. A complete, fully resolved list has no gaps for an
    /// extra suggestion. Consume matches once so duplicates cannot disappear.
    fn keeps_source_rows(&self, read: &Read) -> bool {
        let Some(Transfer::Import(importing)) = &self.transfer else {
            return false;
        };
        let Some(review) = importing.review.as_deref() else {
            return true;
        };
        let mut proposed: Vec<_> = read
            .document
            .cards
            .iter()
            .map(|card| (self.slot_of(&card.name), card))
            .collect();
        // Some text formats report unrecognised comment lines as skipped.
        // A comment alone is no reason to add a card to a complete list.
        let mut partial = matches!(&importing.stage, Stage::Ready { read, .. }
            if read.skipped.iter().any(|line| !line.text.starts_with("//") && !line.text.starts_with('#')));
        for row in review.rows() {
            let Some(slot) = row.slot else {
                partial = true;
                continue;
            };
            let source = &row.card;
            let Some(at) = proposed.iter().position(|&(id, card)| {
                id == Some(slot)
                    && card.zone == source.zone
                    && card.count == source.count
                    && (source.set.is_none() || source.set == card.set)
                    && (source.collector_number.is_none()
                        || source.collector_number == card.collector_number)
                    && (source.finish.is_none() || source.finish == card.finish)
                    && (source.lang.is_none() || source.lang == card.lang)
                    && (source.scryfall_id.is_none() || source.scryfall_id == card.scryfall_id)
            }) else {
                return false;
            };
            proposed.swap_remove(at);
        }
        partial || proposed.is_empty()
    }

    /// The assistant read the open import's paste as `read`: it waits for
    /// the player to take it, as any read does. Only while the dialog
    /// still holds `pasted`, the text that was sent.
    pub fn import_assisted(&mut self, pasted: &str, read: Read) -> bool {
        let Some(Transfer::Import(importing)) = &self.transfer else {
            return false;
        };
        if importing.pasted != pasted
            || !importing.can_ask()
            || read.document.cards.is_empty()
            || read.document.validate().is_err()
            || !self.keeps_source_rows(&read)
        {
            return false;
        }
        let Some(Transfer::Import(importing)) = &mut self.transfer else {
            return false;
        };
        importing.review = Some(Box::new(Review::of(&read.document)));
        importing.stage = Stage::Ready {
            by: Reader::Assistant,
            read,
        };
        self.import_blur();
        self.review_resolve();
        true
    }

    /// Return from an AI interpretation to the untouched local read, without
    /// refetching a file, using the clipboard or changing the open deck.
    pub fn import_undo_assistant(&mut self) {
        let Some(Transfer::Import(importing)) = &self.transfer else {
            return;
        };
        if matches!(
            importing.stage,
            Stage::Ready {
                by: Reader::Assistant,
                ..
            }
        ) && importing
            .review
            .as_ref()
            .is_some_and(|r| !r.edited() && r.asking().is_none())
        {
            self.import_paste(&importing.pasted.clone());
        }
    }

    /// The import button: takes the reviewed deck into the builder, after
    /// asking where taking it loses something.
    ///
    /// Two things are asked about first, once: names the pool does not know,
    /// which are left out of the deck, and unsaved changes to the deck in
    /// the builder, which the new deck replaces. The question then stands in
    /// [`Review::asking`], and a second call (or [`Self::import_take`])
    /// answers it with yes. Returns whether a deck was taken.
    pub fn import_confirm(&mut self, lang: Lang) -> bool {
        if self.import_review().is_some_and(|r| r.reading().is_some()) {
            return false;
        }
        if self
            .import_review()
            .is_some_and(|review| review.asking().is_none())
            && let Some(asking) = self.review_question()
        {
            self.review_ask(asking);
            return false;
        }
        self.import_take(lang)
    }

    /// Takes the reviewed deck into the builder without asking.
    ///
    /// It becomes a new unsaved deck, or its rows are added to the deck in
    /// hand ([`Review::merge`]). A new deck never overwrites one on the
    /// gateway: `editing` is cleared, so saving it creates a deck rather
    /// than replacing the one that happened to be open. Returns whether
    /// anything was taken; a review with no card to take is not.
    pub fn import_take(&mut self, lang: Lang) -> bool {
        if self.import_review().is_some_and(|r| r.reading().is_some()) {
            return false;
        }
        let Some(Transfer::Import(importing)) = &self.transfer else {
            return false;
        };
        let Stage::Ready { by, read } = &importing.stage else {
            return false;
        };
        let (by, skipped) = (*by, read.skipped.clone());
        let Some(reviewed) = self.review_taken() else {
            return false;
        };
        if reviewed
            .document
            .cards
            .iter()
            .all(|card| card.zone == baylee_deckio::Zone::Maybe)
        {
            return false;
        }
        let transfer = self.transfer.take();
        let report = self.take_document(by, skipped, reviewed, lang);
        self.transfer = transfer;
        if let Some(Transfer::Import(importing)) = &mut self.transfer {
            importing.stage = Stage::Done(report);
            importing.review = None;
        }
        true
    }

    /// Loads a document into the builder through the held-rows path.
    fn take_document(
        &mut self,
        by: Reader,
        skipped: Vec<baylee_deckio::Skipped>,
        reviewed: review::Reviewed,
        lang: Lang,
    ) -> Report {
        let review::Reviewed {
            document,
            left_out,
            shared,
            flavor_read,
            merge,
            leaderless,
        } = reviewed;
        let stored = document.stored();
        let report = Report {
            by,
            rows: document.cards.len() - stored.maybe.len(),
            copies: document
                .cards
                .iter()
                .filter(|card| card.zone != baylee_deckio::Zone::Maybe)
                .map(|card| u64::from(card.count))
                .sum(),
            skipped,
            maybe: stored.maybe.len(),
            named: merge || stored.name.as_deref().is_some_and(|n| !n.trim().is_empty()),
            unprinted: stored
                .cards
                .iter()
                .chain(&stored.sideboard)
                .filter(|row| row.print.set.is_none() && row.print.scryfall_id.is_none())
                .count(),
            unlanguaged: stored
                .cards
                .iter()
                .chain(&stored.sideboard)
                .filter(|row| row.print.lang.is_none())
                .count(),
            no_commander: !merge && leaderless,
            left_out,
            shared,
            flavor_read,
            merged: merge,
        };
        if merge {
            // The deck in hand keeps its name, its format and its leader; a
            // commander the file names leads only a deck that has none, and
            // is otherwise one more card of the main deck.
            if self.commanders.is_empty() && self.pending_commander.is_empty() {
                self.pending_commander = stored.commanders;
            }
        } else {
            let name = stored
                .name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| Phrase::ImportedDeckName.text(lang).to_string());
            self.start_new();
            self.name = crate::textbuf::TextBuffer::new(name.trim());
            self.pending_commander = stored.commanders;
            // A Baylee export says its format (`# format: standard`), and a
            // new deck keeps it where the builder offers that format: saved
            // as Freeform it was a deck no ranked desk offered (QA
            // 06.12.2026, #10). A word it does not offer is left out.
            if let Some(format) = document
                .format
                .as_deref()
                .map(str::trim)
                .map(baylee_cards::formats::canonical_format)
                .map(str::to_ascii_lowercase)
                .filter(|format| self.format_choices().iter().any(|key| key == format))
            {
                self.format = format;
            }
        }
        self.hold_rows(stored.cards, Zone::Main);
        self.hold_rows(stored.sideboard, Zone::Side);
        self.resolve_pending();
        // Unlike a stored deck, nothing of this is saved yet.
        self.touch();
        self.focus_on(super::BuildField::Search);
        report
    }

    /// Chooses the format the export dialog shows.
    pub fn export_choose(&mut self, format: FormatId) {
        self.export_format = Some(format);
        if let Some(Transfer::Export(exporting)) = &mut self.transfer {
            exporting.format = format;
            exporting.said = None;
        }
    }

    /// Steps the export format through [`FormatId::ALL`].
    pub fn export_step(&mut self, forward: bool) {
        let Some(Transfer::Export(exporting)) = &self.transfer else {
            return;
        };
        let all = FormatId::ALL;
        let at = all.iter().position(|f| *f == exporting.format).unwrap_or(0);
        let next = if forward {
            (at + 1) % all.len()
        } else {
            (at + all.len() - 1) % all.len()
        };
        self.export_choose(all[next]);
    }

    /// Records what the last copy or save did.
    pub fn export_said(&mut self, said: Said) {
        if let Some(Transfer::Export(exporting)) = &mut self.transfer {
            exporting.said = Some(said);
        }
    }

    /// The deck as a document.
    ///
    /// Names are the pool's English ones, the form a stored row takes. With
    /// `whole_faces`, a double-faced card is named by both faces
    /// (`Front // Back`), which is what a site that spells faces its own way
    /// (Moxfield's `Front / Back`) needs to recognise it.
    #[must_use]
    pub fn export_document(&self, whole_faces: bool) -> Document {
        if let Some(version) = &self.export_version {
            let rows = |rows: &[String]| -> Vec<Row> {
                rows.iter()
                    .filter_map(|row| baylee_core::deckrow::parse(row).ok())
                    .collect()
            };
            let mut document = Document::from_stored(
                Some(version.name.as_str()),
                (!version.commanders.is_empty()).then_some("commander"),
                &rows(&version.cards),
                &rows(&version.sideboard),
                &version.commanders,
            );
            if whole_faces {
                for card in &mut document.cards {
                    if let Some(whole) = self.whole_name(&card.name) {
                        card.name = whole;
                    }
                }
            }
            return document;
        }
        let rows = |zone: Zone| -> Vec<Row> {
            self.entries(zone)
                .iter()
                .filter_map(|entry| {
                    let card = self.pool.get(entry.slot)?;
                    Some(Row {
                        count: u32::from(entry.count),
                        name: card.english_name.clone(),
                        print: entry.print.clone(),
                        note: entry.note.clone(),
                    })
                })
                .collect()
        };
        let name = self.name.text().trim();
        let commanders = self.commander_names();
        // The deck's own format, which the import reads back (#10): a
        // Standard deck's export said none and came back Freeform.
        let mut document = Document::from_stored(
            (!name.is_empty()).then_some(name),
            Some(self.format()).filter(|format| *format != baylee_cards::formats::FREEFORM),
            &rows(Zone::Main),
            &rows(Zone::Side),
            &commanders,
        );
        if whole_faces {
            for card in &mut document.cards {
                if let Some(whole) = self.whole_name(&card.name) {
                    card.name = whole;
                }
            }
        }
        document
    }

    /// Scryfall's two-face spelling of a double-faced pool card, by its
    /// English name.
    fn whole_name(&self, english: &str) -> Option<String> {
        let card = self
            .pool
            .iter()
            .find(|card| card.english_name == english && card.double_faced)?;
        let prefix = format!("{english} // ");
        card.alt_names
            .iter()
            .find(|alt| alt.starts_with(&prefix))
            .cloned()
    }

    /// The deck written in one format.
    #[must_use]
    pub fn export(&self, format: FormatId) -> Written {
        baylee_deckio::export(format, &self.export_document(format == FormatId::Moxfield))
    }

    /// A file name for the export: the deck's name made safe for every file
    /// system, and the format's extension.
    #[must_use]
    pub fn export_file_name(&self, format: FormatId) -> String {
        let named = self
            .export_version
            .as_ref()
            .map_or_else(|| self.name.text().to_string(), |v| v.name.clone());
        let stem: String = named
            .trim()
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') {
                    c
                } else {
                    '_'
                }
            })
            .take(60)
            .collect();
        let stem = stem.trim();
        let stem = if stem.is_empty() { "deck" } else { stem };
        let suffix = match format {
            FormatId::Moxfield => "-moxfield",
            _ => "",
        };
        format!("{stem}{suffix}.{}", format.extension())
    }

    /// What the import dialog says under the paste box.
    #[must_use]
    pub fn import_lines(&self, lang: Lang) -> Vec<Line> {
        let Some(Transfer::Import(importing)) = &self.transfer else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        match &importing.stage {
            Stage::Empty => lines.push(Line::new(Tone::Info, Phrase::ImportHowTo.text(lang))),
            Stage::Ready { by, read } => {
                let rows = read.document.cards.len().to_string();
                let copies: u64 = read.document.cards.iter().map(|c| u64::from(c.count)).sum();
                let copies = copies.to_string();
                lines.push(match by {
                    Reader::Format(format) => Line::new(
                        Tone::Good,
                        Phrase::ImportReadAs
                            .fill(lang, &[format_label(*format, lang), &rows, &copies]),
                    ),
                    // It can misread: the line says so, in the colour of a
                    // thing to look at.
                    Reader::Assistant => Line::new(
                        Tone::Warn,
                        Phrase::AssistDeckRead.fill(lang, &[&rows, &copies]),
                    ),
                });
                skipped_lines(&mut lines, &read.skipped, lang);
            }
            Stage::Instruction(source, Instruction::MoxfieldExport) => {
                lines.push(Line::new(
                    Tone::Warn,
                    Phrase::ImportMoxfieldLink.fill(lang, &[source.name()]),
                ));
            }
            Stage::Unfetched(source) => lines.push(Line::new(
                Tone::Info,
                Phrase::ImportPublicFile.fill(lang, &[source.name()]),
            )),
            Stage::UnknownLink(host) => lines.push(Line::new(
                Tone::Warn,
                Phrase::ImportUnknownLink.fill(lang, &[host]),
            )),
            Stage::Refused(error) => lines.push(Line::new(Tone::Warn, refusal(error, lang))),
            Stage::NotText => {
                lines.push(Line::new(Tone::Warn, Phrase::ImportNotText.text(lang)));
            }
            Stage::Done(report) => self.report_lines(report, lang, &mut lines),
        }
        lines
    }

    fn report_lines(&self, report: &Report, lang: Lang, lines: &mut Vec<Line>) {
        let (rows, copies) = (report.rows.to_string(), report.copies.to_string());
        lines.push(Line::new(
            Tone::Good,
            match report.by {
                _ if report.merged => {
                    Phrase::ImportAdded.fill(lang, &[&rows, &copies, self.name()])
                }
                Reader::Format(format) => {
                    Phrase::ImportTook.fill(lang, &[&rows, &copies, format_label(format, lang)])
                }
                Reader::Assistant => Phrase::AssistDeckTook.fill(lang, &[&rows, &copies]),
            },
        ));
        if !report.left_out.is_empty() {
            lines.push(Line::new(
                Tone::Warn,
                Phrase::ImportLeftOut.fill(lang, &[&report.left_out.len().to_string()]),
            ));
            for name in report.left_out.iter().take(LISTED) {
                lines.push(Line::new(Tone::Warn, format!("  {name}")));
            }
            more(lines, report.left_out.len(), lang);
        }
        if !report.shared.is_empty() {
            lines.push(Line::new(
                Tone::Warn,
                Phrase::ImportLeftOutShared.fill(lang, &[&report.shared.len().to_string()]),
            ));
            for name in report.shared.iter().take(LISTED) {
                lines.push(Line::new(Tone::Warn, format!("  {name}")));
            }
            more(lines, report.shared.len(), lang);
        }
        // How a flavor name was read: the one place the name the file gave
        // stands beside the card's own, so the list that arrives under
        // other names is not a surprise.
        for (flavor, name) in report.flavor_read.iter().take(LISTED) {
            lines.push(Line::new(
                Tone::Info,
                Phrase::ImportFlavorRead.fill(lang, &[flavor, name]),
            ));
        }
        if report.flavor_read.len() > LISTED {
            lines.push(Line::new(
                Tone::Info,
                Phrase::AndMore.fill(lang, &[&(report.flavor_read.len() - LISTED).to_string()]),
            ));
        }
        if !self.loaded() {
            lines.push(Line::new(
                Tone::Info,
                Phrase::ImportWaitingForPool.text(lang),
            ));
        }
        let missing = self.missing();
        if !missing.is_empty() {
            lines.push(Line::new(
                Tone::Warn,
                Phrase::ImportUnknownCards.fill(lang, &[&missing.len().to_string()]),
            ));
            for name in missing.iter().take(LISTED) {
                lines.push(Line::new(Tone::Warn, format!("  {name}")));
            }
            more(lines, missing.len(), lang);
        }
        skipped_lines(lines, &report.skipped, lang);
        if report.maybe > 0 {
            lines.push(Line::new(
                Tone::Warn,
                Phrase::ImportMaybeNotKept.fill(lang, &[&report.maybe.to_string()]),
            ));
        }
        if let Some(name) = &self.stale_commander {
            lines.push(Line::new(
                Tone::Warn,
                Phrase::ImportNotALeader.fill(lang, &[name]),
            ));
        }
        if !report.named {
            lines.push(Line::new(
                Tone::Info,
                Phrase::ImportNamedForYou.fill(lang, &[self.name()]),
            ));
        }
        if report.unprinted > 0 {
            lines.push(Line::new(
                Tone::Info,
                Phrase::ImportDefaultPrinting.fill(lang, &[&report.unprinted.to_string()]),
            ));
        }
        if report.unlanguaged > 0 {
            lines.push(Line::new(
                Tone::Info,
                Phrase::ImportDefaultLanguage.fill(lang, &[&report.unlanguaged.to_string()]),
            ));
        }
        if report.no_commander && self.commanders().is_empty() {
            lines.push(Line::new(Tone::Info, Phrase::ImportNoCommander.text(lang)));
        }
    }

    /// What the export dialog says about the chosen format: what it could
    /// not write, and what the last copy or save did.
    #[must_use]
    pub fn export_lines(&self, written: &Written, lang: Lang) -> Vec<Line> {
        let Some(Transfer::Export(exporting)) = &self.transfer else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        if written.losses.is_empty() {
            lines.push(Line::new(Tone::Good, Phrase::ExportComplete.text(lang)));
        } else {
            lines.push(Line::new(
                Tone::Warn,
                Phrase::ExportLeavesOut.fill(lang, &[format_label(exporting.format, lang)]),
            ));
            for loss in &written.losses {
                lines.push(Line::new(
                    Tone::Warn,
                    format!(
                        "  {}",
                        loss_phrase(loss.kind).fill(lang, &[&loss.rows.to_string()])
                    ),
                ));
            }
        }
        if let Some(said) = &exporting.said {
            lines.push(match said {
                Said::Copied => Line::new(Tone::Good, Phrase::ExportCopied.text(lang)),
                Said::CopyFailed => Line::new(Tone::Warn, Phrase::ExportCopyFailed.text(lang)),
                Said::Saved(path) => {
                    Line::new(Tone::Good, Phrase::ExportSavedTo.fill(lang, &[path]))
                }
                Said::Downloaded(file) => {
                    Line::new(Tone::Good, Phrase::ExportDownloaded.fill(lang, &[file]))
                }
                Said::SaveFailed(why) => {
                    Line::new(Tone::Warn, Phrase::ExportSaveFailed.fill(lang, &[why]))
                }
            });
        }
        lines
    }

    /// Rows held by name until the pool resolves them: a stored deck's and an
    /// imported one's alike.
    pub(super) fn hold_rows(&mut self, rows: impl IntoIterator<Item = Row>, zone: Zone) {
        for Row {
            count,
            name,
            print,
            note,
        } in rows
        {
            self.pending.push(super::Held {
                count: u16::try_from(count).unwrap_or(u16::MAX),
                name,
                zone,
                print,
                note,
            });
        }
    }
}

/// What a paste is.
fn understand(text: &str) -> Stage {
    if text.trim().is_empty() {
        return Stage::Empty;
    }
    match baylee_deckio::import(text) {
        Ok(Import::Read { format, read }) => Stage::Ready {
            by: Reader::Format(format),
            read,
        },
        Ok(Import::Source(found)) => match found.answer {
            Answer::Instruction(instruction) => Stage::Instruction(found.source, instruction),
            // The shell asks first. The body then goes through `import_paste`.
            Answer::Fetch(_) => Stage::Unfetched(found.source),
        },
        Ok(Import::UnknownLink(host)) => Stage::UnknownLink(host),
        Err(error) => Stage::Refused(error),
    }
}

fn skipped_lines(lines: &mut Vec<Line>, skipped: &[baylee_deckio::Skipped], lang: Lang) {
    if skipped.is_empty() {
        return;
    }
    lines.push(Line::new(
        Tone::Warn,
        Phrase::ImportSkipped.fill(lang, &[&skipped.len().to_string()]),
    ));
    for line in skipped.iter().take(LISTED) {
        lines.push(Line::new(
            Tone::Warn,
            Phrase::ImportSkippedLine.fill(lang, &[&line.line.to_string(), &line.text]),
        ));
    }
    more(lines, skipped.len(), lang);
}

fn more(lines: &mut Vec<Line>, total: usize, lang: Lang) {
    if total > LISTED {
        lines.push(Line::new(
            Tone::Warn,
            Phrase::AndMore.fill(lang, &[&(total - LISTED).to_string()]),
        ));
    }
}

/// Why a paste is no deck, in the player's language.
///
/// A JSON or YAML parser's own words stay as they are, after our sentence:
/// they name a line and a column, and a translation of them would be ours,
/// not the parser's (the rule gateway errors follow too).
#[must_use]
pub fn refusal(error: &ReadError, lang: Lang) -> String {
    match error {
        ReadError::TooLarge { .. } => Phrase::ImportTooLarge.text(lang).to_string(),
        ReadError::TooManyRows(rows) => Phrase::ImportTooManyRows.fill(lang, &[&rows.to_string()]),
        ReadError::Empty => Phrase::ImportNothing.text(lang).to_string(),
        ReadError::Unreadable(line) => {
            Phrase::ImportUnreadable.fill(lang, &[&line.line.to_string(), &line.text])
        }
        ReadError::Syntax(said) => Phrase::ImportSyntax.fill(lang, &[said]),
        ReadError::Version(version) => Phrase::ImportVersion.fill(lang, &[&version.to_string()]),
        ReadError::DeckName => Phrase::ImportDeckName.text(lang).to_string(),
        ReadError::Card { at, why } => Phrase::ImportCardRefused.fill(
            lang,
            &[
                &(at + 1).to_string(),
                match why {
                    CardError::Name => Phrase::ImportCardName,
                    CardError::Count => Phrase::ImportCardCount,
                    CardError::Note => Phrase::ImportCardNote,
                    CardError::Unstorable => Phrase::ImportCardUnstorable,
                }
                .text(lang),
            ],
        ),
    }
}

/// The sentence for one kind of loss; `{0}` is how many rows it hit.
fn loss_phrase(kind: LossKind) -> Phrase {
    match kind {
        LossKind::Name => Phrase::LossName,
        LossKind::Lang => Phrase::LossLang,
        LossKind::ScryfallId => Phrase::LossScryfallId,
        LossKind::Note => Phrase::LossNote,
        LossKind::Finish => Phrase::LossFinish,
        LossKind::CollectorNumber => Phrase::LossCollectorNumber,
        LossKind::Maybeboard => Phrase::LossMaybeboard,
    }
}

/// The export as a `data:` URL, for a browser to download: what an anchor
/// with a `download` name saves without the page holding a file of its own.
///
/// Percent-encoded byte by byte, every byte but the unreserved ones, so
/// nothing in a card name or a note can end the URL or start a second one.
#[must_use]
pub fn data_url(media_type: &str, text: &str) -> String {
    use std::fmt::Write as _;
    let mut out = format!("data:{media_type};charset=utf-8,");
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// A deck file's bytes as text, unless they are no text (they hold a zero
/// byte: a picture, an archive, a spreadsheet). Whatever else it is, it is
/// read: a list need not end in `.txt`, and a name in an older encoding only
/// fails to be known.
#[must_use]
pub fn file_text(bytes: &[u8]) -> Option<String> {
    if bytes.contains(&0) {
        return None;
    }
    let text = String::from_utf8_lossy(bytes);
    // A byte-order mark is an editor's, not the list's.
    Some(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
}

/// Writes an export into `dir` under `name`, never over a file that is
/// already there: `Deck.txt`, then `Deck (2).txt`, and so on. One that could
/// not be written whole is not left behind.
///
/// # Errors
/// The file system's, when the folder cannot be made or the file written.
pub fn save_to(
    dir: &std::path::Path,
    name: &str,
    text: &str,
) -> std::io::Result<std::path::PathBuf> {
    save_new(dir, name, &mut std::fs::OpenOptions::new(), |file| {
        fill(file, text)
    })
}

/// [`save_to`] for what is the player's alone: nobody else who uses this
/// computer can open the file, from the moment it is there.
///
/// # Errors
/// As [`save_to`].
pub fn save_private(
    dir: &std::path::Path,
    name: &str,
    text: &str,
) -> std::io::Result<std::path::PathBuf> {
    let mut options = std::fs::OpenOptions::new();
    // On Windows the player's own folder is closed to the others already.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    save_new(dir, name, &mut options, |file| fill(file, text))
}

pub(super) fn save_new(
    dir: &std::path::Path,
    name: &str,
    options: &mut std::fs::OpenOptions,
    write: impl FnOnce(std::fs::File) -> std::io::Result<()>,
) -> std::io::Result<std::path::PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = std::path::Path::new(name);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("deck");
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("txt");
    for n in 1..1000 {
        let candidate = if n == 1 {
            dir.join(format!("{stem}.{extension}"))
        } else {
            dir.join(format!("{stem} ({n}).{extension}"))
        };
        // `create_new` asks the file system, which is the one place the
        // question "is it there" and the act "make it" cannot be raced.
        match options.write(true).create_new(true).open(&candidate) {
            Ok(file) => {
                return match write(file) {
                    Ok(()) => Ok(candidate),
                    Err(error) => {
                        // This call made it, so it is nobody else's.
                        let _ = std::fs::remove_file(&candidate);
                        Err(error)
                    }
                };
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "a thousand exports of this deck are already there",
    ))
}

/// Writes all of `text`, and closes the file before it is spoken of.
fn fill(mut to: impl std::io::Write, text: &str) -> std::io::Result<()> {
    to.write_all(text.as_bytes())?;
    to.flush()
}
