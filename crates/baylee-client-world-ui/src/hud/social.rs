//! Shared player sheet for the scene, chat, directories and party roster.
//! Keep the selected public character ID across redraws, never a row index.
#[cfg(test)]
mod tests;

use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, px_fixed, tokens,
};
use baylee_client_world::can_follow;
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{
    Command as Intent, DuelInvitation, FRIEND_LIMIT, GUILD_LIMIT, GuildCommand, PARTY_LIMIT,
    RALLY_COOLDOWN_SECS, Snapshot, Zone,
};
use bevy::{
    picking::{events::PointerClick, pointer::PointerButton},
    prelude::*,
};
use uuid::Uuid;

use crate::{
    input::{Action, Panel, button, choice},
    projection::{ancestry, item_name, leader, zone_name},
    shell::Canvas,
};

pub(crate) fn secondary(
    event: On<PointerClick>,
    links: Query<&Action>,
    client: Option<ResMut<WorldClient>>,
) {
    if event.button == PointerButton::Secondary
        && let Ok(Action::Open(Panel::Player(id))) = links.get(event.entity)
        && let Some(mut client) = client
    {
        client.social = Some(*id);
    }
}

fn duel_range(view: &Snapshot, id: Uuid) -> bool {
    view.actors
        .iter()
        .any(|actor| actor.id == id && view.can_reach(actor.at))
}

fn watching_available(view: &Snapshot, id: Uuid) -> bool {
    view.party.iter().any(|m| m.id == id && m.battling)
        || view.arenas.iter().any(|arena| arena.players.contains(&id))
}

fn rally_available(view: &Snapshot, id: Uuid) -> bool {
    view.me.zone == Zone::Town
        && view.trade.is_none()
        && view
            .party
            .iter()
            .any(|m| m.id == id && m.zone == Zone::Forest && !m.battling)
}

/// Movement repaints the open sheet only when an action changes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Reach {
    duel: bool,
    follow: bool,
    following: bool,
}

