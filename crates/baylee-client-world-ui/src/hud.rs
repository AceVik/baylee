//! Small edge docks leave the centre of the field clear for picking.
//! The journal, pack, party and conversation share one scrollable sheet.
mod encounters;
mod party;
mod trade;

use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, tokens};
use baylee_world_protocol::{Command as Intent, NpcRole, PARTY_LIMIT, Snapshot, Zone};
use bevy::prelude::*;

use crate::{
    input::{Action, Panel, button},
    projection::{Goal, Prompt, npc, travel, words, zone_name},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(crate) fn hud(
        &mut self,
        view: &Snapshot,
        panel: Panel,
        dialogue: Option<u16>,
        prompt: Option<Prompt>,
    ) {
        self.location(view);
        if view.paused || view.battling {
            let status = if view.paused {
                Phrase::WorldPaused
            } else {
                Phrase::WorldBusy
            };
            let dock = self.dock(
                self.root,
                Node {
                    width: self.kit.m.px(460.),
                    max_width: Val::Percent(70.),
                    ..default()
                },
            );
            self.icon(dock, glyph::HOURGLASS, self.kit.m.text, tokens::GOLD);
            let text = self.column(dock, 0.);
            self.body(text, self.tr(status));
        } else if let Some(target) = view.proposal {
            self.ready(view, target);
        } else if let Some(speaker) = dialogue.and_then(|id| npc(view, id)) {
            self.conversation(view, speaker);
        } else {
            match panel {
                Panel::Journal => self.journal(view),
                Panel::Inventory => self.inventory(view),
                Panel::Party => self.party(view),
                Panel::Barter(with) => self.barter(view, with),
                Panel::None => {
                    self.tracker(view);
                    self.shortcuts(view);
                    if let Some(offer) = view.trade {
                        let pane = self.pending_pane();
                        self.trade_offer(pane, view, offer);
                    } else if let Some(leader) = &view.invitation {
                        let pane = self.pending_pane();
                        self.answer_invitation(pane, leader);
                    }
                    self.interact(view, prompt);
                }
            }
        }
    }

    fn location(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        let dock = self.dock(
            self.root,
            Node {
                top: m.px(16.),
                left: m.px(20.),
                ..default()
            },
        );
        let row = self.row(dock, 10.);
        let (icon, ink) = match view.me.zone {
            Zone::Town => (glyph::SUN, tokens::GOLD),
            Zone::Forest => (glyph::MOON, tokens::ACCENT),
        };
        self.icon(row, icon, m.head, ink);
        self.title(row, self.tr(zone_name(view.me.zone)));
        self.icon(row, glyph::COINS, m.text, tokens::GOLD);
        self.bold(row, &view.me.gold.to_string(), tokens::GOLD);
    }

    fn shortcuts(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        let dock = self.dock(
            self.root,
            Node {
                right: m.px(20.),
                bottom: m.px(18.),
                ..default()
            },
        );
        self.compact(
            dock,
            glyph::ZONES,
            self.tr(Phrase::WorldBag),
            button("inventory", Action::Open(Panel::Inventory)),
        );
        let party = self.tr(Phrase::WorldParty);
        let count = view.party.len();
        let label = if count == 0 {
            party.to_owned()
        } else {
            format!("{party}  {count}/{PARTY_LIMIT}")
        };
        self.compact(
            dock,
            glyph::FRIENDS,
            &label,
            button("party", Action::Open(Panel::Party)),
        );
    }

    fn tracker(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        let dock = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                left: m.px(20.),
                bottom: m.px(18.),
                width: m.px(356.),
                max_width: Val::Percent(32.),
                padding: UiRect::axes(m.px(12.), m.px(6.)),
                align_items: AlignItems::Center,
                column_gap: m.px(10.),
                ..default()
            },
        );
        let text = self.column(dock, 2.);
        let title = view.quest.as_ref().map_or_else(
            || self.tr(Phrase::WorldComplete),
            |quest| words(&quest.title, self.lang()),
        );
        self.bold(text, title, tokens::GOLD);
        self.compact(
            dock,
            glyph::LOG,
            self.tr(Phrase::WorldQuest),
            button("journal", Action::Open(Panel::Journal)),
        );
        if let Some(quest) = &view.quest {
            let goal = Goal::for_quest(view, quest);
            self.note(text, &goal.instruction(view, self.lang()), tokens::INK);
        }
    }

    fn interact(&mut self, view: &Snapshot, prompt: Option<Prompt>) {
        let m = self.kit.m;
        let (icon, text, intent) = match prompt {
            Some(Prompt::Talk(id)) => {
                let Some(target) = npc(view, id) else { return };
                let icon = if target.role == NpcRole::Enemy {
                    glyph::SKULL
                } else {
                    glyph::CHAT
                };
                let title =
                    Phrase::WorldSpeak.fill(self.lang(), &[words(&target.name, self.lang())]);
                (icon, title, Intent::Talk(id))
            }
            Some(Prompt::Travel) => (glyph::COMPASS, travel(view, self.lang()), Intent::Travel),
            None => {
                if view.me.completed.is_empty()
                    && view.me.active.is_none()
                    && view.me.zone == Zone::Town
                {
                    let hint = self.dock(
                        self.root,
                        Node {
                            bottom: m.px(24.),
                            width: m.px(350.),
                            max_width: Val::Percent(28.),
                            ..default()
                        },
                    );
                    self.icon(hint, glyph::HAND, m.small, tokens::ACCENT);
                    let text = self.column(hint, 0.);
                    self.note(text, self.tr(Phrase::WorldWalk), tokens::INK);
                }
                return;
            }
        };
        let dock = self.dock(
            self.root,
            Node {
                bottom: m.px(18.),
                ..default()
            },
        );
        self.compact(dock, icon, &text, button("interact", Action::Send(intent)));
    }

    fn detail(&mut self, icon: char, title: &str) -> Entity {
        let pane = self.sheet(false);
        self.headline(pane, icon, title);
        let body = self.scroller(pane);
        self.rule(pane);
        self.compact(
            pane,
            glyph::CLOSE,
            self.tr(Phrase::ShellClose),
            button("close", Action::Close),
        );
        body
    }

    fn journal(&mut self, view: &Snapshot) {
        let body = self.detail(glyph::LOG, self.tr(Phrase::WorldQuest));
        if let Some(quest) = &view.quest {
            self.title(body, words(&quest.title, self.lang()));
            self.body(body, words(&quest.description, self.lang()));
            let goal = Goal::for_quest(view, quest);
            self.bold(body, &goal.instruction(view, self.lang()), tokens::ACCENT);
            if goal == Goal::Win && view.me.zone == Zone::Town {
                self.note(body, &travel(view, self.lang()), tokens::INK);
            }
            self.rewards(body, view, quest);
        } else {
            self.bold(body, self.tr(Phrase::WorldComplete), tokens::GAIN);
        }
    }
}
