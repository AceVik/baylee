//! What a deck builder *does* with its pool: search, filter, group, and
//! the two lists it maintains.
//!
//! [`DeckBuilder::problems`] is the half worth reading first — it mirrors
//! what `POST \/decks` enforces, split into blocking and advisory, so a live
//! save button means the deck will save.

mod restore;

#[allow(clippy::wildcard_imports)] // the builder's own vocabulary
use super::*;
use baylee_cards::formats::{self, Shape};
use baylee_core::ids::CardIndex;

impl DeckBuilder {
    /// An empty builder with no pool yet.
    #[must_use]
    pub fn new() -> Self {
        // Nothing but `Default`, and deliberately so: `Lobby` derives
        // `Default`, is the only thing that ever holds a builder, and never
        // comes through here.
        Self::default()
    }

    /// Whether the pool has arrived.
    #[must_use]
    pub fn loaded(&self) -> bool {
        !self.pool.is_empty()
    }

    /// Whether the gateway could serve rules text. A builder that knows it
    /// cannot search rules text can say so once instead of looking broken.
    #[must_use]
    pub fn has_text(&self) -> bool {
        self.has_text
    }

    /// The pool, for a shell that needs to draw a row.
    #[must_use]
    pub fn pool(&self) -> &[PoolCard] {
        &self.pool
    }

    /// Changes whenever card metadata is replaced, even at the same pool size.
    #[must_use]
    pub fn pool_revision(&self) -> u64 {
        self.pool_revision
    }

    /// One pool card.
    #[must_use]
    pub fn card(&self, slot: usize) -> Option<&PoolCard> {
        self.pool.get(slot)
    }

    /// A cached card by rules identity without scanning the entire pool.
    #[must_use]
    pub fn card_by_index(&self, index: u32) -> Option<&PoolCard> {
        self.slots.get(&index).and_then(|slot| self.pool.get(*slot))
    }

    /// The filtered, sorted search results as pool slots.
    #[must_use]
    pub fn results(&self) -> &[usize] {
        &self.results
    }

    /// The current search text.
    #[must_use]
    pub fn text(&self) -> &str {
        self.search.field.text()
    }

