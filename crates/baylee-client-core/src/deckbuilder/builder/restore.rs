//! Restore the rows of stored decks and their format variants.
use super::{BuildField, DeckBuilder, Entry, Held, Named, PrintChoice, Zone};
use crate::prefs::DeckFormatVariant;

/// A row's printing choice without the printing a flavor name was read off.
///
/// A row that named its card by a flavor name names that card and nothing
/// of the print: the set, number and id it gave are the flavor printing's,
/// a Universes Beyond or Secret Lair print whose picture the builder does
/// not show, so the row takes the pool's own printing. Its language, finish
/// and choices stay, as a player's wishes about the copy.
pub(in crate::deckbuilder) fn without_flavor_printing(print: PrintChoice) -> PrintChoice {
    PrintChoice {
        set: None,
        collector_number: None,
        scryfall_id: None,
        ..print
    }
}

impl DeckBuilder {
    /// The picker and a late pool reply must never target the previous rows.
    fn reset_rows(&mut self) {
        self.main.clear();
        self.side.clear();
        self.commanders.clear();
        self.pending_commander.clear();
        self.stale_commander = None;
        self.pending.clear();
        self.missing.clear();
        self.last_added.clear();
        if self.picker.is_some() {
            self.close_picker();
        }
    }

    /// Empties both lists, keeping the name and the deck being edited.
    pub fn clear_deck(&mut self) {
        self.reset_rows();
        self.touch();
    }

    /// Starts a new, empty deck.
    pub fn start_new(&mut self) {
        if self.adventure() {
            return;
        }
        self.reset_rows();
        self.name.clear();
        self.editing = None;
        self.in_place = true;
        self.visit = self.visit.wrapping_add(1);
        self.zone = Zone::Main;
        self.dirty = false;
        self.changes = 0;
        self.naming = false;
        self.format.clear();
        self.recheck();
        // A nameless deck cannot be saved, so that is where the caret starts.
        self.focus_on(BuildField::Name);
    }

    /// Loads a stored deck for editing.
    ///
    /// The rows are card *names*; resolving them takes the pool, and the pool
    /// may not have arrived yet — the two requests race. So a row that cannot
    /// be resolved is held, not dropped, and [`DeckBuilder::set_pool`] tries
    /// again. What is still unresolved once the pool is here is genuinely
    /// missing, and [`DeckBuilder::problems`] refuses to save over it: losing
    /// a card silently is the one outcome a deck builder must not have.
    pub fn load(
        &mut self,
        id: &str,
        name: &str,
        cards: &[String],
        sideboard: &[String],
        commanders: &[String],
    ) {
        if self.adventure() {
            return;
        }
        self.start_new();
        self.in_place = false;
        self.editing = Some(id.to_string());
        self.name = crate::textbuf::TextBuffer::new(name);
        self.restore_rows(cards, sideboard, commanders);
        self.recheck();
        // This one already has a name; what is wanted is the next card.
        self.focus_on(BuildField::Search);
    }

    /// Replaces the working rows as one edit, preserving the deck ID and name.
    /// Keep a loaded list only when the variant actually calls for it.
    pub fn apply_variant(&mut self, variant: &DeckFormatVariant) {
        if self.adventure() {
            return;
        }
        self.reset_rows();
        if self.list.as_ref().map(|list| &list.id) != variant.banlist_id.as_ref() {
            self.list = None;
        }
        self.restore_rows(&variant.cards, &variant.sideboard, &variant.commanders);
        self.format.clone_from(&variant.format);
        self.touch();
    }

    fn restore_rows(&mut self, cards: &[String], sideboard: &[String], commanders: &[String]) {
        // A commander is a name too, and races the pool the same way its
        // rows do.
        self.pending_commander = commanders.to_vec();
        for (rows, zone) in [(cards, Zone::Main), (sideboard, Zone::Side)] {
            for row in rows {
                match baylee_core::deckrow::parse(row) {
                    // The printing travels with the row: a deck reopened and
                    // saved again has to come back out the way it went in, or
                    // editing one line would quietly strip every other line's
                    // foils.
                    Ok(parsed) => self.hold_rows([parsed], zone),
                    // A malformed row will never resolve, whatever the pool
                    // holds, so it is missing right away.
                    Err(_) => self.missing.push(row.clone()),
                }
            }
        }
        self.resolve_rows();
    }

    /// Turns held rows into deck entries, as far as the pool allows, and
    /// asks the deck's standing again.
    pub(in crate::deckbuilder) fn resolve_pending(&mut self) {
        self.resolve_rows();
        self.recheck();
    }

    fn resolve_rows(&mut self) {
        let pair = self.commanders.len() + self.pending_commander.len() == 2;
        for name in std::mem::take(&mut self.pending_commander) {
            let Some(slot) = self.slot_of(&name) else {
                // No pool yet, or no such card: keep holding the name.
                self.pending_commander.push(name);
                continue;
            };
            // A Background can be one of two stored commanders in either
            // position. The format check validates the combination.
            if self.pool[slot].commander || (pair && !self.pool[slot].partners.is_empty()) {
                // Pushed rather than `set_commander`ed: a stored deck's
                // leaders are already in its rows, and re-adding them here
                // would put a second copy of each in the library. The pair's
                // legality is the check's to tell; a deck that is already
                // stored is not the place to start arguing about it, or
                // reopening one would silently drop a commander.
                if !self.commanders.contains(&slot) {
                    self.commanders.push(slot);
                }
            } else {
                self.stale_commander = Some(name);
            }
        }
        if !self.pending.is_empty() {
            let held = std::mem::take(&mut self.pending);
            for Held {
                count,
                name,
                zone,
                mut print,
                note,
            } in held
            {
                let named = self.named(&name);
                if let Named::Flavor(_) = named {
                    print = without_flavor_printing(print);
                }
                match named.slot() {
                    Some(slot) => {
                        let entries = match zone {
                            Zone::Main => &mut self.main,
                            Zone::Side => &mut self.side,
                        };
                        // Rows merge only when they name the same printing; two
                        // that do not are two lines in the list they came from.
                        match entries
                            .iter_mut()
                            .find(|e| e.slot == slot && e.print == print)
                        {
                            Some(entry) => entry.count = entry.count.saturating_add(count),
                            None => entries.push(Entry {
                                slot,
                                count,
                                print,
                                note,
                            }),
                        }
                    }
                    None if self.loaded() => self.missing.push(name),
                    // No pool yet: keep holding it.
                    None => self.pending.push(Held {
                        count,
                        name,
                        zone,
                        print,
                        note,
                    }),
                }
            }
        }
        // Repair stored or built-in decks that recorded their commander in
        // `commanders` without duplicating it in `cards`: the builder seats
        // the commander among the rows of `Zone::Main` so its printing can be
        // chosen and the 100-card total is accurate.
        if self.pending.is_empty() && self.loaded() {
            for &slot in &self.commanders {
                if self.main.iter().all(|e| e.slot != slot)
                    && self.side.iter().all(|e| e.slot != slot)
                {
                    self.main.push(Entry {
                        slot,
                        count: 1,
                        print: PrintChoice::default(),
                        note: None,
                    });
                }
            }
        }
        self.sort_zone(Zone::Main);
        self.sort_zone(Zone::Side);
    }
}