impl Reach {
    pub(crate) fn for_panel(client: &WorldClient, panel: Panel) -> Option<Self> {
        let Panel::Player(id) = panel else {
            return None;
        };
        let view = client.view.as_deref()?;
        Some(Self {
            duel: duel_range(view, id),
            follow: can_follow(view, id),
            following: client.following == Some(id),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Interaction {
    Whisper,
    Follow(bool),
    Friend(bool),
    Party,
    Guild,
    Duel,
    Watch,
    Rally,
}

impl Interaction {
    fn label(self) -> (&'static str, char, Phrase) {
        match self {
            Self::Whisper => (
                "player-whisper",
                glyph::CHAT,
                Phrase::AdventureSocialWhisper,
            ),
            Self::Follow(true) => ("player-follow", glyph::AWAY, Phrase::AdventureSocialFollow),
            Self::Follow(false) => (
                "player-follow",
                glyph::CLOSE,
                Phrase::AdventureSocialUnfollow,
            ),
            Self::Friend(true) => (
                "player-friend",
                glyph::USER_PLUS,
                Phrase::AdventureSocialAdd,
            ),
            Self::Friend(false) => (
                "player-friend",
                glyph::USER_MINUS,
                Phrase::AdventureSocialRemove,
            ),
            Self::Party => (
                "player-invite",
                glyph::FRIENDS,
                Phrase::AdventureSocialParty,
            ),
            Self::Guild => ("player-guild", glyph::SHIELD, Phrase::AdventureSocialGuild),
            Self::Duel => ("player-duel", glyph::TROPHY, Phrase::AdventureSocialDuel),
            Self::Watch => ("player-watch", glyph::EYE, Phrase::AdventurePartyWatch),
            Self::Rally => ("player-rally", glyph::COMPASS, Phrase::AdventurePartyRally),
        }
    }

    fn unavailable(self, client: &WorldClient, id: Uuid) -> Option<Phrase> {
        let Some(view) = client.view.as_deref() else {
            return Some(Phrase::GuildUnavailable);
        };
        if client.phase != Phase::Exploring
            || id == view.me.id
            || client.player_name(id).is_none()
            || view.battling
            || view.paused
            || view.committed()
        {
            return Some(Phrase::GuildUnavailable);
        }
        let guild = client.guild.as_ref().and_then(|state| state.guild.as_ref());
        let friend = client.friends.iter().find(|f| f.id == id);
        let actor = view.actors.iter().find(|a| a.id == id);
        let offline = actor.is_none()
            && friend
                .or_else(|| guild?.members.iter().find(|member| member.id == id))
                .is_some_and(|entry| !entry.online);
        match self {
            Self::Watch => (view.trade.is_some() || !watching_available(view, id))
                .then_some(Phrase::WorldWatchUnavailable),
            Self::Rally => (!rally_available(view, id)).then_some(Phrase::WorldRallyUnavailable),
            Self::Friend(add) if add == friend.is_some() => Some(Phrase::GuildUnavailable),
            Self::Friend(true) if client.friends.len() >= FRIEND_LIMIT => {
                Some(Phrase::EchoesUnavailable)
            }
            Self::Friend(false) => None,
            Self::Whisper | Self::Friend(true) => offline.then_some(Phrase::GuildOffline),
            Self::Follow(false) => {
                (client.following != Some(id)).then_some(Phrase::AdventureSocialAway)
            }
            _ if actor.is_none() => Some(Phrase::AdventureSocialAway),
            _ if actor.is_some_and(|actor| actor.busy) => Some(Phrase::EchoesUnavailable),
            Self::Follow(true) => (!can_follow(view, id)).then_some(Phrase::WorldTooFar),
            Self::Party => (!leader(view)
                || view.party.len() >= PARTY_LIMIT
                || view.party.iter().any(|m| m.id == id))
            .then_some(Phrase::WorldPartyError),
            Self::Guild => guild
                .is_none_or(|group| {
                    group
                        .members
                        .first()
                        .is_none_or(|keeper| keeper.id != view.me.id)
                        || group.members.len() >= GUILD_LIMIT
                        || group.contains(id)
                })
                .then_some(Phrase::GuildTip),
            Self::Duel if !duel_range(view, id) => Some(Phrase::WorldTooFar),
            Self::Duel => (view.trade.is_some() || client.duel_invitation.is_some())
                .then_some(Phrase::EchoesUnavailable),
        }
    }

    /// Resolve again at activation. A member can go away, enter combat or
    /// change guilds between pointer-down and pointer-up.
    pub(crate) fn apply(self, client: &mut WorldClient, id: Uuid) -> bool {
        if self.unavailable(client, id).is_some() {
            return false;
        }
        match self {
            Self::Whisper => {
                client.whisper = client.player_name(id).map(|name| (id, name.to_owned()));
            }
            Self::Follow(start) => client.following = start.then_some(id),
            Self::Friend(add) => {
                client.send(Intent::Friend { player: id, add });
                // Keep the profile open for the confirmed list change.
                return false;
            }
            Self::Party => client.send(Intent::Invite(id)),
            Self::Guild => client.send(Intent::Guild(GuildCommand::Invite(id))),
            Self::Duel => client.send(Intent::ChallengePlayer(id)),
            Self::Watch => client.send(Intent::Watch(id)),
            Self::Rally => client.send(Intent::Rally(id)),
        }
        true
    }
}

impl Canvas<'_, '_, '_> {
    /// Keep a full-height target even when the name is just one short line.
    pub(super) fn profile_area(
        &mut self,
        row: Entity,
        stop: &'static str,
        index: u8,
        id: Uuid,
    ) -> Entity {
        let m = self.kit.m;
        let area = self.node(
            row,
            Node {
                min_width: px_fixed(m.hit),
                min_height: px_fixed(m.hit),
                flex_grow: 1.,
                column_gap: m.px(6.),
                align_items: AlignItems::Center,
                ..default()
            },
        );
        let name = self.column(area, 0.);
        self.icon(area, glyph::MORE, m.small, tokens::ACCENT);
        self.profile_link(area, stop, index, id);
        name
    }

    pub(super) fn profile_link(&mut self, area: Entity, stop: &'static str, index: u8, id: Uuid) {
        self.profile_target(
            area,
            stop,
            index,
            id,
            self.tr(Phrase::AdventureSocialActions),
        );
    }

    pub(super) fn profile_target(
        &mut self,
        area: Entity,
        stop: &'static str,
        index: u8,
        id: Uuid,
        hint: &str,
    ) {
        self.cmd.entity(area).insert((
            Pickable::default(),
            choice(stop, index, false, Action::Open(Panel::Player(id))),
        ));
        controls::attach_tooltip(self.cmd, area, self.kit, hint);
    }

    pub(super) fn friends(&mut self, client: &WorldClient) {
        let title = format!(
            "{} · {}/{FRIEND_LIMIT}",
            self.tr(Phrase::ActFriends),
            client.friends.len()
        );
        let body = self.detail(glyph::FRIENDS, &title);
        if client.friends.is_empty() {
            self.body(body, self.tr(Phrase::AdventureSocialEmpty));
        }
        for (index, friend) in (0u8..).zip(&client.friends) {
            let row = self.row(body, 8.);
            self.icon(row, glyph::PERSON, self.kit.m.text, tokens::GOLD);
            let name = self.profile_area(row, "friend-player", index, friend.id);
            self.bold(name, &friend.name, tokens::INK);
            let (label, color) = if friend.online {
                (Phrase::GuildOnline, tokens::GAIN)
            } else {
                (Phrase::GuildOffline, tokens::MUTED)
            };
            self.badge(row, self.tr(label), color);
        }
        self.compact(
            body,
            glyph::FRIENDS,
            self.tr(Phrase::WorldParty),
            button("party", Action::Open(Panel::Party)),
        );
    }

    pub(super) fn social_row(&mut self, body: Entity) -> Entity {
        let gap = self.kit.m.px(8.);
        self.node(
            body,
            Node {
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.,
                row_gap: gap,
                column_gap: gap,
                align_items: AlignItems::Center,
                ..default()
            },
        )
    }

    fn interaction(&mut self, row: Entity, client: &WorldClient, id: Uuid, action: Interaction) {
        let (stop, icon, key) = action.label();
        let live = action
            .unavailable(client, id)
            .map_or(Live::Yes, |reason| Live::No(self.tr(reason)));
        let item = controls::button_compact_squared(
            self.cmd,
            self.kit,
            Some(icon),
            self.tr(key),
            Weight::Secondary,
            live,
            button(stop, Action::Social(id, action)),
        );
        self.cmd.entity(row).add_child(item);
    }

    pub(super) fn player(&mut self, client: &WorldClient, view: &Snapshot, id: Uuid) {
        let body = self.detail(glyph::PERSON, self.tr(Phrase::RankedPlayerProfile));
        let Some(name) = client.player_name(id).filter(|_| id != view.me.id) else {
            self.body(body, self.tr(Phrase::GuildUnavailable));
            return;
        };
        let profile = self.row(body, 12.);
        let actor = view.actors.iter().find(|a| a.id == id);
        let teammate = view.party.iter().find(|m| m.id == id);
        let people = actor
            .map(|a| a.appearance.people)
            .or_else(|| teammate.map(|m| m.people));
        if let Some(people) = people {
            self.portrait(profile, people, 58.);
        }
        let info = self.column(profile, 2.);
        self.title(info, name);
        if let Some(people) = people {
            let people = self.tr(ancestry(people));
            let area = self.tr(zone_name(teammate.map_or(view.me.zone, |m| m.zone)));
            self.note(info, &format!("{people} · {area}"), tokens::ACCENT);
        } else {
            self.note(info, self.tr(Phrase::AdventureSocialAway), tokens::MUTED);
        }
        if watching_available(view, id) {
            self.icon(profile, glyph::SHIELD, self.kit.m.text, tokens::DANGER);
            self.badge(
                profile,
                self.tr(Phrase::AdventurePartyInBattle),
                tokens::INK,
            );
        }
        if let Some(actor) = actor.filter(|a| !a.equipped.is_empty()) {
            let gear = self.social_row(body);
            for &item in &actor.equipped {
                let frame = self.row(gear, 0.);
                self.cmd.entity(frame).insert(Pickable::default());
                self.item_art(frame, item, 34., true);
                controls::attach_tooltip(self.cmd, frame, self.kit, self.tr(item_name(item)));
            }
        }
        self.profile_link(profile, "profile", 0, id);
        self.section(body, self.tr(Phrase::AdventureSocialActions), "");
        if watching_available(view, id) {
            let row = self.social_row(body);
            self.interaction(row, client, id, Interaction::Watch);
        } else if teammate.is_some() {
            let row = self.social_row(body);
            self.interaction(row, client, id, Interaction::Rally);
            let hint = Phrase::AdventurePartyRallyTip
                .fill(self.lang(), &[&RALLY_COOLDOWN_SECS.to_string()]);
            self.note(body, &hint, tokens::MUTED);
        }
        let row = self.social_row(body);
        self.interaction(row, client, id, Interaction::Whisper);
        self.interaction(
            row,
            client,
            id,
            Interaction::Follow(client.following != Some(id)),
        );
        let add = !client.friends.iter().any(|f| f.id == id);
        self.interaction(row, client, id, Interaction::Friend(add));
        let row = self.social_row(body);
        if teammate.is_none() {
            self.interaction(row, client, id, Interaction::Party);
        }
        self.interaction(row, client, id, Interaction::Guild);
        self.rule(body);
        let row = self.social_row(body);
        self.trade_link(row, view, id, 0);
        self.interaction(row, client, id, Interaction::Duel);
        self.note(
            body,
            self.tr(Phrase::AdventureSocialDuelRules),
            tokens::MUTED,
        );
    }

    pub(super) fn duel_invitation(&mut self, offer: &DuelInvitation) {
        let pane = self.pending_pane();
        let line = Phrase::AdventureSocialDuelInvite.fill(self.lang(), &[&offer.challenger.name]);
        self.bold(pane, &line, tokens::GOLD);
        self.note(pane, self.tr(Phrase::AdventureSocialDuelRules), tokens::INK);
        let row = self.social_row(pane);
        let answer = |accept| {
            Action::Send(Intent::AnswerDuel {
                challenger: offer.challenger.id,
                invitation: offer.id,
                accept,
            })
        };
        self.compact(
            row,
            glyph::CHECK,
            self.tr(Phrase::PlaceAccept),
            button("duel-accept", answer(true)),
        );
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(Phrase::PlaceDecline),
            button("duel-decline", answer(false)),
        );
    }
}