    /// The deck's name.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.text()
    }

    /// The id of the deck being edited, if this is not a new one.
    #[must_use]
    pub fn editing(&self) -> Option<&str> {
        self.editing.as_deref()
    }

    /// Whether anything has changed since the deck was loaded or saved.
    #[must_use]
    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// How many edits the deck has had since it was last saved or loaded:
    /// the number the header's "Unsaved · n changes" reads. A run of
    /// keystrokes into the name is one edit, not one per letter.
    #[must_use]
    pub fn changes(&self) -> u32 {
        self.changes
    }

    /// The cards most recently added, newest first, at most
    /// [`LAST_ADDED`] — the phone's deck rail shows them.
    #[must_use]
    pub fn last_added(&self) -> &[usize] {
        &self.last_added
    }

    /// Marks one edit to the cards: the deck is unsaved, and one more change.
    pub(super) fn touch(&mut self) {
        self.dirty = true;
        self.changes = self.changes.saturating_add(1);
        self.naming = false;
        self.recheck();
    }

    /// Marks an edit to the name: a run of them counts once.
    pub(super) fn touch_name(&mut self) {
        self.dirty = true;
        if !self.naming {
            self.changes = self.changes.saturating_add(1);
            self.naming = true;
        }
    }

    /// Which list an "add" goes to.
    #[must_use]
    pub fn zone(&self) -> Zone {
        self.zone
    }

    /// The colors the filter is restricted to, empty for "any".
    #[must_use]
    pub fn colors(&self) -> &[char] {
        &self.colors
    }

    /// The card type the filter is restricted to.
    #[must_use]
    pub fn kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    /// The mana value the filter is restricted to.
    #[must_use]
    pub fn cmc(&self) -> Option<u32> {
        self.cmc
    }

    /// The rarity the filter is restricted to.
    #[must_use]
    pub const fn rarity(&self) -> Option<baylee_cardtext::Rarity> {
        self.rarity
    }

    /// Which cards the list offers, by whether a game takes them.
    #[must_use]
    pub const fn offer(&self) -> Offer {
        self.offer
    }

    /// Whether the deck's lists show only its cards no game takes. Never
    /// while the deck has none: replacing the last one shows the deck again.
    #[must_use]
    pub fn only_waiting(&self) -> bool {
        self.only_waiting && !self.waiting_slots().is_empty()
    }

    /// Shows the deck's cards no game takes alone, or the whole deck again.
    pub fn show_only_waiting(&mut self, only: bool) {
        self.only_waiting = only;
    }

    /// Whether the gateway a save goes to refuses a deck with cards no game
    /// takes.
    #[must_use]
    pub const fn refuses_waiting(&self) -> bool {
        self.refuses_waiting
    }

    /// Says what the gateway a save goes to does with such a deck
    /// (`keeps_unplayable` of `GET /pool`).
    pub fn set_refuses_waiting(&mut self, refuses: bool) {
        self.refuses_waiting = refuses;
    }

    /// Whether cards already in the main deck (`Zone::Main` / commander) are
    /// hidden from the pool. Adventure shows all owned cards by default.
    #[must_use]
    pub const fn hide_in_deck(&self) -> bool {
        !self.show_in_deck
    }

    /// Whether cards already in the sideboard (`Zone::Side`) are hidden from
    /// the pool. Defaults to `true`.
    #[must_use]
    pub const fn hide_in_sideboard(&self) -> bool {
        !self.show_in_sideboard
    }

    /// The result order criterion.
    #[must_use]
    pub fn sort(&self) -> Sort {
        self.sort
    }

    /// The result order direction (`Asc`, `Desc`, `Unset`).
    #[must_use]
    pub const fn sort_dir(&self) -> SortDir {
        self.sort_dir
    }

    /// One zone's rows, in the order a deck list prints them.
    #[must_use]
    pub fn entries(&self, zone: Zone) -> &[Entry] {
        match zone {
            Zone::Main => &self.main,
            Zone::Side => &self.side,
        }
    }

    /// Cards a loaded deck named that the pool no longer has.
    #[must_use]
    pub fn missing(&self) -> &[String] {
        &self.missing
    }

    /// How many copies of a pool card the deck holds, across every
    /// printing of it.
    ///
    /// The copy limit is on the card: four Lightning Bolts are four
    /// Lightning Bolts however many different pieces of cardboard they are.
    #[must_use]
    pub fn count_of(&self, slot: usize, zone: Zone) -> u16 {
        self.entries(zone)
            .iter()
            .filter(|e| e.slot == slot)
            .fold(0u16, |sum, e| sum.saturating_add(e.count))
    }

    /// Where a card's first row sits in a zone's list.
    ///
    /// A card with two printings has two rows; this finds the first, which is
    /// what an action aimed at "this card" should act on.
    #[must_use]
    pub fn row_of(&self, slot: usize, zone: Zone) -> Option<usize> {
        self.entries(zone).iter().position(|e| e.slot == slot)
    }

    // ------------------------------------------------------------- the pool

    /// Forgets the pool and everything built on it (the deck being edited,
    /// the filters, the search) and becomes a builder that never had one.
    ///
    /// The lobby's at sign-out (#270): `/pool` answers a session, so a
    /// signed-out lobby holds no pool that a language change would ask for
    /// again without one, and the next sign-in, perhaps to another gateway,
    /// fetches its own. The revision still moves on, so nothing that drew
    /// the old pool takes the next one for it.
    pub fn forget_pool(&mut self) {
        let pool_revision = self.pool_revision.wrapping_add(1);
        *self = Self {
            pool_revision,
            ..Self::default()
        };
    }

    /// Takes the cards blocked on the gateway (`GET /cards/blocked`),
    /// replacing what was held.
    pub fn set_blocked(&mut self, blocked: Vec<crate::lobby::BlockedCard>) {
        self.blocked = blocked.into_iter().map(|b| (b.index, b)).collect();
    }

    /// The block on the card `index` at the gateway, if it has one.
    #[must_use]
    pub fn blocked(&self, index: u32) -> Option<&crate::lobby::BlockedCard> {
        self.blocked.get(&index)
    }

    /// Whether the gateway's table should be asked for now, which is once a
    /// session: the shell keeps its own copy by version between sessions.
    pub const fn ask_pool_facts(&mut self) -> bool {
        if self.adventure() || self.pool_facts_asked {
            return false;
        }
        self.pool_facts_asked = true;
        self.pool_facts_pending = true;
        true
    }

    /// Whether the gateway's table has been asked for this session.
    #[must_use]
    pub const fn pool_facts_asked(&self) -> bool {
        self.pool_facts_asked
    }

    /// Whether a consumer should wait for the in-flight catalog read.
    #[must_use]
    pub const fn pool_facts_pending(&self) -> bool {
        self.pool_facts_pending
    }

    /// A gateway answered without a usable catalog.
    pub const fn pool_facts_unavailable(&mut self) {
        self.pool_facts_pending = false;
    }

    /// Let an explicit retry after a failed ranked check ask the gateway
    /// again. Never race an outstanding read for this session.
    pub fn retry_pool_facts(&mut self) {
        if !self.pool_facts_pending {
            self.pool_facts_asked = false;
            if self.pool_facts.take().is_some() {
                self.pool_revision = self.pool_revision.wrapping_add(1);
                self.recheck();
            }
        }
    }

    /// Takes the gateway's table (`GET /pool/facts`) and rebuilds the results,
    /// because a filter that said nothing a moment ago may now say something.
    pub fn set_pool_facts(&mut self, facts: std::sync::Arc<crate::cardquery::PoolFacts>) {
        self.pool_facts_pending = false;
        self.pool_facts = Some(facts);
        self.pool_revision = self.pool_revision.wrapping_add(1);
        self.recheck();
    }

    /// The gateway's table, while it holds one, as a table is lent it.
    #[must_use]
    pub const fn pool_facts(&self) -> Option<&std::sync::Arc<crate::cardquery::PoolFacts>> {
        self.pool_facts.as_ref()
    }

    /// What the pool can be asked here.
    #[must_use]
    pub fn surface(&self) -> crate::cardquery::Surface<'_> {
        crate::cardquery::Surface::POOL
            .with_pool_facts(self.pool_facts.as_deref())
            .with_lists(self.list_shelf.as_deref())
    }

    /// What to say over a list that is empty because the box asks what only
    /// a gateway answers, rather than because no card matches.
    #[must_use]
    pub fn search_lacking(&self) -> Option<Phrase> {
        crate::cardsearch::lacking(&self.query, self.surface())
    }

    /// Whether what is in the box asks what only the gateway's table
    /// answers, while the builder has none: the empty list is then not "no
    /// card matches", and the screen says so.
    #[must_use]
    pub fn search_lacks_pool_facts(&self) -> bool {
        crate::cardquery::missing_pool_facts(&self.query, self.surface())
    }

    /// Takes the pool and rebuilds the results.
    pub fn set_pool(&mut self, cards: Vec<PoolCard>, has_text: bool) {
        if self.limited.is_some() {
            return;
        }
        self.pool_revision = self.pool_revision.wrapping_add(1);
        self.keys = cards
            .iter()
            .map(|card| crate::prose::sort_key(&card.name))
            .collect();
        self.slots = cards
            .iter()
            .enumerate()
            .map(|(slot, card)| (card.index, slot))
            .collect();
        self.pool = cards;
        self.has_text = has_text;
        // Its card and its offers are places in the pool that was.
        self.replacing = None;
        // A deck may have been loaded before the pool arrived; its rows were
        // held by name and become real entries now.
        self.resolve_pending();
        self.refilter();
        // An import read before the pool arrived learns its cards now.
        self.review_resolve();
    }

    /// Fill missing type translations from the same vocabulary used by the catalog.
    pub fn localize_types(&mut self, lang: crate::i18n::Lang) -> bool {
        let mut changed = false;
        for card in &mut self.pool {
            let translated = crate::type_names::translated_line(&card.type_line, lang);
            if translated != card.type_line {
                card.type_line = translated.into_owned();
                changed = true;
            }
        }
        if changed {
            self.pool_revision = self.pool_revision.wrapping_add(1);
        }
        changed
    }

    /// Apply presentation-only catalog text without reordering the working deck.
    pub fn localize(&mut self, entries: &[crate::card_face::CardTextEntry]) -> bool {
        let mut changed = false;
        for entry in entries {
            let Some((slot, card)) = self
                .pool
                .iter_mut()
                .enumerate()
                .find(|(_, c)| c.scryfall_id == entry.scryfall_id)
            else {
                continue;
            };
            let Some(face) = entry.faces.first() else {
                continue;
            };
            if !face.name.is_empty() && card.name != face.name {
                card.name.clone_from(&face.name);
                self.keys[slot] = crate::prose::sort_key(&face.name);
                if !card.alt_names.contains(&face.name) {
                    card.alt_names.push(face.name.clone());
                }
                changed = true;
            }
            if !face.type_line.is_empty() && card.type_line != face.type_line {
                card.type_line.clone_from(&face.type_line);
                changed = true;
            }
            if !face.oracle_text.is_empty() && card.oracle_text != face.oracle_text {
                card.oracle_text.clone_from(&face.oracle_text);
                changed = true;
            }
        }
        if changed {
            self.pool_revision = self.pool_revision.wrapping_add(1);
            // A name in another language may be one an open import wrote.
            self.review_resolve();
        }
        changed
    }

    /// The pool slot holding a card, by the name a deck row gives it
    /// ([`Self::named`], where it reaches one card).
    #[must_use]
    pub fn slot_of(&self, name: &str) -> Option<usize> {
        self.named(name).slot()
    }

    /// What the name a deck row gives reaches in the pool.
    ///
    /// Four tiers, each an exact spelling somebody printed, the first that
    /// answers wins: the pool's English name (what the builder saves), then
    /// any other name the card goes by (`alt_names`: Scryfall's two-face
    /// spelling `Front // Back`, which the gateway's `POST /decks` accepts
    /// too, and the printed names in other languages once the catalog has
    /// sent them), then the English name ignoring case, for a list typed by
    /// hand. It never splits a name or guesses at one: `Front // Anything`
    /// is not a card, which is `baylee_cards::decks::by_name`'s rule as well.
    ///
    /// The fourth is a **flavor name** (`flavor_names`), exactly or ignoring
    /// case like the English name, and it is last so that no real name is
    /// ever shadowed by one: the gateway leaves out every flavor name that
    /// spells a card's Oracle name, a name that could still reach a card
    /// here has already done so, and a translated name typed in another
    /// case (which does not resolve) is not handed to the flavor tier
    /// either. A flavor name more than one card prints names neither
    /// ([`Named::Shared`]), also when the other card is one this pool lacks
    /// (`shared_flavor_names`).
    #[must_use]
    pub fn named(&self, name: &str) -> Named {
        let name = name.trim();
        let real = self
            .pool
            .iter()
            .position(|c| c.english_name == name)
            .or_else(|| {
                self.pool.iter().position(|c| {
                    c.alt_names
                        .iter()
                        .chain(&c.foreign_names)
                        .any(|alt| alt == name)
                })
            })
            .or_else(|| {
                self.pool
                    .iter()
                    .position(|c| c.english_name.eq_ignore_ascii_case(name))
            });
        if let Some(slot) = real {
            return Named::Card(slot);
        }
        let spells = |alias: &String| alias.eq_ignore_ascii_case(name);
        // A real name in another case is still that card's name, even where
        // it does not resolve: a flavor name is read only after every real
        // name has been asked in the same fold it is matched in, so
        // `blitzschlag` stays Lightning Bolt's misspelling and never becomes
        // the card whose print says "Blitzschlag".
        if self
            .pool
            .iter()
            .any(|c| c.alt_names.iter().chain(&c.foreign_names).any(spells))
        {
            return Named::Unknown;
        }
        if self
            .pool
            .iter()
            .any(|c| c.shared_flavor_names.iter().any(spells))
        {
            return Named::Shared;
        }
        let mut carriers = self
            .pool
            .iter()
            .enumerate()
            .filter(|(_, c)| c.flavor_names.iter().any(spells))
            .map(|(slot, _)| slot);
        match (carriers.next(), carriers.next()) {
            (Some(slot), None) => Named::Flavor(slot),
            // Two cards the gateway did not call shared: still two cards.
            (Some(_), Some(_)) => Named::Shared,
            (None, _) => Named::Unknown,
        }
    }

    // ----------------------------------------------------------- the filter

    /// Sets the search text.
    pub fn set_text(&mut self, text: &str) {
        self.search.field = crate::textbuf::TextBuffer::new(text);
        self.retext();
    }

    /// Types one character into the search box.
    pub fn type_char(&mut self, ch: char) {
        self.search.field.insert(&ch.to_string());
        self.retext();
    }

    /// Deletes the last character of the search box.
    pub fn backspace(&mut self) {
        self.search.field.delete_back();
        self.retext();
    }

    /// Reads the box again, then filters.
    ///
    /// The one place the string and the query it stands for are written
    /// together. Parsing costs one pass over what a player typed; not doing
    /// it here would cost one pass per pool card per keystroke.
    fn retext(&mut self) {
        self.query = crate::cardquery::parse(self.search.field.text());
        self.refilter();
    }

    /// The filter-string builder in front, while its gear is open: the list
    /// editor's while one is open over the screen, else the pool's. Every
    /// gesture below acts on this one, so a gear added to another box is one
    /// more arm here and nothing in the renderer's keys.
    #[must_use]
    pub const fn panel(&self) -> Option<&crate::filterdialog::FilterPanel> {
        match &self.list_editor {
            Some(list) => list.search.panel(),
            None => self.search.panel(),
        }
    }

    /// The pool's own filter-string builder, which its toolbar draws whatever
    /// stands in front of it.
    #[must_use]
    pub const fn pool_panel(&self) -> Option<&crate::filterdialog::FilterPanel> {
        self.search.panel()
    }

    /// The search box in front.
    const fn search_in_front(&mut self) -> &mut crate::cardsearch::SearchBox {
        match &mut self.list_editor {
            Some(list) => &mut list.search,
            None => &mut self.search,
        }
    }

    /// Opens the builder on what is in the box, or closes it.
    pub fn toggle_panel(&mut self) {
        self.search_in_front().toggle_panel();
    }

    /// Shuts the builder.
    pub fn close_panel(&mut self) {
        self.search_in_front().close_panel();
    }

    /// Does what a button in the builder means, and writes the box.
    ///
    /// The box is written from `FilterPanel::written`, which answers `None`
    /// until a row has actually been changed — so opening the builder to look
    /// at a string leaves the string alone, down to its spelling.
    pub fn filter_act(&mut self, act: crate::filterdialog::Act) {
        self.in_panel(|panel| panel.act(act));
    }

    /// Types into whichever row of the builder holds the caret.
    pub fn type_into_panel(&mut self, text: &str) {
        self.in_panel(|panel| panel.type_text(text));
    }

    /// One editing gesture in the builder, and the box written after it.
    ///
    /// A closure rather than a forwarding method per gesture, which is the
    /// same bargain `Browser::in_builder` makes: a gesture added to the panel
    /// would otherwise be one more to remember to forward.
    pub fn in_panel(&mut self, edit: impl FnOnce(&mut crate::filterdialog::FilterPanel)) {
        // The query beside the box is re-read and the results are refiltered
        // with it: the two are written together, which is what `retext` and
        // the list's `refilter` are for.
        if !self.search_in_front().in_panel(edit) {
            return;
        }
        if self.list_editor.is_some() {
            self.refilter_list();
        } else {
            self.retext();
        }
    }

    /// What is in the search box, read as a query.
    ///
    /// The filter dialog's half of the round trip:
    /// [`crate::filterdialog::FilterForm::of`] takes this apart into the
    /// controls it draws, and writing the form back out gives the same query
    /// again — which is why the dialog may be opened on a line it does not
    /// fully understand.
    #[must_use]
    pub const fn query(&self) -> &crate::cardquery::Query {
        &self.query
    }

    /// Turns one color on or off. No colors means every color.
    pub fn toggle_color(&mut self, color: char) {
        if let Some(at) = self.colors.iter().position(|c| *c == color) {
            self.colors.remove(at);
        } else {
            self.colors.push(color);
        }
        self.refilter();
    }

    /// Restricts to one card type, or clears the restriction.
    pub fn set_kind(&mut self, kind: Option<&str>) {
        self.kind = kind.map(str::to_string);
        self.refilter();
    }

    /// Restricts to one mana value, or clears the restriction. This is what a
    /// click on a curve bar does.
    pub fn set_cmc(&mut self, cmc: Option<u32>) {
        self.cmc = if self.cmc == cmc { None } else { cmc };
        self.refilter();
    }

    /// Restricts to one rarity, or clears the restriction when clicked again.
    pub fn set_rarity(&mut self, rarity: Option<baylee_cardtext::Rarity>) {
        self.rarity = if self.rarity == rarity { None } else { rarity };
        self.refilter();
    }

    /// Chooses which cards the list offers, by whether a game takes them.
    pub fn set_offer(&mut self, offer: Offer) {
        if self.offer != offer {
            self.offer = offer;
            self.refilter();
        }
    }

    /// Toggles hiding cards currently in the main deck (`Zone::Main` / commander).
    pub fn toggle_hide_in_deck(&mut self) {
        self.show_in_deck = !self.show_in_deck;
        self.refilter();
    }

    /// Sets whether cards currently in the main deck are hidden from the pool.
    pub fn set_hide_in_deck(&mut self, hide: bool) {
        if self.hide_in_deck() != hide {
            self.show_in_deck = !hide;
            self.refilter();
        }
    }

    /// Toggles hiding cards currently in the sideboard (`Zone::Side`).
    pub fn toggle_hide_in_sideboard(&mut self) {
        self.show_in_sideboard = !self.show_in_sideboard;
        self.refilter();
    }

    /// Sets whether cards currently in the sideboard are hidden from the pool.
    pub fn set_hide_in_sideboard(&mut self, hide: bool) {
        if self.hide_in_sideboard() != hide {
            self.show_in_sideboard = !hide;
            self.refilter();
        }
    }

    /// Moves to the next result order.
    pub fn cycle_sort(&mut self) {
        self.sort = self.sort.next();
        self.refilter();
    }

    /// Sets the result sort criterion explicitly.
    pub fn set_sort(&mut self, sort: Sort) {
        self.sort = sort;
        if self.sort_dir == SortDir::Unset {
            self.sort_dir = SortDir::Asc;
        }
        self.refilter();
    }

    /// Cycles the sort direction (`Asc -> Desc -> Unset -> Asc`).
    pub fn cycle_sort_dir(&mut self) {
        self.sort_dir = self.sort_dir.next();
        self.refilter();
    }

    /// Clears every filter, including the text, and restores default pool
    /// zone-hiding switches.
    pub fn clear_filters(&mut self) {
        let _ = self.search.act(crate::filterdialog::Act::Clear);
        self.search.field.clear();
        self.colors.clear();
        self.kind = None;
        self.cmc = None;
        self.rarity = None;
        self.offer = Offer::default();
        self.show_in_deck = self.adventure();
        self.show_in_sideboard = false;
        self.retext();
    }

    /// Returns the rarity of the pool card at `slot` (from `pool_facts` or
    /// the compiled Scryfall rarity table when available, with a deterministic
    /// card-profile fallback for synthetic test cards).
    #[must_use]
    pub fn card_rarity(&self, slot: usize) -> baylee_cardtext::Rarity {
        let Some(card) = self.pool.get(slot) else {
            return baylee_cardtext::Rarity::Common;
        };
        self.card_rarity_of(card)
    }

    /// Returns the rarity of a deck [`Entry`], honouring its chosen printing's
    /// rarity when known in the printing cache or `pool_facts`, and falling
    /// back to [`Self::card_rarity`] otherwise.
    #[must_use]
    pub fn entry_rarity(&self, entry: &Entry) -> baylee_cardtext::Rarity {
        if let Some(card) = self.pool.get(entry.slot) {
            if let Some(id) = entry.print.scryfall_id.as_deref() {
                let from_picker = self
                    .picker
                    .as_ref()
                    .filter(|p| p.card == card.index)
                    .and_then(|p| p.printings.iter().find(|p| p.scryfall_id == id));
                let from_cache = self
                    .printings_cache
                    .get(&card.index)
                    .and_then(|(prints, _)| prints.iter().find(|p| p.scryfall_id == id));
                if let Some(printing) = from_picker.or(from_cache)
                    && let Some(r) = baylee_cardtext::Rarity::of(&printing.rarity)
                {
                    return r;
                }
            }
            if let Some(set_code) = entry.print.set.as_deref() {
                let from_picker = self
                    .picker
                    .as_ref()
                    .filter(|p| p.card == card.index)
                    .and_then(|p| {
                        p.printings
                            .iter()
                            .find(|p| p.set.eq_ignore_ascii_case(set_code))
                    });
                let from_cache = self
                    .printings_cache
                    .get(&card.index)
                    .and_then(|(prints, _)| {
                        prints.iter().find(|p| p.set.eq_ignore_ascii_case(set_code))
                    });
                if let Some(printing) = from_picker.or(from_cache)
                    && let Some(r) = baylee_cardtext::Rarity::of(&printing.rarity)
                {
                    return r;
                }
                if let Some(facts) = self.pool_facts.as_ref().filter(|f| !f.is_empty())
                    && let Some(cf) = facts.of(card.index)
                    && let Some(r) = cf
                        .printings()
                        .find(|p| p.set.eq_ignore_ascii_case(set_code))
                        .and_then(|p| p.rarity)
                {
                    return r;
                }
            }
        }
        self.card_rarity(entry.slot)
    }

    /// Returns the rarity of `card`.
    #[must_use]
    pub fn card_rarity_of(&self, card: &PoolCard) -> baylee_cardtext::Rarity {
        if let Some(r) = reference_pool_rarity(card) {
            return r;
        }
        if let Some(facts) = self.pool_facts.as_ref().filter(|f| !f.is_empty())
            && let Some(cf) = facts.of(card.index)
            && let Some(r) = cf
                .printings()
                .filter_map(|p| p.rarity)
                .find(|r| {
                    matches!(
                        r,
                        baylee_cardtext::Rarity::Common
                            | baylee_cardtext::Rarity::Uncommon
                            | baylee_cardtext::Rarity::Rare
                            | baylee_cardtext::Rarity::Mythic
                    )
                })
                .or_else(|| cf.printings().find_map(|p| p.rarity))
        {
            return r;
        }
        fallback_card_rarity(card)
    }

    /// The chips narrowing the list, beside whatever the query says.
    ///
    /// The deck builder filters **twice** — four chips and a query box — and
    /// only one of the two is being edited when the filter panel is open. So
    /// the panel says this in a line, and the rule it keeps is that two
    /// invisible truths never stand beside each other: a player who has typed
    /// a query and cannot find a card is looking at the wrong half.
    ///
    /// It matters most where it is least visible. `buildui`'s `chips_shown`
    /// is `!phone || filters_open`, so on a phone a chip narrows the list
    /// while being drawn nowhere at all.
    ///
    /// The model decides *what* is in force and the renderer names it,
    /// because a colour's and a type's word are in `buildui`'s own tables —
    /// the type's key stays English on purpose, since it is matched against a
    /// printed type line.
    #[must_use]
    pub fn chips_in_force(&self) -> Vec<Chip<'_>> {
        let mut out = Vec::new();
        if !self.colors.is_empty() {
            out.push(Chip::Colors(&self.colors));
        }
        if let Some(kind) = &self.kind {
            out.push(Chip::Kind(kind));
        }
        if let Some(cmc) = self.cmc {
            out.push(Chip::Cmc(cmc));
        }
        match self.offer {
            Offer::Playable => out.push(Chip::PlayableOnly),
            Offer::All => {}
            Offer::Missing => out.push(Chip::MissingOnly),
        }
        if self.hide_in_deck() && (!self.main.is_empty() || !self.commanders.is_empty()) {
            out.push(Chip::HideInDeck);
        }
        if self.hide_in_sideboard() && !self.side.is_empty() {
            out.push(Chip::HideInSideboard);
        }
        out
    }

    /// Whether anything is narrowing or overriding the default pool filters.
    #[must_use]
    pub fn filtered(&self) -> bool {
        !self.search.field.is_empty()
            || !self.colors.is_empty()
            || self.kind.is_some()
            || self.cmc.is_some()
            || self.rarity.is_some()
            || self.offer != Offer::default()
            || self.show_in_deck != self.adventure()
            || self.show_in_sideboard
    }

    /// Recomputes the result list.
    pub(super) fn refilter(&mut self) {
        let hide_deck = self.hide_in_deck();
        let hide_side = self.hide_in_sideboard();
        let mut hidden = vec![false; self.pool.len()];
        if hide_deck {
            for entry in &self.main {
                if let Some(flag) = hidden.get_mut(entry.slot) {
                    *flag = true;
                }
            }
            for &slot in &self.commanders {
                if let Some(flag) = hidden.get_mut(slot) {
                    *flag = true;
                }
            }
        }
        if hide_side {
            for entry in &self.side {
                if let Some(flag) = hidden.get_mut(entry.slot) {
                    *flag = true;
                }
            }
        }
        for (slot, flag) in hidden.iter_mut().enumerate() {
            *flag |= self.used_up(slot);
        }
        // The whole pool stays sorted between two calls, and a pool in order
        // is checked in one pass: a card added to a deck changes what is
        // shown and hardly ever the order.
        let mut order = std::mem::take(&mut self.order);
        if order.len() != self.pool.len() {
            order = (0..self.pool.len()).collect();
        }
        let sort = self.sort;
        let dir = self.sort_dir;
        // The name every order ends in is the *folded* one: `str::cmp` is
        // byte order, which files every accented letter above `z`, so a
        // German pool alphabetised on `name` put Ätherfluss after Zombie.
        let key = |slot: &usize| self.keys.get(*slot).map_or("", String::as_str);
        // `sort_by` rather than `sort_unstable_by`: a stable sort is the one
        // that takes a sorted run as it is. Every comparison ends in the name
        // and then in the slot, so the order is total and what was sorted
        // before cannot show.
        order.sort_by(|a, b| {
            // The land station heads a draft's pool, in its own order.
            match (self.station(*a), self.station(*b)) {
                (true, true) => return a.cmp(b),
                (true, false) => return std::cmp::Ordering::Less,
                (false, true) => return std::cmp::Ordering::Greater,
                (false, false) => {}
            }
            let named = || key(a).cmp(key(b)).then_with(|| a.cmp(b));
            if dir == SortDir::Unset {
                return named();
            }
            let (x, y) = (&self.pool[*a], &self.pool[*b]);
            let primary = match sort {
                Sort::Name => key(a).cmp(key(b)),
                Sort::Cost => x.cmc.cmp(&y.cmc),
                Sort::Type => x.group().cmp(&y.group()).then_with(|| x.cmc.cmp(&y.cmc)),
                Sort::Color => colour_sort_rank(&x.identity)
                    .cmp(&colour_sort_rank(&y.identity))
                    .then_with(|| x.cmc.cmp(&y.cmc)),
                Sort::Rarity => self
                    .card_rarity_of(x)
                    .cmp(&self.card_rarity_of(y))
                    .then_with(|| x.cmc.cmp(&y.cmc)),
                Sort::Power => power_sort_key(x)
                    .cmp(&power_sort_key(y))
                    .then_with(|| x.cmc.cmp(&y.cmc)),
            };
            let ordered = if dir == SortDir::Desc {
                primary.reverse()
            } else {
                primary
            };
            ordered.then_with(named)
        });
        // What a game takes stands first, each half in the order chosen: a
        // search for a card to play with never starts with one to wait for.
        let (mut results, waiting): (Vec<usize>, Vec<usize>) = order
            .iter()
            .copied()
            .filter(|&slot| !hidden[slot] && self.matches(&self.pool[slot]))
            .partition(|&slot| self.pool[slot].plays());
        results.extend(waiting);
        self.results = results;
        self.order = order;
    }

    /// Whether one card survives the current filter.
    ///
    /// The chips and the box are two mechanisms and stay two: a chip is a
    /// switch with a state a player can see at a glance, and the box is a
    /// sentence. They meet here, with `and` between them.
    ///
    /// [`Self::offer`] is a switch and not a term, so that it is set and
    /// cleared at a glance. `is:playable`, `is:partial` and `is:stub` exist
    /// beside it, for a search that is written out.
    fn matches(&self, card: &PoolCard) -> bool {
        if !self.offer.admits(card) {
            return false;
        }
        if let Some(kind) = &self.kind
            && !card.is(kind)
        {
            return false;
        }
        if let Some(cmc) = self.cmc
            && (card.is("Land") || card.cmc != cmc)
        {
            return false;
        }
        if let Some(want_rarity) = self.rarity
            && !self.card_matches_rarity(card, want_rarity)
        {
            return false;
        }
        if !self.colors.is_empty() && !self.color_match(card) {
            return false;
        }
        crate::cardsearch::pool_card_matches(&self.query, card, self.surface())
    }

    fn card_matches_rarity(&self, card: &PoolCard, want: baylee_cardtext::Rarity) -> bool {
        let r = self.card_rarity_of(card);
        if want == baylee_cardtext::Rarity::Mythic {
            matches!(
                r,
                baylee_cardtext::Rarity::Mythic
                    | baylee_cardtext::Rarity::Special
                    | baylee_cardtext::Rarity::Bonus
            )
        } else {
            r == want
        }
    }

    /// Whether a card is within the chosen colors.
    ///
    /// Within, not overlapping: picking W and U asks for the cards a
    /// white-blue deck could play, so a card that also needs black is out.
    /// Colorless cards belong to every deck and always survive.
    fn color_match(&self, card: &PoolCard) -> bool {
        card.identity.chars().all(|c| self.colors.contains(&c))
    }

    // -------------------------------------------------- the printing picker

    /// The open picker, if there is one.
    #[must_use]
    pub fn picker(&self) -> Option<&Picker> {
        self.picker.as_ref()
    }

    /// Opens the picker on a pool card, and asks the gateway for its
    /// printings.
    ///
    /// The dialog opens *before* the answer arrives, showing the printing the
    /// pool row already names: a picker that appeared only once the network
    /// answered would feel like a dropped tap.
    pub fn open_picker(&mut self, slot: usize, zone: Zone) -> Option<LobbyRequest> {
        if self.adventure() && zone == Zone::Side {
            return None;
        }
        let card = self.pool.get(slot)?;
        let reference = Printing {
            scryfall_id: card.scryfall_id.clone(),
            oracle_id: card.oracle_id.clone(),
            lang: "en".to_string(),
            name: card.english_name.clone(),
            layout: if card.has_back_image {
                "transform".into()
            } else {
                String::new()
            },
            ..Printing::default()
        };
        let index = card.index;
        let pool_pos = self.results.iter().position(|&s| s == slot);
        self.focus_epoch = self.focus_epoch.wrapping_add(1);
        self.picker = Some(Picker {
            slot,
            pool_pos,
            zone,
            card: index,
            reference_id: card.scryfall_id.clone(),
            langs: vec!["en".to_string()],
            printings: vec![reference],
            loading: true,
            ..Picker::default()
        });
        if let Some(collection) = &self.limited
            && let Some(picker) = &mut self.picker
        {
            picker.loading = false;
            picker.door = Door::Row;
            picker.force_finish = true;
            picker.finish = collection
                .limits()
                .stock
                .get(&index)
                .and_then(|held| held.print.finish)
                .unwrap_or_default();
            return None;
        }
        if let Some((prints, catalog)) = self.printings_cache.get(&index).cloned() {
            self.set_printings(index, prints, catalog);
            None
        } else {
            Some(LobbyRequest::LoadPrintings { card: index })
        }
    }

    /// Change the artwork/finish of one exact row, preserving copies and notes.
    pub fn open_row_picker(&mut self, at: usize, zone: Zone) -> Option<LobbyRequest> {
        let entry = self.entries(zone).get(at)?.clone();
        let request = self.open_picker(entry.slot, zone);
        if let Some(picker) = &mut self.picker {
            if self.limited.is_none() {
                picker.replacing = Some(entry);
            }
            picker.list = Some(zone);
            picker.select_original();
        }
        request
    }

    /// Reuses the catalog dialog for a choice outside the saved deck.
    pub fn open_choice_picker(&mut self, slot: usize, print: PrintChoice) -> Option<LobbyRequest> {
        let request = self.open_picker(slot, Zone::Main);
        if self.limited.is_some() {
            return request;
        }
        if let Some(picker) = &mut self.picker {
            picker.replacing = Some(Entry {
                slot,
                count: 1,
                print,
                note: None,
            });
            picker.select_original();
        }
        request
    }

    /// Forget the cached metadata and request a fresh printing catalog.
    pub fn refresh_printings(&mut self) -> Option<LobbyRequest> {
        if self.limited.is_some() {
            return None;
        }
        let picker = self.picker.as_mut()?;
        if picker.loading {
            return None;
        }
        picker.refresh_selection = picker
            .current()
            .map(|p| (p.scryfall_id.clone(), picker.finish, picker.force_finish));
        self.printings_cache.remove(&picker.card);
        picker.loading = true;
        Some(LobbyRequest::LoadPrintings { card: picker.card })
    }

    /// Toggle cosmetic finishes independently of physical availability.
    pub fn picker_force_finish(&mut self) {
        if self.limited.is_some() {
            return;
        }
        if let Some(picker) = &mut self.picker {
            picker.force_finish = !picker.force_finish;
            picker.settle();
        }
    }

    /// Filter by a set from the multilingual set list.
    pub fn picker_set_set(&mut self, at: Option<usize>) {
        if let Some(picker) = &mut self.picker {
            picker.set = at.and_then(|i| picker.sets().get(i).map(|(s, _)| (*s).to_string()));
            if picker.set.as_ref().is_some_and(|set| {
                !picker.printings.iter().any(|p| {
                    p.set == *set && picker.lang.as_ref().is_none_or(|lang| *lang == p.lang)
                })
            }) {
                picker.lang = None;
            }
            picker.set_open = false;
            picker.set_query = crate::textbuf::TextBuffer::default();
            picker.at = 0;
            picker.settle();
        }
    }

    /// Close the autocomplete without changing the selected set.
    pub fn picker_close_sets(&mut self) {
        if let Some(picker) = &mut self.picker {
            picker.set_open = false;
            picker.set_query = crate::textbuf::TextBuffer::default();
        }
    }

    /// Keyboard navigation of the set suggestions.
    pub fn picker_move_set(&mut self, forward: bool) {
        if let Some(p) = &mut self.picker {
            let n = p.matching_sets().len();
            if n > 0 {
                p.set_cursor = (p.set_cursor + if forward { 1 } else { n - 1 }) % n;
            }
        }
    }

    /// Accept the highlighted set result.
    pub fn picker_choose_set(&mut self) {
        let at = self
            .picker
            .as_ref()
            .and_then(|p| p.matching_sets().get(p.set_cursor).copied());
        if at.is_some() {
            self.picker_set_set(at);
        }
    }

    /// Closes the picker without adding anything.
    pub fn close_picker(&mut self) {
        // Returning to the builder is not a request to raise the phone keyboard.
        self.focus = BuildField::Search;
        self.picker = None;
        self.replacing = None;
    }

    /// The gateway's answer.
    ///
    /// Matched on the registry index rather than accepted blindly: a slow
    /// answer for a card the player has already moved on from would otherwise
    /// replace the printings of the one they are looking at.
    pub fn set_printings(&mut self, card: u32, printings: Vec<Printing>, from_catalog: bool) {
        if self.limited.is_some() {
            return;
        }
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        if picker.card != card {
            return;
        }
        picker.loading = false;
        picker.widening = false;
        picker.from_catalog = from_catalog;
        if printings.is_empty() {
            return;
        }
        let mut langs: Vec<String> = Vec::new();
        for printing in &printings {
            if !printing.lang.is_empty() && !langs.contains(&printing.lang) {
                langs.push(printing.lang.clone());
            }
        }
        self.printings_cache
            .insert(card, (printings.clone(), from_catalog));
        picker.printings = printings;
        picker.langs = langs;
        picker.at = 0;
        if picker
            .lang
            .as_ref()
            .is_some_and(|lang| !picker.langs.contains(lang))
        {
            picker.lang = None;
        }
        if picker
            .set
            .as_ref()
            .is_some_and(|set| !picker.sets().iter().any(|(code, _)| *code == set))
        {
            picker.set = None;
        }
        // Both filter values may still exist separately while their combination
        // vanished in the refreshed catalog. Keep the language, widen the set.
        if picker.is_empty() {
            picker.set = None;
        }
        picker.select_original();
        if let Some((id, finish, force)) = picker.refresh_selection.take() {
            picker.at = picker
                .visible()
                .iter()
                .position(|p| p.scryfall_id == id)
                .unwrap_or(0);
            picker.finish = finish;
            picker.force_finish = force;
        }
        picker.settle();
    }

    /// The gateway's one-printing answer is shown, and the client has gone
    /// to Scryfall for the rest ([`Picker::widening`]). Matched on the card
    /// as [`Self::set_printings`] is.
    pub fn widen_printings(&mut self, card: u32) {
        if self.limited.is_some() {
            return;
        }
        if let Some(picker) = self.picker.as_mut()
            && picker.card == card
            && !picker.from_catalog
        {
            picker.widening = true;
        }
    }

    /// Moves the carousel, wrapping at both ends.
    ///
    /// Wrapping rather than stopping because the carousel is a ring of art
    /// with no beginning: a player flicking through twelve printings should
    /// not have to notice which one the list happened to start at.
    pub fn picker_step(&mut self, by: i32) {
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        let len = picker.len();
        if len == 0 {
            return;
        }
        let len_i = i64::try_from(len).unwrap_or(1);
        let at = i64::try_from(picker.at).unwrap_or(0);
        let next = (at + i64::from(by)).rem_euclid(len_i);
        picker.at = usize::try_from(next).unwrap_or(0);
        picker.settle();
    }

    /// Jumps the carousel to one printing.
    pub fn picker_go(&mut self, at: usize) {
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        picker.at = at;
        picker.settle();
    }

    /// Limits the carousel to one language, or to all of them.
    pub fn picker_set_lang(&mut self, lang: Option<&str>) {
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        picker.lang = lang.map(str::to_string);
        picker.set = None;
        // The card the player was looking at is almost certainly not at the
        // same offset in a shorter list, so the carousel restarts rather than
        // landing somewhere arbitrary.
        picker.at = 0;
        picker.settle();
    }

    /// Whether a circled pair fits this deck's commander identity.
    #[must_use]
    pub fn circles_allowed(&self, pair: baylee_core::color::ColorPair) -> bool {
        if self.commanders.is_empty() {
            return true;
        }
        let allowed: String = self
            .commanders
            .iter()
            .filter_map(|slot| self.pool.get(*slot))
            .map(|card| card.identity.as_str())
            .collect();
        [pair.first(), pair.second()]
            .iter()
            .all(|color| allowed.contains(color.symbol()))
            || baylee_cards::formats::takes_any_identity(
                &self.leader_indices(),
                baylee_core::generated::index::CRYPTIC_SPIRES,
            )
    }

    /// The deck's leaders as the registry knows them.
    pub(super) fn leader_indices(&self) -> Vec<baylee_core::ids::CardIndex> {
        self.commanders
            .iter()
            .filter_map(|slot| self.pool.get(*slot))
            .map(|card| baylee_core::ids::CardIndex::new(card.index))
            .collect()
    }

    /// Fixes the two circles before adding or restyling a Cryptic Spires copy.
    pub fn picker_set_circles(&mut self, pair: baylee_core::color::ColorPair) {
        if pair.first() == pair.second() || !self.circles_allowed(pair) {
            return;
        }
        if let Some(picker) = &mut self.picker
            && picker.needs_circles()
        {
            picker.circles = Some(pair);
        }
    }

    /// Whether the current picker has every required legal deck choice.
    #[must_use]
    pub fn picker_choices_valid(&self) -> bool {
        self.picker.as_ref().is_some_and(|picker| {
            if picker.needs_circles() {
                picker
                    .circles
                    .is_some_and(|pair| pair.first() != pair.second() && self.circles_allowed(pair))
            } else {
                picker.circles.is_none()
            }
        })
    }

    /// Chooses a finish, if the current printing was sold in it.
    pub fn picker_set_finish(&mut self, finish: Finish) {
        if self.limited.is_some() {
            return;
        }
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        if picker.force_finish || picker.current().is_some_and(|p| p.has(finish)) {
            picker.finish = finish;
        }
    }

    /// Adds the picked printing to the deck and closes the dialog.
    ///
    /// Returns whether it was added: the copy limit still applies, and it
    /// applies to the *card* — four Lightning Bolts are four Lightning Bolts
    /// however many different pieces of cardboard they are.
    pub fn picker_confirm(&mut self) -> bool {
        if !self.picker_choices_valid() {
            return false;
        }
        let Some(picker) = self.picker.as_ref() else {
            return false;
        };
        let (slot, zone) = (picker.slot, picker.zone);
        let choice = self.picked_choice();
        let replacement = picker.replacing.clone();
        let added = if let Some(mut original) = replacement {
            let entries = match zone {
                Zone::Main => &mut self.main,
                Zone::Side => &mut self.side,
            };
            if let Some(at) = entries.iter().position(|e| e == &original) {
                entries.remove(at);
                original.print = choice;
                if let Some(existing) = entries.iter_mut().find(|e| {
                    e.slot == original.slot && e.print == original.print && e.note == original.note
                }) {
                    existing.count += original.count;
                } else {
                    entries.push(original);
                }
                self.sort_zone(zone);
                self.touch();
                true
            } else {
                false
            }
        } else {
            self.add_print(slot, zone, choice)
        };
        self.picker = None;
        self.replacing = None;
        added
    }

    /// The deck row the current pick writes.
    ///
    /// Narrow, not exhaustive: a row records what the player *chose*, and a
    /// choice that changes nothing writes nothing. Picking the default
    /// printing of a card leaves `4 Lightning Bolt` exactly as it was, which
    /// is what keeps a deck built before this feature existed from growing
    /// noise the first time it is saved.
    #[must_use]
    pub fn picked_choice(&self) -> PrintChoice {
        let Some(picker) = self.picker.as_ref() else {
            return PrintChoice::default();
        };
        let Some(printing) = picker.current() else {
            return PrintChoice::default();
        };
        let reference = self
            .pool
            .get(picker.slot)
            .map_or_default(|c| c.scryfall_id.as_str());

        let mut choice = PrintChoice {
            choices: baylee_core::card_metadata::DeckChoices {
                circled_colors: picker.circles,
            },
            finish: (picker.finish != Finish::Normal).then_some(picker.finish),
            ..PrintChoice::default()
        };
        if !printing.lang.is_empty() && printing.lang != "en" {
            choice.lang = Some(printing.lang.clone());
        }
        if !printing.set.is_empty() {
            choice.set = Some(printing.set.to_uppercase());
            if !printing.collector_number.is_empty() {
                choice.collector_number = Some(printing.collector_number.clone());
            }
        }
        if !printing.scryfall_id.is_empty() && printing.scryfall_id != reference {
            // Preserve the actual art key even with set metadata: the client
            // cannot resolve a set/number back to an image without a catalog.
            choice.scryfall_id = Some(printing.scryfall_id.clone());
        }
        choice
    }

    // ------------------------------------------------------------ the deck

    /// Which list the next add goes to.
    pub fn set_zone(&mut self, zone: Zone) {
        if !self.adventure() {
            self.zone = zone;
        }
    }

    /// Whether another copy fits the zone and its collection. A particular
    /// printing may still require an extra choice before it can be added.
    #[must_use]
    pub fn can_add(&self, slot: usize, zone: Zone) -> bool {
        self.limited_add(slot, zone) && self.room_in_zone(slot, zone)
    }

    fn room_in_zone(&self, slot: usize, zone: Zone) -> bool {
        if self.pool.get(slot).is_none() {
            return false;
        }
        // The realm's only copy limit is the owned stock. It applies
        // to spells and basic lands alike.
        if self.adventure() {
            return true;
        }
        let counts = self.counts();
        let filled = match zone {
            Zone::Main => counts.main,
            Zone::Side => counts.side,
        };
        filled < MAX_DECK_CARDS
            && self.within_copy_limit(slot, usize::from(self.count_of(slot, zone)) + 1)
    }

    pub(super) fn within_copy_limit(&self, slot: usize, count: usize) -> bool {
        let card = &self.pool[slot];
        // The largest number any format takes, whatever format the deck is
        // held to: a deck over its own format's is told so and kept.
        card.basic_land
            || formats::copy_limit(Shape::Constructed, CardIndex::new(card.index))
                .is_none_or(|limit| count <= limit)
    }

    /// Adds one copy, up to what the format allows.
    ///
    /// Returns whether anything changed, so a shell can say why a click did
    /// nothing rather than looking broken.
    pub fn add(&mut self, slot: usize, zone: Zone) -> bool {
        self.add_print(slot, zone, PrintChoice::default())
    }

    /// Adds one copy of a card in a printing the player chose.
    ///
    /// Two copies with different printings are two rows, because that is what
    /// a deck list says and what a collection holds — but the copy limit is
    /// on the *card*: four Lightning Bolts are four Lightning Bolts however
    /// many different pieces of cardboard they are.
    pub fn add_print(&mut self, slot: usize, zone: Zone, print: PrintChoice) -> bool {
        if !self.can_add(slot, zone) {
            return false;
        }
        let Some(print) = self.accepted_print(slot, zone, print) else {
            return false;
        };
        self.put_copy(slot, zone, print);
        true
    }

    fn accepted_print(&self, slot: usize, zone: Zone, print: PrintChoice) -> Option<PrintChoice> {
        let card = self.pool.get(slot)?;
        let print = self
            .limited()
            .and_then(|limits| limits.stock.get(&card.index))
            .map_or(print, |holding| holding.print.clone());
        let spires = card.index == baylee_core::generated::index::CRYPTIC_SPIRES.get();
        if !print.choices.is_valid()
            || spires != print.choices.circled_colors.is_some()
            || print
                .choices
                .circled_colors
                .is_some_and(|pair| !self.circles_allowed(pair))
        {
            return None;
        }
        let entries = self.entries(zone);
        (entries.len() < MAX_DECK_LINES
            || entries.iter().any(|e| e.slot == slot && e.print == print))
        .then_some(print)
    }

    fn put_copy(&mut self, slot: usize, zone: Zone, print: PrintChoice) {
        let entries = match zone {
            Zone::Main => &mut self.main,
            Zone::Side => &mut self.side,
        };
        if let Some(entry) = entries
            .iter_mut()
            .find(|e| e.slot == slot && e.print == print)
        {
            entry.count += 1;
        } else {
            entries.push(Entry {
                slot,
                count: 1,
                print,
                note: None,
            });
        }
        self.touch();
        self.last_added.retain(|held| *held != slot);
        self.last_added.insert(0, slot);
        self.last_added.truncate(LAST_ADDED);
        self.sort_zone(zone);
    }

    /// Removes one copy, dropping the row when the last one goes.
    ///
    /// From the *last* row of that card, so it undoes the most recent add:
    /// picking a foil and then changing your mind takes the foil back, not
    /// one of the plain copies that were already there.
    ///
    /// The copy a commander leads with is not one the list shows, so it is
    /// not one this takes: it leaves with its role.
    pub fn remove(&mut self, slot: usize, zone: Zone) -> bool {
        if self.listed_of(slot, zone) == 0 {
            return false;
        }
        let entries = match zone {
            Zone::Main => &mut self.main,
            Zone::Side => &mut self.side,
        };
        let Some(at) = entries.iter().rposition(|e| e.slot == slot) else {
            return false;
        };
        Self::take_one(entries, at);
        self.touch();
        true
    }

    /// Removes one copy from a named row of the deck list.
    ///
    /// The list addresses rows, not cards: two printings of the same card are
    /// two lines, and a player tapping one of them means that one.
    pub fn remove_at(&mut self, at: usize, zone: Zone) -> bool {
        if self
            .entries(zone)
            .get(at)
            .is_none_or(|entry| self.fixed_commander(entry.slot))
        {
            return false;
        }
        let entries = match zone {
            Zone::Main => &mut self.main,
            Zone::Side => &mut self.side,
        };
        Self::take_one(entries, at);
        self.touch();
        true
    }

    /// One copy off a row, and the row itself when that was the last.
    fn take_one(entries: &mut Vec<Entry>, at: usize) {
        entries[at].count -= 1;
        if entries[at].count == 0 {
            entries.remove(at);
        }
    }

    /// Sets the deck's name.
    pub fn set_name(&mut self, name: &str) {
        if self.adventure() {
            return;
        }
        self.name = crate::textbuf::TextBuffer::new(name);
        self.touch_name();
    }

    /// Seeds a default name on a brand-new deck without marking it dirty or
    /// entering rename mode, and selects the text so typing replaces it.
    pub fn set_default_name(&mut self, default_name: &str) {
        if self.name.text().trim().is_empty() {
            let mut buf = crate::textbuf::TextBuffer::new(default_name);
            buf.select_all();
            self.name = buf;
            self.naming = false;
            self.recheck();
        }
    }

    /// Types one character into the name.
    pub fn type_name(&mut self, ch: char) {
        if self.adventure() {
            return;
        }
        self.name.insert(&ch.to_string());
        self.touch_name();
    }

    /// Deletes the last character of the name.
    pub fn backspace_name(&mut self) {
        if self.adventure() {
            return;
        }
        self.name.delete_back();
        self.touch_name();
    }

    // ----------------------------------------------------------- one card

    /// The card the card window is open on, if any (either door).
    #[must_use]
    pub fn inspecting(&self) -> Option<usize> {
        self.picker.as_ref().map(Picker::slot)
    }

    /// Opens the card window through the row's door. Reading one is a
    /// separate act from adding it: on a touch screen there is no hover to
    /// read with, and a builder where a card cannot be read is not one.
    pub fn inspect(&mut self, slot: usize) -> Option<LobbyRequest> {
        let request = self.open_picker(slot, self.zone);
        if let Some(picker) = &mut self.picker {
            picker.door = Door::Row;
        }
        request
    }

    /// Opens the card window on a deck row through the row's door: ← →
    /// walk that zone's rows, the primary still adds.
    pub fn inspect_row(&mut self, at: usize, zone: Zone) -> Option<LobbyRequest> {
        let request = self.open_row_picker(at, zone);
        if let Some(picker) = &mut self.picker {
            picker.door = Door::Row;
        }
        request
    }

    /// Closes it again.
    pub fn stop_inspecting(&mut self) {
        self.close_picker();
    }

    /// The window's primary through a row door, and its ⇧Enter: one copy in
    /// the chosen printing, the window staying open.
    pub fn window_add(&mut self, zone: Zone) -> bool {
        let Some(slot) = self.picker.as_ref().map(Picker::slot) else {
            return false;
        };
        let choice = self.picked_choice();
        let added = self.add_print(slot, zone, choice);
        self.resync_replacing();
        added
    }

    /// The window's `− n +` for one zone: written at once, under the copy
    /// limit. On the row the window was opened on, that row; elsewhere one
    /// copy in the chosen printing in, or the newest copy out.
    pub fn window_step(&mut self, zone: Zone, more: bool) -> bool {
        let Some(picker) = self.picker.as_ref() else {
            return false;
        };
        let slot = picker.slot;
        if self.fixed_commander(slot) || (!more && self.listed_of(slot, zone) == 0) {
            return false;
        }
        let mine = picker.replacing.clone().filter(|_| picker.zone == zone);
        let changed = match (more, mine) {
            (true, Some(row)) => self.add_print(slot, zone, row.print),
            (true, None) => {
                let choice = self.picked_choice();
                self.add_print(slot, zone, choice)
            }
            (false, Some(row)) => {
                let entries = match zone {
                    Zone::Main => &mut self.main,
                    Zone::Side => &mut self.side,
                };
                match entries.iter().position(|e| e == &row) {
                    Some(at) => {
                        Self::take_one(entries, at);
                        self.touch();
                        true
                    }
                    None => false,
                }
            }
            (false, None) => self.remove(slot, zone),
        };
        self.resync_replacing();
        changed
    }

    /// The row the window was opened on follows its count; a row that is
    /// gone leaves a window that adds, as a pool card's does.
    fn resync_replacing(&mut self) {
        let Some(picker) = self.picker.as_ref() else {
            return;
        };
        let Some(row) = picker.replacing.clone() else {
            return;
        };
        let zone = picker.zone;
        let now = self
            .entries(zone)
            .iter()
            .find(|e| e.slot == row.slot && e.print == row.print && e.note == row.note)
            .cloned();
        if let Some(picker) = &mut self.picker {
            picker.replacing = now;
        }
    }

    /// ← → in the window: the previous or next card of the list it came
    /// from (the deck zone's rows, or the pool's results), the door kept.
    /// `None` when there is nothing that way, or no request is needed.
    pub fn window_neighbour(&mut self, by: i32) -> (bool, Option<LobbyRequest>) {
        let Some(picker) = self.picker.as_ref() else {
            return (false, None);
        };
        let (slot, door, list, pool_pos) = (picker.slot, picker.door, picker.list, picker.pool_pos);
        let slots: Vec<usize> = match list {
            Some(zone) => self.entries(zone).iter().map(|e| e.slot).collect(),
            None => self.results().to_vec(),
        };
        if slots.is_empty() {
            return (false, None);
        }
        let here = list
            .zip(picker.replacing.as_ref())
            .and_then(|(zone, row)| self.entries(zone).iter().position(|e| e == row))
            .or_else(|| slots.iter().position(|s| *s == slot));
        let to = if let Some(here) = here {
            let Some(to) = here
                .checked_add_signed(isize::try_from(by).unwrap_or(0))
                .filter(|to| *to < slots.len())
            else {
                return (false, None);
            };
            to
        } else if let (None, Some(pos)) = (list, pool_pos) {
            // The inspected pool card was hidden from `results` after being
            // added to the deck; step from the position it occupied.
            match by.cmp(&0) {
                std::cmp::Ordering::Greater => {
                    let Ok(step) = usize::try_from(by - 1) else {
                        return (false, None);
                    };
                    let candidate = pos.saturating_add(step);
                    if candidate >= slots.len() {
                        return (false, None);
                    }
                    candidate
                }
                std::cmp::Ordering::Less => {
                    let Ok(back) = usize::try_from(-by) else {
                        return (false, None);
                    };
                    let clamped = pos.min(slots.len());
                    let Some(candidate) = clamped.checked_sub(back) else {
                        return (false, None);
                    };
                    candidate
                }
                std::cmp::Ordering::Equal => return (false, None),
            }
        } else {
            return (false, None);
        };
        let request = match list {
            Some(zone) => self.open_row_picker(to, zone),
            None => self.open_picker(slots[to], self.zone),
        };
        if let Some(picker) = &mut self.picker {
            picker.door = door;
        }
        (true, request)
    }

    // ------------------------------------------------------------ the caret

    /// Which box the caret is in.
    #[must_use]
    pub fn focus(&self) -> BuildField {
        self.focus
    }

    /// How many times the caret has been placed. See [`BuildField`].
    #[must_use]
    pub fn focus_epoch(&self) -> u64 {
        self.focus_epoch
    }

    /// Puts the caret in a box.
    pub fn focus_on(&mut self, field: BuildField) {
        if self.adventure() && field != BuildField::Search {
            return;
        }
        self.focus = field;
        if field == BuildField::PickerSet
            && let Some(p) = &mut self.picker
        {
            p.set_open = true;
            p.set_query.clear();
            p.set_cursor = 0;
        }
        self.focus_epoch = self.focus_epoch.wrapping_add(1);
    }

    /// Moves the caret to the other box.
    pub fn cycle_focus(&mut self) {
        self.focus_on(match self.focus {
            BuildField::Search => BuildField::Name,
            BuildField::Name
            | BuildField::PickerSet
            | BuildField::Assist
            | BuildField::ReplaceSearch
            | BuildField::DeckSearch => BuildField::Search,
            BuildField::ListName => BuildField::ListSearch,
            BuildField::ListSearch => BuildField::ListName,
            BuildField::ImportName => BuildField::ImportSearch,
            BuildField::ImportSearch => BuildField::ImportName,
        });
    }

    /// What the focused box holds.
    #[must_use]
    pub fn focused_text(&self) -> &str {
        match self.focus {
            BuildField::Search => self.search.field.text(),
            BuildField::DeckSearch => self.deck_search.text(),
            BuildField::Name => self.name.text(),
            BuildField::PickerSet => self.buffer(BuildField::PickerSet).text(),
            BuildField::ListName
            | BuildField::ListSearch
            | BuildField::Assist
            | BuildField::ImportName
            | BuildField::ReplaceSearch
            | BuildField::ImportSearch => self.buffer(self.focus).text(),
        }
    }

    /// Replaces the focused box wholesale, as a platform text field does.
    pub fn set_focused(&mut self, value: &str) {
        match self.focus {
            BuildField::Search => self.set_text(value),
            BuildField::Name => self.set_name(value),
            field @ (BuildField::DeckSearch
            | BuildField::PickerSet
            | BuildField::ListName
            | BuildField::ListSearch
            | BuildField::Assist
            | BuildField::ImportName
            | BuildField::ReplaceSearch
            | BuildField::ImportSearch) => {
                self.edit_buffer(field, |b| {
                    b.clear();
                    b.insert(value);
                });
            }
        }
    }

    /// The field's real caret/selection, shared by native and browser editing.
    #[must_use]
    pub fn buffer(&self, field: BuildField) -> &crate::textbuf::TextBuffer {
        match field {
            BuildField::Search => &self.search.field,
            BuildField::DeckSearch => &self.deck_search,
            BuildField::Name => &self.name,
            BuildField::Assist => &self.assist,
            BuildField::PickerSet => self
                .picker
                .as_ref()
                .map_or(&self.search.field, |p| &p.set_query),
            BuildField::ListName => self
                .list_editor
                .as_ref()
                .map_or(&self.search.field, |list| &list.name),
            BuildField::ListSearch => self
                .list_editor
                .as_ref()
                .map_or(&self.search.field, |list| &list.search.field),
            BuildField::ReplaceSearch => self
                .replacing
                .as_ref()
                .map_or(&self.search.field, |open| &open.search.field),
            BuildField::ImportName | BuildField::ImportSearch => {
                self.review_buffer(field).unwrap_or(&self.search.field)
            }
        }
    }

    /// Apply one batch of input and filter only when the text actually changes.
    pub fn edit_buffer(
        &mut self,
        field: BuildField,
        edit: impl FnOnce(&mut crate::textbuf::TextBuffer),
    ) {
        if self.adventure() && field != BuildField::Search {
            return;
        }
        if matches!(field, BuildField::ImportName | BuildField::ImportSearch) {
            // The review keeps its own boxes, and its own rules for them.
            self.edit_review_buffer(field, edit);
            return;
        }
        let buffer = match field {
            BuildField::Search => &mut self.search.field,
            BuildField::DeckSearch => &mut self.deck_search,
            BuildField::Name => &mut self.name,
            BuildField::Assist => &mut self.assist,
            BuildField::PickerSet => {
                let Some(p) = &mut self.picker else {
                    return;
                };
                &mut p.set_query
            }
            BuildField::ReplaceSearch => {
                let Some(open) = &mut self.replacing else {
                    return;
                };
                &mut open.search.field
            }
            BuildField::ImportName | BuildField::ImportSearch => return,
            BuildField::ListName | BuildField::ListSearch => {
                let Some(list) = &mut self.list_editor else {
                    return;
                };
                if field == BuildField::ListName {
                    &mut list.name
                } else {
                    &mut list.search.field
                }
            }
        };
        let before = buffer.text().to_owned();
        edit(buffer);
        if buffer.text() == before {
            return;
        }
        match field {
            BuildField::Search => self.retext(),
            BuildField::Name => self.touch_name(),
            BuildField::PickerSet => {
                if let Some(p) = &mut self.picker {
                    p.set_cursor = 0;
                    p.set_open = true;
                }
            }
            BuildField::ListName => {
                if let Some(list) = &mut self.list_editor {
                    list.renamed();
                }
            }
            BuildField::ListSearch => self.refilter_list(),
            BuildField::ReplaceSearch => self.find_replacements(),
            BuildField::ImportName | BuildField::ImportSearch | BuildField::DeckSearch => {}
            BuildField::Assist => {
                // Central refuses a longer prompt whole: the box holds no more.
                let text = self.assist.text();
                if text.chars().count() > crate::assistant::MAX_PROMPT_CHARS {
                    let kept: String = text
                        .chars()
                        .take(crate::assistant::MAX_PROMPT_CHARS)
                        .collect();
                    let caret = self.assist.cursor().min(kept.len());
                    self.assist.set(&kept, caret, None);
                }
            }
        }
    }

    /// Types one character into the focused box.
    pub fn type_focused(&mut self, ch: char) {
        match self.focus {
            BuildField::Search => self.type_char(ch),
            BuildField::Name => self.type_name(ch),
            field @ (BuildField::DeckSearch
            | BuildField::PickerSet
            | BuildField::ListName
            | BuildField::ListSearch
            | BuildField::Assist
            | BuildField::ImportName
            | BuildField::ReplaceSearch
            | BuildField::ImportSearch) => {
                self.edit_buffer(field, |b| b.insert(&ch.to_string()));
            }
        }
    }

    /// Deletes the last character of the focused box.
    pub fn backspace_focused(&mut self) {
        match self.focus {
            BuildField::Search => self.backspace(),
            BuildField::Name => self.backspace_name(),
            field @ (BuildField::DeckSearch
            | BuildField::PickerSet
            | BuildField::ListName
            | BuildField::ListSearch
            | BuildField::Assist
            | BuildField::ImportName
            | BuildField::ReplaceSearch
            | BuildField::ImportSearch) => {
                self.edit_buffer(field, |b| {
                    b.delete_back();
                });
            }
        }
    }

    /// Keeps a zone in deck-list order: by group, then cost, then name.
    /// Files a zone's entries the way a deck list is printed.
    ///
    /// Same-card entries sort next to each other and then by the printing, so
    /// the plain copies come before the foils and the order does not shuffle
    /// between saves.
    pub(super) fn sort_zone(&mut self, zone: Zone) {
        let pool = &self.pool;
        let entries = match zone {
            Zone::Main => &mut self.main,
            Zone::Side => &mut self.side,
        };
        entries.sort_by(|a, b| {
            let (x, y) = (&pool[a.slot], &pool[b.slot]);
            x.group()
                .cmp(&y.group())
                .then_with(|| x.cmc.cmp(&y.cmc))
                .then_with(|| x.name.cmp(&y.name))
                .then_with(|| print_key(&a.print).cmp(&print_key(&b.print)))
        });
    }

    // ------------------------------------------------------- what it adds up to

    /// The deck's cards no game takes ([`PoolCard::plays`]), sideboard and
    /// commanders included, once each and in the lists' order: the ones
    /// [`Counts::waiting`] counts copies of.
    #[must_use]
    pub fn waiting_slots(&self) -> Vec<usize> {
        let mut slots: Vec<usize> = Vec::new();
        for entry in self.main.iter().chain(&self.side) {
            if self.waits(entry) && !slots.contains(&entry.slot) {
                slots.push(entry.slot);
            }
        }
        slots
    }

    /// [`Self::waiting_slots`] by the names the player reads.
    #[must_use]
    pub fn waiting_names(&self) -> Vec<String> {
        self.waiting_slots()
            .into_iter()
            .map(|slot| self.pool[slot].name.clone())
            .collect()
    }

    /// Whether a row's card is one no game takes.
    fn waits(&self, entry: &Entry) -> bool {
        self.pool.get(entry.slot).is_some_and(|card| !card.plays())
    }

    /// What the deck adds up to as it is stored, its commanders among the
    /// main deck's cards: what the check, the limits and a save read. What
    /// the screen shows beside a commander is [`Self::library_counts`].
    #[must_use]
    pub fn counts(&self) -> Counts {
        let mut counts = self.tally(self.main.iter().map(|entry| (entry, entry.count)));
        for entry in &self.side {
            counts.side += u32::from(entry.count);
            if self.waits(entry) {
                counts.waiting += u32::from(entry.count);
            }
        }
        counts
    }

    /// Adds up main-deck rows, each with the copies that count.
    pub(super) fn tally<'a>(&self, rows: impl Iterator<Item = (&'a Entry, u16)>) -> Counts {
        let mut counts = Counts::default();
        for (entry, copies) in rows {
            let Some(card) = self.pool.get(entry.slot) else {
                continue;
            };
            let n = u32::from(copies);
            counts.main += n;
            if card.is("Land") {
                counts.lands += n;
            } else if card.is("Creature") {
                counts.creatures += n;
            } else {
                counts.spells += n;
            }
            if !card.plays() {
                counts.waiting += n;
            }
        }
        counts
    }

    /// The mana curve of the deck's non-land cards, its commanders left out
    /// as every number of the Stats page leaves them out. The last bucket is
    /// "that mana value or more".
    #[must_use]
    pub fn curve(&self) -> [u16; CURVE_BUCKETS] {
        let mut curve = [0u16; CURVE_BUCKETS];
        for (entry, copies) in self.beside_leaders() {
            if let Some(card) = self.pool.get(entry.slot)
                && let Some(bucket) = card.bucket()
            {
                curve[bucket] = curve[bucket].saturating_add(copies);
            }
        }
        curve
    }

    /// Coloured mana symbols in the costs of the cards beside the
    /// commanders, in `WUBRG` order — the number a mana base is actually
    /// built against.
    #[must_use]
    pub fn pips(&self) -> [u16; 5] {
        self.pips_of(self.beside_leaders().map(|(entry, n)| (entry.slot, n)))
    }

    /// Coloured mana symbols in the costs of `cards`, slots and copies.
    pub(super) fn pips_of(&self, cards: impl Iterator<Item = (usize, u16)>) -> [u16; 5] {
        let mut pips = [0u16; 5];
        for (slot, copies) in cards {
            let Some(card) = self.pool.get(slot) else {
                continue;
            };
            for symbol in card.mana_cost.chars() {
                if let Some(at) = "WUBRG".find(symbol) {
                    pips[at] = pips[at].saturating_add(copies);
                }
            }
        }
        pips
    }

    /// Appends construction-choice errors without discarding imported rows.
    fn choice_problems(&self, lang: Lang, out: &mut Vec<Problem>) {
        for entry in self.main.iter().chain(&self.side) {
            let spires = self.pool.get(entry.slot).is_some_and(|card| {
                card.index == baylee_core::generated::index::CRYPTIC_SPIRES.get()
            });
            if !entry.print.choices.is_valid()
                || spires != entry.print.choices.circled_colors.is_some()
            {
                out.push(Problem {
                    blocking: true,
                    message: Phrase::SpiresNeedsCircles.text(lang).into(),
                });
            } else if entry
                .print
                .choices
                .circled_colors
                .is_some_and(|pair| !self.circles_allowed(pair))
            {
                out.push(Problem {
                    blocking: true,
                    message: Phrase::SpiresOutsideIdentity.text(lang).into(),
                });
            }
        }
    }

    /// Everything worth telling the player, refusals first.
    ///
    /// The blocking half is exactly what `POST /decks` enforces. Keeping the
    /// two in step is what lets the save button be trusted: if it is live, the
    /// deck saves.
    #[must_use]
    pub fn problems(&self, lang: Lang) -> Vec<Problem> {
        if self.adventure() {
            return self
                .overview(lang)
                .problems
                .into_iter()
                .map(|line| Problem {
                    blocking: true,
                    message: line.text,
                })
                .collect();
        }
        let mut out = Vec::new();
        let counts = self.counts();
        let name = self.name.text().trim();
        if name.is_empty() {
            out.push(Problem {
                blocking: true,
                message: Phrase::DeckNeedsName.text(lang).to_string(),
            });
        } else if name.len() > 64 {
            out.push(Problem {
                blocking: true,
                message: Phrase::DeckNameTooLong.text(lang).to_string(),
            });
        }
        if self.main.is_empty() {
            out.push(Problem {
                blocking: true,
                message: Phrase::DeckIsEmpty.text(lang).to_string(),
            });
        }
        if self.main.len() > MAX_DECK_LINES || self.side.len() > MAX_DECK_LINES {
            out.push(Problem {
                blocking: true,
                message: Phrase::TooManyLines.fill(lang, &[&MAX_DECK_LINES.to_string()]),
            });
        }
        if counts.main > MAX_DECK_CARDS || counts.side > MAX_DECK_CARDS {
            out.push(Problem {
                blocking: true,
                message: Phrase::TooManyCards.fill(lang, &[&MAX_DECK_CARDS.to_string()]),
            });
        }
        for name in &self.missing {
            out.push(Problem {
                blocking: true,
                message: Phrase::CardGoneFromPool.fill(lang, &[name]),
            });
        }
        if counts.waiting > 0 && self.refuses_waiting {
            out.push(Problem {
                blocking: true,
                message: Phrase::GatewayKeepsNoWaiting
                    .fill(lang, &[&self.waiting_names().join(", ")]),
            });
        }
        self.choice_problems(lang, &mut out);
        // Advice from here down. None of it stops a save.
        if let Some(name) = &self.stale_commander {
            // Advice rather than a block, and the wording says what will
            // happen rather than asking for something. There is no button
            // that puts this mark back — the card is not one the `?` menu
            // offers a commander chip on, which is the whole reason it is
            // stale — so blocking here would be a deck that cannot be saved
            // and cannot be fixed either. Naming another commander clears
            // it; saving as it stands is a Freeform deck, and the player is
            // told so before they press the button rather than at the table.
            out.push(Problem {
                blocking: false,
                message: Phrase::CommanderNoLongerEligible.fill(lang, &[name]),
            });
        }
        // With a format chosen the overview says this and says it exactly;
        // this is the advice for a deck that keeps to none.
        let free = self.format() == baylee_cards::formats::FREEFORM;
        if free && counts.main > 0 && counts.main < MIN_CONSTRUCTED {
            out.push(Problem {
                blocking: false,
                message: Phrase::DeckTooSmall.fill(
                    lang,
                    &[&counts.main.to_string(), &MIN_CONSTRUCTED.to_string()],
                ),
            });
        }
        if free && counts.side > MAX_SIDEBOARD {
            out.push(Problem {
                blocking: false,
                message: Phrase::SideboardTooBig.fill(lang, &[&MAX_SIDEBOARD.to_string()]),
            });
        }
        // Said of the library, which is what the lands are drawn from.
        let library = self.library_counts();
        if counts.main >= MIN_CONSTRUCTED && library.lands * 3 < library.main {
            out.push(Problem {
                blocking: false,
                message: Phrase::ThinOnLands.fill(
                    lang,
                    &[&library.lands.to_string(), &library.main.to_string()],
                ),
            });
        }
        if !self.refuses_waiting
            && let Some(message) = self.waiting_line(lang)
        {
            out.push(Problem {
                blocking: false,
                message,
            });
        }
        out
    }

    /// How many copies no game takes and which cards they are, or `None` for
    /// a deck that is ready. Named, as the import's review names them (QA
    /// 07.12.2026: "8 cards are not fully implemented" beside an import that
    /// had said every card was playable, and neither said which).
    #[must_use]
    pub fn waiting_line(&self, lang: Lang) -> Option<String> {
        let copies = self.counts().waiting;
        (copies > 0).then(|| {
            Phrase::ShakyCards.fill_count(
                lang,
                copies as usize,
                &[&self.waiting_names().join(", ")],
            )
        })
    }

    /// Whether the deck would save.
    #[must_use]
    pub fn saveable(&self) -> bool {
        // A loadout's name is just a localized label. The realm saves a
        // bounded count vector and never receives that name.
        if self.adventure() {
            return self.standing() == baylee_cardtext::Standing::Legal;
        }
        // English, because nothing is shown: only whether the list is empty
        // is being asked, and that answer is the same in every language.
        !self.problems(Lang::En).iter().any(|p| p.blocking)
            && (self.limited.is_none() || self.standing() == baylee_cardtext::Standing::Legal)
    }

    // ------------------------------------------------------- the commander

    /// The deck's commanders, as slots in the pool.
    ///
    /// Two of them under the partner rule (CR 702.124), and the order is the
    /// order they were named in.
    #[must_use]
    pub fn commanders(&self) -> &[usize] {
        &self.commanders
    }

    /// Whether this slot is one of them.
    #[must_use]
    pub fn is_commander(&self, slot: usize) -> bool {
        self.commanders.contains(&slot)
    }

    /// The deck row that holds this commander, as an index into
    /// `entries(Zone::Main)`, whichever list is on screen.
    ///
    /// The commander box draws the printing this row names and opens the
    /// picker on it, as a deck row does for itself. `None` when the card is
    /// not in the deck, for instance after it was moved to the sideboard.
    #[must_use]
    pub fn commander_row(&self, slot: usize) -> Option<usize> {
        self.main.iter().position(|entry| entry.slot == slot)
    }

    /// The commanders' English names — what the gateway is told.
    #[must_use]
    pub fn commander_names(&self) -> Vec<String> {
        self.commanders
            .iter()
            .filter_map(|slot| self.pool.get(*slot))
            .map(|card| card.english_name.clone())
            .collect()
    }

    /// Makes a card the deck's commander.
    ///
    /// Refused for a card the rules cannot seat as one — the pool says which,
    /// and offering a choice the deck's check would then call illegal is
    /// worse than not offering it.
    ///
    /// A commander is also a card in the deck, so this puts one there if it
    /// is not already: choosing a leader that is not in the ninety-nine is a
    /// deck nobody meant to build.
    ///
    /// Replaces the commander selection. Use `add_partner` to keep the first leader.
    pub fn set_commander(&mut self, slot: usize) -> bool {
        if self.adventure() || !self.pool.get(slot).is_some_and(|card| card.commander) {
            return false;
        }
        if self.commanders == [slot] {
            return true;
        }
        if self.count_of(slot, Zone::Main) == 0 && !self.add(slot, Zone::Main) {
            return false;
        }
        self.commanders = vec![slot];
        self.touch();
        self.stale_commander = None;
        true
    }

    /// Whether the server permits this card beside the selected commander.
    #[must_use]
    pub fn can_partner(&self, slot: usize) -> bool {
        if self.limited.is_some() {
            return false;
        }
        let [first] = self.commanders.as_slice() else {
            return false;
        };
        let (Some(a), Some(b)) = (self.card(*first), self.card(slot)) else {
            return false;
        };
        *first != slot && a.partners.contains(&b.index)
    }

    /// Add a compatible second commander without replacing the first.
    pub fn add_partner(&mut self, slot: usize) -> bool {
        if !self.can_partner(slot) {
            return false;
        }
        if self.count_of(slot, Zone::Main) == 0 && !self.add(slot, Zone::Main) {
            return false;
        }
        self.commanders.push(slot);
        self.touch();
        true
    }

    /// Remove a role, keeping the deck cards and any commander that can lead alone.
    pub fn remove_commander(&mut self, slot: usize) {
        if self.fixed_commander(slot) {
            return;
        }
        let before = self.commanders.len();
        self.commanders.retain(|leader| *leader != slot);
        if before != self.commanders.len() {
            if let [remaining] = self.commanders.as_slice()
                && !self.card(*remaining).is_some_and(|card| card.commander)
            {
                self.commanders.clear();
            }
            self.touch();
        }
    }

    /// Takes every commander mark off, leaving the cards in the deck.
    pub fn clear_commander(&mut self) {
        if self.expedition() {
            return;
        }
        // Both taken, then asked: `||` would short-circuit past the second
        // one and leave a warning standing about a deck that no longer has
        // the mark it is about.
        let marked = !std::mem::take(&mut self.commanders).is_empty();
        let stale = self.stale_commander.take().is_some();
        if marked || stale {
            self.touch();
        }
    }

    // -------------------------------------------------- between the zones

    /// A move uses a copy already owned. Check the destination before taking
    /// anything out of the source, including its limit on distinct printings.
    #[must_use]
    pub fn can_move_entry(&self, at: usize, from: Zone, to: Zone) -> bool {
        self.moving_copy(at, from, to).is_some()
    }

    fn moving_copy(&self, at: usize, from: Zone, to: Zone) -> Option<(usize, PrintChoice)> {
        let entry = self.entries(from).get(at)?;
        let slot = entry.slot;
        if from == to
            || self.fixed_commander(slot)
            || !self.limited_room(to)
            || !self.room_in_zone(slot, to)
        {
            return None;
        }
        Some((slot, self.accepted_print(slot, to, entry.print.clone())?))
    }

    /// Moves one copy of an entry to the other zone, printing and all.
    ///
    /// Not remove-then-add at the call site, because that would drop the
    /// chosen printing: a foil moved to the sideboard has to arrive as the
    /// same piece of cardboard it left as.
    pub fn move_entry(&mut self, at: usize, from: Zone, to: Zone) -> bool {
        let Some((slot, print)) = self.moving_copy(at, from, to) else {
            return false;
        };
        if !self.remove_at(at, from) {
            return false;
        }
        self.put_copy(slot, to, print);
        true
    }

    // ---------------------------------------------------------- the wire

    /// One zone as the `"N Card Name"` rows the gateway stores.
    ///
    /// Always the English name: a deck saved by a player reading German has to
    /// be the same deck when the gateway resolves it against the registry.
    /// The deck as rows, in the form `docs/play/deck-format.md` specifies.
    ///
    /// This is the stored form *and* the exported form: what comes out here
    /// is what a player can paste into a text file, and what
    /// `baylee_core::deckrow::parse` reads back is this deck. A printing the
    /// player chose travels with the row.
    #[must_use]
    pub fn rows(&self, zone: Zone) -> Vec<String> {
        self.entries(zone)
            .iter()
            .filter_map(|entry| {
                let card = self.pool.get(entry.slot)?;
                Some(
                    Row {
                        count: u32::from(entry.count),
                        name: card.english_name.clone(),
                        print: entry.print.clone(),
                        note: entry.note.clone(),
                    }
                    .to_string(),
                )
            })
            .collect()
    }

    /// The request that saves this deck, or `None` when it would be refused.
    #[must_use]
    pub fn save(&self) -> Option<LobbyRequest> {
        if self.limited.is_some() || !self.saveable() {
            return None;
        }
        Some(LobbyRequest::SaveDeck {
            deck_id: self.editing.clone(),
            name: self.name.text().trim().to_string(),
            cards: self.rows(Zone::Main),
            sideboard: self.rows(Zone::Side),
            commanders: self.commander_names(),
            format: Some(self.format().to_string()),
        })
    }

    /// Marks the deck as saved.
    pub fn saved(&mut self, deck_id: Option<&str>) {
        if self.adventure() && deck_id.is_some() {
            return;
        }
        self.dirty = false;
        self.changes = 0;
        self.naming = false;
        // A new deck becomes the deck being edited the moment it has an id.
        // Without this the next save would post it a second time, and the
        // player would find two decks where they saved one.
        if let Some(id) = deck_id {
            self.editing = Some(id.to_string());
        }
    }

    /// The player threw away what no save has: whatever closes the builder
    /// now has nothing to save.
    pub fn discard_edits(&mut self) {
        self.dirty = false;
        self.changes = 0;
        self.naming = false;
    }

    /// An auto-save of `sent` landed. The deck is saved only if it still
    /// holds what was sent: an edit made under the save is not, and the
    /// change count cannot tell, since a run of letters is one change.
    /// `archived`: the gateway kept the state the save replaced.
    pub fn mark_auto_saved(&mut self, sent: &Draft, deck_id: Option<&str>, archived: bool) {
        if self.adventure() {
            return;
        }
        if let Some(id) = deck_id {
            self.editing = Some(id.to_string());
        }
        self.in_place |= archived || deck_id.is_some();
        let held = Draft {
            editing: sent.editing.clone(),
            ..self.draft()
        };
        if held == *sent {
            self.dirty = false;
            self.changes = 0;
            self.naming = false;
        }
    }

    /// Which opening of a deck this is: a new number each time the builder
    /// starts a deck or loads one. A save belongs to the visit it was made
    /// in, and its answer to nothing opened since.
    #[must_use]
    pub const fn visit(&self) -> u64 {
        self.visit
    }

    /// Whether a save may update the deck where it stands: it was created in
    /// this visit, or the state it held before this visit is already kept in
    /// its history. Until then every save asks to keep what it replaces.
    #[must_use]
    pub const fn saves_in_place(&self) -> bool {
        self.in_place
    }
}

