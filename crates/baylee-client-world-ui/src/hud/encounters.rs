//! Dialogue, quest actions, merchant stock and the confirmed loadout.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, tokens,
};
use baylee_world_protocol::{
    BASE_LIFE, Command as Intent, Item, Npc, NpcRole, Quest, Snapshot, bonus_life,
};
use bevy::prelude::*;

use crate::{
    creator::starter,
    input::{Action, button, choice},
    projection::{Goal, SLOTS, item_name, leader, words},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn rewards(&mut self, parent: Entity, view: &Snapshot, quest: &Quest) {
        let row = self.row(parent, 8.);
        self.icon(row, glyph::COINS, self.kit.m.text, tokens::GOLD);
        let gold = self.column(row, 0.);
        self.bold(
            gold,
            &format!("+{} {}", quest.gold, self.tr(Phrase::EchoesGold)),
            tokens::GOLD,
        );
        if quest.card {
            self.icon(row, glyph::LIBRARY, self.kit.m.text, tokens::ACCENT);
            self.badge(row, starter(view.me.starter).reward, tokens::INK);
        }
    }

    pub(super) fn conversation(&mut self, view: &Snapshot, speaker: &Npc) {
        let icon = match speaker.role {
            NpcRole::Merchant => glyph::COINS,
            NpcRole::Enemy => glyph::SKULL,
            NpcRole::Guide => glyph::SUN,
            NpcRole::Warden => glyph::SHIELD,
            NpcRole::Villager => glyph::CHAT,
        };
        let body = self.detail(icon, words(&speaker.name, self.lang()));
        self.body(body, words(&speaker.dialogue, self.lang()));
        if let Some(quest) = &view.quest {
            let goal = Goal::for_quest(view, quest);
            let request = match goal {
                Goal::Accept(id) if id == speaker.id => {
                    Some((Phrase::WorldAccept, Intent::Accept(quest.id)))
                }
                Goal::Complete(id) if id == speaker.id => {
                    Some((Phrase::WorldFinish, Intent::Complete(quest.id)))
                }
                _ => None,
            };
            if let Some((label, intent)) = request {
                self.rule(body);
                self.bold(body, words(&quest.title, self.lang()), tokens::GOLD);
                self.body(body, words(&quest.description, self.lang()));
                self.rewards(body, view, quest);
                self.submit(body, self.tr(label), button("quests", Action::Send(intent)));
            } else if speaker.id == quest.from || speaker.id == quest.to {
                self.rule(body);
                self.bold(body, words(&quest.title, self.lang()), tokens::GOLD);
                self.body(body, &goal.instruction(view, self.lang()));
            }
        }
        if speaker.role == NpcRole::Enemy {
            self.rule(body);
            self.loadout(body, view);
            if !view.party.is_empty() {
                self.note(body, self.tr(Phrase::WorldGather), tokens::INK);
            }
            if leader(view) {
                self.submit(
                    body,
                    self.tr(Phrase::WorldEncounter),
                    button("interact", Action::Send(Intent::Challenge(speaker.id))),
                );
            } else {
                self.note(body, self.tr(Phrase::WorldLead), tokens::GOLD);
            }
        }
        self.stock(body, view, speaker);
    }

    fn item(&mut self, parent: Entity, id: Item, caption: Phrase) -> Entity {
        let row = self.row(parent, 10.);
        let icon = match id {
            Item::Band => glyph::DIAMOND,
            Item::Charm => glyph::SUN,
            Item::Boots => glyph::AWAY,
        };
        self.icon(row, icon, self.kit.m.text, tokens::ACCENT);
        let names = self.column(row, 0.);
        self.bold(names, self.tr(item_name(id)), tokens::INK);
        self.note(names, self.tr(caption), tokens::MUTED);
        row
    }

    fn stock(&mut self, parent: Entity, view: &Snapshot, speaker: &Npc) {
        for (index, offer) in (0u8..).zip(&speaker.offers) {
            self.rule(parent);
            let row = self.item(parent, offer.item, Phrase::WorldBonus);
            if view.me.inventory.contains(&offer.item) {
                self.icon(row, glyph::CHECK, self.kit.m.text, tokens::GAIN);
                self.badge(row, self.tr(Phrase::WorldOwned), tokens::GAIN);
                continue;
            }
            let live = if view.me.gold >= u32::from(offer.price) {
                Live::Yes
            } else {
                Live::No(self.tr(Phrase::WorldInsufficient))
            };
            let text = format!("{}  ·  {}", self.tr(Phrase::WorldBuy), offer.price);
            let request = Intent::Buy {
                npc: speaker.id,
                item: offer.item,
            };
            let buy = controls::button_compact_squared(
                self.cmd,
                self.kit,
                Some(glyph::COINS),
                &text,
                Weight::Secondary,
                live,
                choice("offers", index, false, Action::Send(request)),
            );
            self.cmd.entity(row).add_child(buy);
            if let Live::No(why) = live {
                self.note(parent, why, tokens::GOLD);
            }
        }
    }

    fn loadout(&mut self, parent: Entity, view: &Snapshot) {
        let deck = starter(view.me.starter);
        let row = self.row(parent, 8.);
        self.icon(row, glyph::LIBRARY, self.kit.m.text, deck.color);
        let name = self.column(row, 0.);
        self.bold(name, self.tr(deck.title), deck.color);
        self.icon(row, glyph::HEART, self.kit.m.text, tokens::GAIN);
        self.badge(
            row,
            &format!(
                "{}  {}",
                self.tr(Phrase::CreateLife),
                BASE_LIFE + bonus_life(&view.me)
            ),
            tokens::INK,
        );
        if view.me.earned {
            let row = self.row(parent, 8.);
            self.icon(row, glyph::MEDAL, self.kit.m.text, tokens::GOLD);
            let reward = self.column(row, 0.);
            self.body(reward, deck.reward);
        }
    }

    pub(super) fn inventory(&mut self, view: &Snapshot) {
        let body = self.detail(glyph::ZONES, self.tr(Phrase::WorldBag));
        self.loadout(body, view);
        for (index, item) in (0u8..).zip(SLOTS) {
            self.rule(body);
            let owned = view.me.inventory.contains(&item);
            let caption = if owned {
                Phrase::WorldBonus
            } else {
                Phrase::WorldEmpty
            };
            let row = self.item(body, item, caption);
            if owned {
                let on = view.me.equipped.contains(&item);
                let (label, icon) = if on {
                    (Phrase::WorldUnequip, glyph::CHECK)
                } else {
                    (Phrase::WorldEquip, glyph::PLUS)
                };
                let intent = Intent::Equip {
                    item,
                    equipped: !on,
                };
                self.compact(
                    row,
                    icon,
                    self.tr(label),
                    choice("equipment", index, false, Action::Send(intent)),
                );
            }
        }
        self.rule(body);
        let row = self.row(body, 8.);
        self.icon(row, glyph::TROPHY, self.kit.m.text, tokens::GOLD);
        let count = self.column(row, 0.);
        self.body(
            count,
            &format!(
                "{}  {}",
                self.tr(Phrase::EchoesVictories),
                view.me.victories
            ),
        );
    }
}
