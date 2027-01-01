use super::{Card, DeckBuilder, Entry, Zone};
use baylee_core::preset::Finish;

/// A single operation on all selected printings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Batch {
    /// Put every selected copy into this list.
    Move(Zone),
    /// Take all selected copies out.
    Remove,
    /// Set the same treatment on the selected rows.
    Finish(Finish),
}

impl DeckBuilder {
    /// Stage both lists before writing either. A failed transfer leaves even
    /// the row notes, commander roles and the change counter untouched.
    pub fn batch(&mut self, cards: &[Card], edit: Batch) -> bool {
        if self.limited().is_some() || cards.is_empty() {
            return false;
        }
        let mut main = self.main.clone();
        let mut side = self.side.clone();
        let mut commanders = self.commanders.clone();
        for (i, &card) in cards.iter().enumerate() {
            if cards[..i].contains(&card) {
                continue;
            }
            let Some(entry) = card.entry(self) else {
                return false;
            };
            let (src, dst) = if card.zone == Zone::Main {
                (&mut main, &mut side)
            } else {
                (&mut side, &mut main)
            };
            let mut row = entry.clone();
            row.count = card.copies(self);
            match edit {
                Batch::Move(to) if to == card.zone => continue,
                Batch::Move(to) => {
                    if !self.can_move_entry(card.row, card.zone, to) {
                        return false;
                    }
                    if !merge(dst, row.clone()) {
                        return false;
                    }
                    let copies = dst
                        .iter()
                        .filter(|e| e.slot == card.slot)
                        .map(|e| usize::from(e.count))
                        .sum();
                    if !self.within_copy_limit(card.slot, copies) {
                        return false;
                    }
                }
                Batch::Finish(finish) => {
                    if entry.print.finish_or_default() == finish {
                        continue;
                    }
                    let face = &self.pool[card.slot];
                    let id = row.print.scryfall_id.as_ref().unwrap_or(&face.scryfall_id);
                    if let Some(print) = self
                        .cached_printings(face.index)
                        .and_then(|all| all.iter().find(|p| p.scryfall_id == *id))
                        && !print.finishes.is_empty()
                        && !print.has(finish)
                    {
                        return false;
                    }
                    row.print.finish = (finish != Finish::Normal).then_some(finish);
                    if !merge(src, row.clone()) {
                        return false;
                    }
                }
                Batch::Remove => {}
            }
            if card.leader && !matches!(edit, Batch::Finish(_)) {
                commanders.retain(|c| *c != card.slot);
            }
            src[card.row].count -= row.count;
        }
        for rows in [&mut main, &mut side] {
            rows.retain(|r| r.count > 0);
            if rows.len() > super::super::MAX_DECK_LINES
                || rows.iter().map(|r| u32::from(r.count)).sum::<u32>()
                    > super::super::MAX_DECK_CARDS
            {
                return false;
            }
        }
        if let [slot] = commanders.as_slice()
            && !self.pool[*slot].commander
        {
            commanders.clear();
        }
        if self.main == main && self.side == side && self.commanders == commanders {
            return false;
        }
        self.main = main;
        self.side = side;
        self.commanders = commanders;
        self.sort_zone(Zone::Main);
        self.sort_zone(Zone::Side);
        self.touch();
        true
    }
}

fn merge(rows: &mut Vec<Entry>, entry: Entry) -> bool {
    if let Some(old) = rows
        .iter_mut()
        .find(|e| e.slot == entry.slot && e.print == entry.print)
    {
        if old.note != entry.note {
            return false;
        }
        old.count = old.count.saturating_add(entry.count);
    } else {
        rows.push(entry);
    }
    true
}