/// A printing choice as something sortable.
///
/// `PrintChoice` is a bag of options with no natural order; a deck list needs
/// one, or two saves of the same deck would differ only in row order.
fn print_key(print: &PrintChoice) -> (String, String, String, u8) {
    (
        print.set.clone().unwrap_or_default(),
        print.collector_number.clone().unwrap_or_default(),
        print.lang.clone().unwrap_or_default(),
        match print.finish.unwrap_or_default() {
            Finish::Normal => 0,
            Finish::Foil => 1,
            Finish::Etched => 2,
            Finish::Holographic => 3,
            Finish::Glitter => 4,
            Finish::Galaxy => 5,
        },
    )
}

/// Returns the verified Scryfall reference rarity for a pool card when `card`
/// matches this build's own entry by `oracle_id` or printed name.
fn reference_pool_rarity(card: &PoolCard) -> Option<baylee_cardtext::Rarity> {
    let idx = baylee_core::ids::CardIndex::new(card.index);
    if let Some(def) = baylee_cards::known(idx)
        && ((!card.oracle_id.is_empty() && card.oracle_id == def.oracle_id)
            || (!card.english_name.is_empty() && card.english_name == def.name())
            || (!card.name.is_empty() && card.name == def.name()))
        && let Some(r) = baylee_cards::sides::rarity(idx)
    {
        return Some(r);
    }
    if !card.english_name.is_empty()
        && let Some(by_name_idx) = baylee_cards::decks::known_by_name(&card.english_name)
        && let Some(r) = baylee_cards::sides::rarity(by_name_idx)
    {
        return Some(r);
    }
    if !card.name.is_empty()
        && let Some(by_name_idx) = baylee_cards::decks::known_by_name(&card.name)
        && let Some(r) = baylee_cards::sides::rarity(by_name_idx)
    {
        return Some(r);
    }
    None
}

