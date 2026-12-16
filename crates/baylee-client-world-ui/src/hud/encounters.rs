//! Dialogue, quest actions, merchant stock and the confirmed loadout.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, tokens};
use baylee_world_protocol::{
    Command as Intent, Npc, NpcRole, Quest, Snapshot,
    rpg::{MAX_XP, quest_xp},
};
use bevy::prelude::*;

use crate::{
    creator::starter,
    input::{Action, button},
    projection::{Goal, words},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn rewards(&mut self, parent: Entity, view: &Snapshot, quest: &Quest) {
        let row = self.row(parent, 8.);
        self.icon(row, glyph::COINS, self.kit.m.text, tokens::GOLD);
        let gold = self.column(row, 0.);
        self.bold(
            gold,
            &format!(
                "+{} {}",
                view.me.quest_gold(quest.gold),
                self.tr(Phrase::EchoesGold)
            ),
            tokens::GOLD,
        );
        let xp = view
            .me
            .boosted_xp(quest_xp())
            .min(MAX_XP.saturating_sub(view.me.rpg.xp));
        if xp > 0 {
            let reward = Phrase::WorldRpgXpReward.fill(self.lang(), &[&xp.to_string()]);
            self.badge(row, &reward, tokens::GAIN);
        }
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
        let body = if speaker.offers.is_empty() {
            self.detail(icon, words(&speaker.name, self.lang()))
        } else {
            self.merchant(view, speaker)
        };
        let speech = self.speaker_text(body, speaker.id);
        let line = self.greeting.unwrap_or(&speaker.dialogue);
        self.body(speech, words(line, self.lang()));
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
            let follow_up = self.follow_up == Some(quest.id);
            if request.is_some() || speaker.id == quest.from || speaker.id == quest.to || follow_up
            {
                self.rule(body);
                let title = words(&quest.title, self.lang());
                if follow_up {
                    self.bold(body, title, tokens::GOLD);
                } else {
                    self.bold(body, self.tr(Phrase::WorldQuest), tokens::GOLD);
                    let m = self.kit.m;
                    let row = self.node(
                        body,
                        Node {
                            min_height: Val::Px(m.hit),
                            padding: UiRect::axes(m.px(12.), m.px(9.)),
                            column_gap: m.px(10.),
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(m.px(13.)),
                            flex_shrink: 0.,
                            ..default()
                        },
                    );
                    let fill = tokens::GOLD.with_alpha(0.08);
                    self.cmd.entity(row).insert((
                        button("quest-detail", Action::QuestDetail(quest.id)),
                        baylee_client_kit::Role::Button,
                        Pickable::default(),
                        AccessibleLabel::new(title.to_owned()),
                        BackgroundColor(fill),
                        baylee_client_kit::feel::Feel::tinting_to(
                            fill,
                            tokens::GOLD.with_alpha(0.16),
                        ),
                    ));
                    self.icon(
                        row,
                        if matches!(goal, Goal::Complete(_)) {
                            glyph::CHECK
                        } else {
                            glyph::LOG
                        },
                        m.text,
                        tokens::GOLD,
                    );
                    let name = self.column(row, 0.);
                    self.bold(name, title, tokens::INK);
                    let expanded = self.quest_detail.is_some_and(|(_, id)| id == quest.id);
                    self.icon(
                        row,
                        if expanded {
                            glyph::CHEVRON_UP
                        } else {
                            glyph::CHEVRON_DOWN
                        },
                        m.small,
                        tokens::SILVER,
                    );
                }
                if follow_up || self.quest_detail.is_some_and(|(_, id)| id == quest.id) {
                    self.body(body, words(&quest.description, self.lang()));
                    if let Some((label, intent)) = request {
                        self.rewards(body, view, quest);
                        self.submit(body, self.tr(label), button("quests", Action::Send(intent)));
                    } else {
                        self.body(body, &goal.instruction(view, self.lang()));
                    }
                }
            }
        }
        if speaker.role == NpcRole::Enemy {
            self.rule(body);
            self.loadout(body, view);
            if !view.party.is_empty() {
                self.note(body, self.tr(Phrase::WorldGather), tokens::INK);
            }
            self.submit(
                body,
                self.tr(Phrase::WorldEncounter),
                button("interact", Action::Send(Intent::Challenge(speaker.id))),
            );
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
                view.me.current_life()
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
