//! Dialogue, quest actions, merchant stock and the confirmed loadout.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_world_protocol::{
    Command as Intent, Npc, NpcRole, Quest, Snapshot,
    rpg::{MAX_XP, quest_xp},
};
use bevy::{
    prelude::*,
    ui::{ColorStop, LinearGradient},
};

use crate::{
    creator::starter,
    input::{Action, button},
    projection::{Goal, words, zone_name},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    /// Keep the live portrait beside the speaker's words. While the camera
    /// warms up, `speaker_text` gives the same space to the greeting alone.
    fn greeting_band(&mut self, parent: Entity, view: &Snapshot, speaker: &Npc) {
        let m = self.kit.m;
        let (role, ink) = match speaker.role {
            NpcRole::Merchant => (Phrase::WorldMapMerchant, tokens::GOLD),
            NpcRole::Enemy => (Phrase::WorldMapEnemy, tokens::DANGER),
            NpcRole::Warden => (Phrase::WorldMapLocal, tokens::ACCENT),
            NpcRole::Guide | NpcRole::Villager => (Phrase::WorldMapLocal, tokens::GOLD),
        };
        let band = self.node(
            parent,
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                row_gap: m.px(8.),
                padding: UiRect::all(m.px(10.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(16.)),
                ..default()
            },
        );
        self.cmd.entity(band).insert((
            BorderColor::all(ink.with_alpha(0.23)),
            BackgroundGradient::from(LinearGradient::to_right(vec![
                ColorStop::percent(ink.with_alpha(0.19), 0.),
                ColorStop::percent(tokens::OPAQUE.with_alpha(0.48), 47.),
                ColorStop::percent(tokens::OPAQUE.with_alpha(0.20), 100.),
            ])),
        ));
        let speech = self.speaker_text(band, speaker.id);
        let context = self.row(speech, 6.);
        self.icon(context, glyph::COMPASS, m.small, ink);
        let place = self.column(context, 0.);
        self.note(
            place,
            &format!("{}  ·  {}", self.tr(role), self.tr(zone_name(view.me.zone))),
            ink,
        );
        let line = self.greeting.unwrap_or(&speaker.dialogue);
        self.body(speech, words(line, self.lang()));
    }

    pub(super) fn rewards(&mut self, parent: Entity, view: &Snapshot, quest: &Quest) {
        let m = self.kit.m;
        let row = self.node(
            parent,
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: m.px(18.),
                row_gap: m.px(6.),
                padding: UiRect::axes(m.px(12.), m.px(9.)),
                border_radius: BorderRadius::all(m.px(10.)),
                align_items: AlignItems::Center,
                flex_shrink: 0.,
                ..default()
            },
        );
        self.cmd
            .entity(row)
            .insert(BackgroundColor(tokens::OPAQUE.with_alpha(0.52)));
        let gold = self.row(row, 6.);
        self.icon(gold, glyph::COINS, m.text, tokens::GOLD);
        self.badge(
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
            let experience = self.row(row, 6.);
            self.icon(experience, glyph::MEDAL, m.text, tokens::GAIN);
            self.badge(experience, &reward, tokens::GAIN);
        }
        if quest.card {
            let card = self.row(row, 6.);
            self.icon(card, glyph::LIBRARY, m.text, tokens::ACCENT);
            self.badge(card, starter(view.me.starter).reward, tokens::INK);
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
        self.greeting_band(body, view, speaker);
        if let Some(quest) = &view.quest {
            self.quest_offer(body, view, speaker, quest);
        }
        if speaker.role == NpcRole::Enemy {
            self.rule(body);
            self.enemy_rewards(body, view, speaker.id, tokens::DANGER);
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

    fn quest_offer(&mut self, body: Entity, view: &Snapshot, speaker: &Npc, quest: &Quest) {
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
        if request.is_none() && speaker.id != quest.from && speaker.id != quest.to && !follow_up {
            return;
        }
        let title = words(&quest.title, self.lang());
        let expanded = follow_up || self.quest_detail.is_some_and(|(_, id)| id == quest.id);
        self.section(body, self.tr(Phrase::WorldQuest), "");
        if follow_up {
            self.title(body, title);
        } else {
            let m = self.kit.m;
            let complete = matches!(goal, Goal::Complete(id) if id == speaker.id);
            let ink = if complete { tokens::GAIN } else { tokens::GOLD };
            let row = self.node(
                body,
                Node {
                    min_height: Val::Px(m.hit),
                    padding: UiRect::axes(m.px(12.), m.px(9.)),
                    column_gap: m.px(10.),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(m.px(13.)),
                    flex_shrink: 0.,
                    ..default()
                },
            );
            let fill = ink.with_alpha(if expanded { 0.14 } else { 0.07 });
            self.cmd.entity(row).insert((
                button("quest-detail", Action::QuestDetail(quest.id)),
                baylee_client_kit::Role::Button,
                Pickable::default(),
                AccessibleLabel::new(title.to_owned()),
                BackgroundColor(fill),
                BorderColor::all(ink.with_alpha(if expanded { 0.45 } else { 0.20 })),
                baylee_client_kit::feel::Feel::tinting_to(fill, ink.with_alpha(0.22)),
            ));
            self.icon(
                row,
                if complete { glyph::CHECK } else { glyph::LOG },
                m.text,
                ink,
            );
            let name = self.column(row, 0.);
            self.bold(name, title, tokens::INK);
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
        if expanded {
            self.body(body, words(&quest.description, self.lang()));
            if let Some((label, intent)) = request {
                self.rewards(body, view, quest);
                self.submit(body, self.tr(label), button("quests", Action::Send(intent)));
            } else {
                let objective = self.row(body, 8.);
                self.icon(objective, glyph::COMPASS, self.kit.m.text, tokens::GOLD);
                let instruction = self.column(objective, 0.);
                self.bold(
                    instruction,
                    &goal.instruction(view, self.lang()),
                    tokens::GOLD,
                );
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