/// Deterministic fallback rarity when the card isn't in the compiled pool
/// (e.g. a minimal test pool card): basic lands are `Common`, Planeswalkers are `Mythic`,
/// Legendary cards are `Rare`, higher CMC cards are `Uncommon` / `Rare`, otherwise `Common`.
fn fallback_card_rarity(card: &PoolCard) -> baylee_cardtext::Rarity {
    if let Some(r) = reference_pool_rarity(card) {
        return r;
    }
    if card.type_line.contains("Basic") {
        baylee_cardtext::Rarity::Common
    } else if card.type_line.contains("Planeswalker") {
        baylee_cardtext::Rarity::Mythic
    } else if card.type_line.contains("Legendary") || card.commander || card.cmc >= 6 {
        baylee_cardtext::Rarity::Rare
    } else if card.cmc >= 4 {
        baylee_cardtext::Rarity::Uncommon
    } else {
        baylee_cardtext::Rarity::Common
    }
}

/// WUBRG + Multicolour + Colourless sort bucket.
fn colour_sort_rank(identity: &str) -> u8 {
    match identity {
        "W" => 0,
        "U" => 1,
        "B" => 2,
        "R" => 3,
        "G" => 4,
        "" => 6,
        _ => 5,
    }
}

/// Parses `stats` (`"power/toughness"` or loyalty) into a sortable `(power, toughness)` integer pair.
fn power_sort_key(card: &PoolCard) -> (i32, i32) {
    let parse_stat = |s: &str| -> i32 {
        let s = s.trim();
        if s == "*" {
            0
        } else {
            s.parse::<i32>().unwrap_or(0)
        }
    };
    let Some(stats) = card.stats.as_deref() else {
        return (-100, -100);
    };
    if let Some((p, t)) = stats.split_once('/') {
        (parse_stat(p), parse_stat(t))
    } else {
        (parse_stat(stats), 0)
    }
}
