//! Commander decks can grow per slot. Legacy slots keep the old dock,
//! focus cards and deck builder. Only the realm may replace a saved list.
#[cfg(test)]
mod tests;

use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{glyph, tokens};
use baylee_world_protocol::{
    Character, Command as Intent, Snapshot,
    decks::{self, expedition as ex},
};
use bevy::prelude::*;

use super::{Confirmation, Page, can_edit};
use crate::{
    input::{Action, Panel, button, choice},
    shell::Canvas,
};

pub(in crate::hud) fn size(me: &Character, slot: u8) -> Option<u8> {
    ex::size(me.decks.get(usize::from(slot))?)
}

pub(in crate::hud) fn summary(me: &Character, slot: u8, lang: Lang) -> Option<String> {
    let total = size(me, slot)?;
    let name = ex::CARDS.get(usize::from(ex::commander(slot)?))?;
    let count = Phrase::ExpeditionCards.fill(lang, &[&total.to_string()]);
    Some(format!("{name} · {count}"))
}

fn next_size(total: u8) -> Option<u8> {
    ex::SIZES.into_iter().find(|&n| n > total)
}

fn unlock(target: u8, lang: Lang) -> Option<String> {
    let level = ex::min_level(target)?;
    Some(Phrase::ExpeditionUnlock.fill(lang, &[&target.to_string(), &level.to_string()]))
}

pub(in crate::hud) fn hint(me: &Character, slot: u8, lang: Lang) -> Option<String> {
    let summary = summary(me, slot, lang)?;
    let role = Phrase::EchoesRunCommander.text(lang);
    let mut hint = format!("{role} · {summary}");
    if !decks::usable(me, slot) {
        hint.push('\n');
        hint.push_str(Phrase::ExpeditionConflict.text(lang));
        return Some(hint);
    }
    if let Some(target) = next_size(size(me, slot)?) {
        let next = if ex::max_size(me.level()) >= target {
            Phrase::ExpeditionExpand.fill(lang, &[&target.to_string()])
        } else {
            unlock(target, lang)?
        };
        hint.push('\n');
        hint.push_str(&next);
        hint.push_str(" · ");
        hint.push_str(Panel::Growth(Page::default()).shortcut());
    }
    Some(hint)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Expansion {
    slot: u8,
    from: u8,
    target: u8,
}

impl Expansion {
    fn preview(self, me: &Character) -> Option<ex::Counts> {
        if self.slot != me.starter || size(me, self.slot)? != self.from {
            return None;
        }
        ex::expand(me, self.slot, self.target)
    }

    fn open(self, page: Page) -> Action {
        Page {
            confirm: Some(Confirmation::Expand(self)),
            ..page
        }
        .open()
    }

    pub(super) fn accepts(self, view: &Snapshot, slot: u8, target: u8) -> bool {
        self.slot == slot
            && self.target == target
            && can_edit(view, slot)
            && self.preview(&view.me).is_some()
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn deck_limits(&mut self, parent: Entity, me: &Character, page: Page) {
        let slot = me.starter;
        let Some(from) = size(me, slot) else {
            return;
        };
        let permit = ex::Permit::for_hero(me);
        let used = ex::used(&me.decks[usize::from(slot)], slot);
        let limit = permit.budget(from);
        let copies =
            Phrase::ExpeditionCopies.fill(self.lang(), &[&used.to_string(), &limit.to_string()]);
        let row = self.row(parent, 8.);
        let details = self.column(row, 2.);
        self.note(details, &copies, tokens::INK);
        if permit.triples && from >= ex::SIZES[2] {
            self.note(details, self.tr(Phrase::ExpeditionThree), tokens::GAIN);
        }
        if let Some(target) = next_size(from) {
            let offer = Expansion { slot, from, target };
            if target > ex::max_size(me.level()) {
                if let Some(label) = unlock(target, self.lang()) {
                    self.note(details, &label, tokens::GOLD);
                }
            } else if offer.preview(me).is_some() {
                let label = Phrase::ExpeditionExpand.fill(self.lang(), &[&target.to_string()]);
                self.compact(
                    row,
                    glyph::PLUS,
                    &label,
                    button("expedition-expand", offer.open(page)),
                );
            } else {
                self.note(details, self.tr(Phrase::ExpeditionConflict), tokens::DANGER);
            }
        }
    }

    pub(super) fn copy_rules(&mut self, parent: Entity, me: &Character) {
        if size(me, me.starter).is_none() {
            return;
        }
        self.section(parent, self.tr(Phrase::EchoesRunCommander), "");
        self.note(parent, self.tr(Phrase::ExpeditionRules), tokens::SILVER);
        let echo = format!(
            "{} · {}",
            self.tr(Phrase::ExpeditionEcho),
            self.tr(Phrase::ExpeditionEchoHelp)
        );
        self.note(parent, &echo, tokens::INK);
        let gear = Phrase::ExpeditionGear.fill(
            self.lang(),
            &[self.tr(Phrase::WorldSunSeal), self.tr(Phrase::WorldEclipse)],
        );
        self.note(parent, &gear, tokens::SILVER);
        self.note(parent, self.tr(Phrase::ExpeditionTriple), tokens::SILVER);
    }

    pub(super) fn expansion_preview(
        &mut self,
        pane: Entity,
        me: &Character,
        page: Page,
        offer: Expansion,
    ) {
        let slot = offer.slot;
        let target = offer.target;
        let preview = offer.preview(me);
        let heading = Phrase::ExpeditionQuestion
            .fill(self.lang(), &[&(slot + 1).to_string(), &target.to_string()]);
        self.title(pane, &heading);
        if let Some(counts) = &preview {
            if let Some(summary) = summary(me, slot, self.lang()) {
                self.bold(pane, &summary, tokens::GOLD);
            }
            self.body(pane, self.tr(Phrase::ExpeditionKeep));
            let sizes = self.row(pane, 8.);
            for n in ex::SIZES {
                if n <= offer.from || n > ex::max_size(me.level()) {
                    continue;
                }
                if n == target {
                    self.badge(sizes, &n.to_string(), tokens::GAIN);
                    continue;
                }
                let choice_offer = Expansion { target: n, ..offer };
                if choice_offer.preview(me).is_some() {
                    self.compact(
                        sizes,
                        glyph::LIBRARY,
                        &n.to_string(),
                        choice("expedition-size", n, false, choice_offer.open(page)),
                    );
                }
            }
            self.section(
                pane,
                self.tr(Phrase::ExpeditionAdded),
                &format!("+{}", target - offer.from),
            );
            let cards = self.scroller(pane);
            let old = &me.decks[usize::from(slot)];
            for ((name, &after), &before) in ex::CARDS.iter().zip(counts).zip(old) {
                if after > before {
                    self.body(cards, &format!("+{}  {name}", after - before));
                }
            }
        } else {
            self.note(pane, self.tr(Phrase::EchoesUnavailable), tokens::DANGER);
        }
        let actions = self.row(pane, 8.);
        self.compact(
            actions,
            glyph::CLOSE,
            self.tr(Phrase::GrowthCancel),
            button("expedition-cancel", page.after_change().open()),
        );
        if preview.is_some() {
            let action = Action::Send(Intent::ExpandDeck { slot, size: target });
            self.compact(
                actions,
                glyph::CHECK,
                self.tr(Phrase::GrowthConfirm),
                button("expedition-confirm", action),
            );
        }
    }
}
