//! Dialogue, quest actions, merchant stock and the confirmed loadout.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, tokens,
};
use baylee_world_protocol::{
    BASE_LIFE, Command as Intent, Npc, NpcRole, Quest, Snapshot, bonus_life,
};
use bevy::prelude::*;

use crate::{
    creator::starter,
    input::{Action, button, choice},
    projection::{Goal, item_name, leader, words},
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
        let speech = self.speaker_text(body, speaker.id);
        if let Some(personal) = self.greeting {
            self.note(speech, words(personal, self.lang()), tokens::GOLD);
        }
        self.body(speech, words(&speaker.dialogue, self.lang()));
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

    fn stock(&mut self, parent: Entity, view: &Snapshot, speaker: &Npc) {
        if speaker.offers.is_empty() {
            return;
        }
        self.section(parent, self.tr(Phrase::WorldStock), "");
        for (index, offer) in (0u8..).zip(&speaker.offers) {
            if index > 0 {
                self.rule(parent);
            }
            let row = self.row(parent, 10.);
            self.item_art(row, offer.item, 64., true);
            let names = self.column(row, 2.);
            self.bold(names, self.tr(item_name(offer.item)), tokens::INK);
            self.note(names, &self.gear_detail(offer.item), tokens::MUTED);
            if let Some((comparison, ink)) = self.comparison(&view.me, offer.item) {
                self.note(names, &comparison, ink);
            }
            let price = format!("{} {}", offer.price, self.tr(Phrase::EchoesGold));
            self.icon(row, glyph::COINS, self.kit.m.small, tokens::GOLD);
            self.badge(row, &price, tokens::GOLD);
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
            let text = self.tr(Phrase::WorldBuy);
            let request = Intent::Buy {
                npc: speaker.id,
                item: offer.item,
            };
            let buy = controls::button_compact_squared(
                self.cmd,
                self.kit,
                Some(glyph::PLUS),
                text,
                Weight::Primary,
                live,
                choice("offers", index, false, Action::Send(request)),
            );
            self.cmd.entity(row).add_child(buy);
            if let Live::No(why) = live {
                self.note(names, why, tokens::GOLD);
            }
        }
    }

    pub(super) fn loadout(&mut self, parent: Entity, view: &Snapshot) {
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
}
