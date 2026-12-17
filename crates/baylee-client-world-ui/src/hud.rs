//! Small edge docks leave the centre of the field clear for picking.
//! The journal, pack, party and conversation share one scrollable sheet.
mod bar;
mod decks;
mod encounters;
mod enemy;
pub(crate) mod growth;
pub(crate) mod guild;
pub(crate) mod inventory;
pub(crate) mod market;
pub(crate) mod party;
mod plate;
pub(crate) mod social;
pub(crate) mod trade;

use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, tokens,
};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Snapshot, Zone};
use bevy::prelude::*;

use crate::{
    input::{Action, Panel, button},
    projection::{Goal, ancestry, district, npc, words},
    rpg::life_tenths,
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    /// Keep a full-size, non-interactive field behind a movable sheet.
    /// The transparent shield also covers chat links and scroll areas.
    pub(crate) fn backdrop(&mut self, view: &Snapshot, menu: bool) -> Entity {
        let parent = self.root;
        let fill = Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        let shield = self.node(parent, fill.clone());
        self.cmd.entity(shield).insert(Pickable::default());
        let field = self.node(parent, fill.clone());
        self.root = field;
        let stack = self.location(view, false);
        self.party_frames(stack, view, false);
        self.action_bar(view);
        self.minimap(view);
        self.root = parent;
        crate::input::read_only(self.cmd, field);
        if menu {
            let veil = self.node(parent, fill);
            self.cmd.entity(veil).insert(BackgroundColor(tokens::SCRIM));
        }
        stack
    }

    pub(crate) fn hud(
        &mut self,
        client: &WorldClient,
        view: &Snapshot,
        panel: Panel,
        dialogue: Option<u16>,
    ) {
        let beside_sheet = panel != Panel::None || dialogue.is_some();
        let stack = if beside_sheet {
            self.backdrop(view, false)
        } else {
            let exploring = !view.paused && !view.battling && !view.committed();
            let stack = self.location(view, exploring);
            self.party_frames(stack, view, true);
            stack
        };
        if !view.paused
            && !view.battling
            && let Some(target) = view.proposal
        {
            self.ready(view, target, beside_sheet.then_some(stack));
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
        if !beside_sheet {
            self.action_bar(view);
            if view.proposal.is_none() {
                self.field_corner(client, view);
            }
        }
    }

    pub(crate) fn foreground(&mut self, client: &WorldClient, view: &Snapshot, panel: Panel) {
        if let Some(speaker) = client.dialogue.and_then(|id| npc(view, id)) {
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
                Panel::None => {}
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
                row_gap: m.px(32.),
                flex_direction: FlexDirection::Column,
                ..default()
            },
        );
        let dock = self.plate(
            stack,
            Node {
                padding: UiRect::axes(m.px(24.), m.px(17.)),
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
        self.medallion(profile, view.me.appearance.people, 74.);
        let name = self.column(profile, 2.);
        self.title(name, self.player_name(view));
        let row = self.row(name, 6.);
        let (icon, ink) = match view.me.zone {
            Zone::Town => (glyph::SUN, tokens::GOLD),
            Zone::Capital | Zone::Harbor => (glyph::HOUSE, tokens::GOLD),
            Zone::Forest => (glyph::MOON, tokens::ACCENT),
            Zone::Meadow | Zone::Fen | Zone::Ridge => (glyph::COMPASS, tokens::GAIN),
            Zone::Frost => (glyph::DIAMOND, Color::srgb(0.65, 0.87, 1.)),
            Zone::Gorge => (glyph::SUN, Color::srgb(1., 0.71, 0.34)),
            Zone::Bloom => (glyph::MOON, Color::srgb(0.84, 0.65, 1.)),
            Zone::Summit => (glyph::ENERGY, Color::srgb(0.46, 0.93, 0.89)),
            Zone::Dungeon => (glyph::SKULL, Color::srgb(0.54, 0.78, 1.)),
        };
        self.icon(row, icon, m.small, ink);
        let zone = self.column(row, 0.);
        self.note(zone, self.tr(district(view.me.zone)), tokens::INK);
        self.spacer(profile);
        let stats = self.column(profile, 5.);
        let level = Phrase::WorldRpgLevel.fill(self.lang(), &[&view.me.level().to_string()]);
        let rank = self.row(stats, 5.);
        self.icon(rank, glyph::CROWN, m.small, tokens::GOLD);
        self.badge(rank, &level, tokens::GOLD);
        let row = self.row(stats, 6.);
        self.icon(row, glyph::HEART, m.small, Color::srgb(1., 0.35, 0.28));
        let current = view.me.current_life();
        let max = view.me.max_life();
        let life =
            Phrase::WorldRpgLife.fill(self.lang(), &[&current.to_string(), &max.to_string()]);
        self.badge(row, &life, tokens::INK);
        self.meter(
            dock,
            current.into(),
            max.into(),
            Color::srgb(0.87, 0.17, 0.2),
            false,
        );
        let recovery = life_tenths(self.lang(), view.me.regen_tenths());
        let recovery = Phrase::WorldRpgRecovery.fill(self.lang(), &[&recovery]);
        self.plate_note(dock, recovery, tokens::GAIN);
        if let Some(deck) = growth::expedition::summary(&view.me, view.me.starter, self.lang()) {
            self.plate_note(dock, deck, crate::creator::starter(view.me.starter).color);
        }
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

    fn detail(&mut self, icon: char, title: &str) -> Entity {
        let pane = self.sheet(false);
        self.detail_body(pane, icon, title)
    }

    fn detail_body(&mut self, pane: Entity, icon: char, title: &str) -> Entity {
        let row = self.row(pane, 10.);
        let heading = self.column(row, 0.);
        self.headline(heading, icon, title);
        self.close_icon(row);
        self.movable(pane, row);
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
