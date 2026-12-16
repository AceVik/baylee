//! Small edge docks leave the centre of the field clear for picking.
//! The journal, pack, party and conversation share one scrollable sheet.
mod decks;
mod encounters;
mod enemy;
pub(crate) mod growth;
pub(crate) mod guild;
pub(crate) mod inventory;
pub(crate) mod market;
pub(crate) mod party;
pub(crate) mod social;
pub(crate) mod trade;

use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, tokens,
};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Command as Intent, PARTY_LIMIT, Snapshot, Zone};
use bevy::prelude::*;

use crate::{
    input::{Action, Panel, button},
    projection::{Goal, Prompt, ancestry, npc, travel, words, zone_name},
    rpg::life_tenths,
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(crate) fn hud(
        &mut self,
        client: &WorldClient,
        view: &Snapshot,
        panel: Panel,
        dialogue: Option<u16>,
        prompt: Option<Prompt>,
        hover: Option<u16>,
    ) {
        if !matches!(
            panel,
            Panel::Map | Panel::Inventory | Panel::Market | Panel::Growth(_)
        ) && !inventory::shopping(view, dialogue)
        {
            let exploring = panel == Panel::None
                && dialogue.is_none()
                && !view.paused
                && !view.battling
                && !view.committed();
            let stack = self.location(view, exploring);
            self.party_frames(stack, view, dialogue.is_none());
            if !view.paused
                && !view.battling
                && let Some(target) = view.proposal
            {
                let beside_sheet = panel != Panel::None || dialogue.is_some();
                self.ready(view, target, beside_sheet.then_some(stack));
            }
            if exploring {
                self.tracker(stack, view);
                self.portal_shortcut(stack, view);
            }
        }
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
            return;
        }
        // The host and those who opted in only need the countdown.
        if view.committed() {
            return;
        }
        if let Some(speaker) = dialogue.and_then(|id| npc(view, id)) {
            self.conversation(view, speaker);
        } else {
            match panel {
                Panel::Journal => self.journal(view),
                Panel::Inventory => self.inventory(view),
                Panel::Growth(page) => self.growth(view, page),
                Panel::Market => self.market(view),
                Panel::Guild => self.guild(view),
                Panel::Party => self.party(view),
                Panel::Friends => self.friends(client),
                Panel::Player(id) => self.player(client, view, id),
                Panel::Barter(with) => self.barter(view, with),
                Panel::Map => self.map(view),
                Panel::None => {
                    self.shortcuts(view);
                    self.quick_decks(&view.me);
                    if view.proposal.is_none() {
                        self.field_corner(client, view);
                    }
                    self.interact(view, prompt);
                    if let Some(id) = hover {
                        self.enemy_card(view, id);
                    }
                }
            }
        }
    }

    fn field_corner(&mut self, client: &WorldClient, view: &Snapshot) {
        if let Some(challenger) = &client.duel_invitation {
            self.duel_invitation(challenger);
        } else if let Some(offer) = view.trade {
            let pane = self.pending_pane();
            self.trade_offer(pane, view, offer);
        } else if let Some(leader) = &view.invitation {
            let pane = self.pending_pane();
            self.answer_invitation(pane, leader, !view.party.is_empty());
        } else if let Some(invite) = self.guild_info.and_then(|state| state.invitation.as_ref()) {
            let pane = self.pending_pane();
            self.guild_invitation(pane, invite);
        } else {
            self.minimap(view);
        }
    }

    fn location(&mut self, view: &Snapshot, exploring: bool) -> Entity {
        let m = self.kit.m;
        let stack = self.node(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                top: m.px(16.),
                left: m.px(20.),
                width: m.px(376.),
                max_width: Val::Percent(32.),
                row_gap: m.px(10.),
                flex_direction: FlexDirection::Column,
                ..default()
            },
        );
        let dock = self.glass(
            stack,
            Node {
                padding: UiRect::axes(m.px(12.), m.px(8.)),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(3.),
                ..default()
            },
        );
        if exploring {
            self.cmd
                .entity(dock)
                .insert(button("character", Action::Open(Panel::Inventory)));
            let hint = format!(
                "{} · {}",
                self.tr(Phrase::WorldCharacter),
                Panel::Inventory.shortcut()
            );
            controls::attach_tooltip(self.cmd, dock, self.kit, &hint);
        }
        let profile = self.row(dock, 12.);
        self.portrait(profile, view.me.appearance.people, 62.);
        let name = self.column(profile, 2.);
        self.title(name, self.player_name(view));
        let row = self.row(name, 6.);
        let (icon, ink) = match view.me.zone {
            Zone::Town => (glyph::SUN, tokens::GOLD),
            Zone::Forest => (glyph::MOON, tokens::ACCENT),
            Zone::Dungeon => (glyph::SKULL, Color::srgb(0.54, 0.78, 1.)),
        };
        self.icon(row, icon, m.small, ink);
        let zone = self.column(row, 0.);
        self.note(zone, self.tr(zone_name(view.me.zone)), tokens::INK);
        let stats = self.node(
            profile,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: m.px(2.),
                ..default()
            },
        );
        let row = self.row(stats, 8.);
        self.icon(row, glyph::HEART, m.small, Color::srgb(0.96, 0.39, 0.31));
        let current = view.me.current_life().to_string();
        let max = view.me.max_life().to_string();
        let life = Phrase::WorldRpgLife.fill(self.lang(), &[&current, &max]);
        self.badge(row, &life, tokens::INK);
        let row = self.row(stats, 8.);
        self.icon(row, glyph::COINS, m.small, tokens::GOLD);
        self.bold(row, &view.me.gold.to_string(), tokens::GOLD);
        // Give the commander and card count the full width below the portrait.
        let deck = crate::creator::starter(view.me.starter);
        let row = self.row(dock, 6.);
        self.icon(row, glyph::LIBRARY, m.small, deck.color);
        let summary = self.column(row, 0.);
        let current = growth::expedition::summary(&view.me, view.me.starter, self.lang());
        self.note(
            summary,
            current.as_deref().unwrap_or_else(|| self.tr(deck.title)),
            deck.color,
        );
        let row = self.row(dock, 8.);
        let level = Phrase::WorldRpgLevel.fill(self.lang(), &[&view.me.level().to_string()]);
        self.badge(row, &level, tokens::GOLD);
        let xp = self.rpg_xp(&view.me);
        self.badge(row, &xp, tokens::INK);
        let recovery = life_tenths(self.lang(), view.me.regen_tenths());
        let recovery = Phrase::WorldRpgRecovery.fill(self.lang(), &[&recovery]);
        self.note(dock, &recovery, tokens::GAIN);
        stack
    }

    fn player_name<'a>(&self, view: &'a Snapshot) -> &'a str {
        if !view.me.name.is_empty() {
            return &view.me.name;
        }
        view.actors
            .iter()
            .find(|actor| actor.id == view.me.id)
            .map_or_else(
                || self.tr(ancestry(view.me.appearance.people)),
                |actor| actor.name.as_str(),
            )
    }

    fn inventory_portals(&mut self, row: Entity) {
        self.spacer(row);
        self.shortcut(
            row,
            glyph::MEDAL,
            self.tr(Phrase::GrowthTitle),
            "growth",
            Panel::Growth(growth::Page::default()),
        );
        self.compact(
            row,
            glyph::FRIENDS,
            self.tr(Phrase::GuildTitle),
            button("guild", Action::Open(Panel::Guild)),
        );
        self.compact(
            row,
            glyph::COINS,
            self.tr(Phrase::WorldMarket),
            button("market", Action::Open(Panel::Market)),
        );
        self.spacer(row);
    }

    fn shortcut(
        &mut self,
        parent: Entity,
        icon: char,
        label: &str,
        stop: &'static str,
        panel: Panel,
    ) {
        let entity = controls::button_with_icon(
            self.cmd,
            self.kit,
            icon,
            label,
            Weight::Secondary,
            Live::Yes,
            Some(panel.shortcut()),
            button(stop, Action::Open(panel)),
        );
        self.cmd.entity(parent).add_child(entity);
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
        self.shortcut(
            dock,
            glyph::ZONES,
            self.tr(Phrase::WorldBag),
            "inventory",
            Panel::Inventory,
        );
        let party = self.tr(Phrase::WorldParty);
        let count = view.party.len();
        let label = if count == 0 {
            party.to_owned()
        } else {
            format!("{party}  {count}/{PARTY_LIMIT}")
        };
        self.shortcut(dock, glyph::FRIENDS, &label, "party", Panel::Party);
    }

    fn tracker(&mut self, parent: Entity, view: &Snapshot) {
        let m = self.kit.m;
        let dock = self.glass(
            parent,
            Node {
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
        self.shortcut(
            dock,
            glyph::LOG,
            self.tr(Phrase::WorldQuest),
            "journal",
            Panel::Journal,
        );
        if let Some(quest) = &view.quest {
            let goal = Goal::for_quest(view, quest);
            self.note(text, &goal.instruction(view, self.lang()), tokens::INK);
        }
    }

    fn portal_shortcut(&mut self, stack: Entity, view: &Snapshot) {
        let (label, hint) = if view.me.zone != Zone::Town {
            (Phrase::WorldTownPortal, travel(Zone::Town, self.lang()))
        } else if let Some(place) = view.me.portal {
            (
                Phrase::WorldReturnPortal,
                format!(
                    "{} · {}",
                    self.tr(Phrase::WorldApproachPortal),
                    travel(place.origin, self.lang())
                ),
            )
        } else {
            return;
        };
        let row = self.row(stack, 0.);
        let title = self.tr(label);
        let portal = controls::button_with_icon(
            self.cmd,
            self.kit,
            glyph::COMPASS,
            title,
            Weight::Secondary,
            Live::Yes,
            Some(crate::input::PORTAL_SHORTCUT),
            button("town-portal", Action::Portal),
        );
        self.cmd.entity(portal).insert(controls::FocusTooltip);
        controls::attach_tooltip(self.cmd, portal, self.kit, &hint);
        self.cmd.entity(row).add_child(portal);
    }

    fn interact(&mut self, view: &Snapshot, prompt: Option<Prompt>) {
        let m = self.kit.m;
        let (icon, text, intent) = match prompt {
            Some(Prompt::Talk(id)) => {
                let Some(target) = npc(view, id) else { return };
                let title =
                    Phrase::WorldSpeak.fill(self.lang(), &[words(&target.name, self.lang())]);
                (glyph::CHAT, title, Intent::Talk(id))
            }
            Some(Prompt::Challenge(id)) => (
                glyph::SKULL,
                self.tr(Phrase::WorldEncounter).to_owned(),
                Intent::Challenge(id),
            ),
            Some(Prompt::Watch(id)) => (
                glyph::EYE,
                self.tr(Phrase::AdventurePartyWatch).to_owned(),
                Intent::Watch(id),
            ),
            Some(Prompt::Travel(to)) => (glyph::COMPASS, travel(to, self.lang()), Intent::Travel),
            Some(Prompt::Portal(to)) => {
                (glyph::COMPASS, travel(to, self.lang()), Intent::TownPortal)
            }
            None => {
                if view.me.completed.is_empty()
                    && view.me.active.is_none()
                    && view.me.zone == Zone::Town
                {
                    let hint = self.dock(
                        self.root,
                        Node {
                            bottom: baylee_client_kit::px_fixed(m.hit + m.scaled(42.)),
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
                bottom: baylee_client_kit::px_fixed(m.hit + m.scaled(42.)),
                ..default()
            },
        );
        self.compact(dock, icon, &text, button("interact", Action::Send(intent)));
    }

    fn detail(&mut self, icon: char, title: &str) -> Entity {
        let pane = self.sheet(false);
        self.detail_body(pane, icon, title)
    }

    fn detail_body(&mut self, pane: Entity, icon: char, title: &str) -> Entity {
        let row = self.row(pane, 10.);
        let heading = self.column(row, 0.);
        self.headline(heading, icon, title);
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(Phrase::ShellClose),
            button("close", Action::Close),
        );
        self.rule(pane);
        self.scroller(pane)
    }

    fn journal(&mut self, view: &Snapshot) {
        let body = self.detail(glyph::LOG, self.tr(Phrase::WorldQuest));
        if let Some(quest) = &view.quest {
            self.title(body, words(&quest.title, self.lang()));
            self.body(body, words(&quest.description, self.lang()));
            let goal = Goal::for_quest(view, quest);
            self.bold(body, &goal.instruction(view, self.lang()), tokens::ACCENT);
            self.rewards(body, view, quest);
        } else {
            self.bold(body, self.tr(Phrase::WorldComplete), tokens::GAIN);
        }
    }
}
