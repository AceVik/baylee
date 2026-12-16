//! Only the server can add a member or start a table. Ready consent is
//! displayed for the specific proposal, including its leader's vote.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, tokens};
use baylee_world_protocol::{Command as Intent, PARTY_LIMIT, Snapshot};
use bevy::prelude::*;

use crate::{
    input::{Action, Panel, button, choice},
    projection::{leader, npc, words, zone_name},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    fn roster(&mut self, body: Entity, view: &Snapshot) {
        for (i, member) in (0u8..).zip(&view.party) {
            let row = self.row(body, 8.);
            if i == 0 {
                self.icon(row, glyph::CROWN, self.kit.m.text, tokens::GOLD);
            } else {
                self.icon(row, glyph::PERSON, self.kit.m.text, tokens::MUTED);
            }
            let name = if member.id != view.me.id && view.proposal.is_none() {
                self.profile_area(row, "party-player", i, member.id)
            } else {
                self.column(row, 0.)
            };
            self.body(name, &member.name);
            self.badge(row, self.tr(zone_name(member.zone)), tokens::MUTED);
            if member.ready {
                self.icon(row, glyph::CHECK, self.kit.m.text, tokens::GAIN);
            }
            self.trade_link(row, view, member.id, i);
        }
    }

    pub(super) fn pending_pane(&mut self) -> Entity {
        let m = self.kit.m;
        self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                top: m.px(88.),
                right: m.px(20.),
                width: m.px(360.),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(m.px(12.)),
                row_gap: m.px(6.),
                ..default()
            },
        )
    }

    pub(super) fn answer_invitation(
        &mut self,
        pane: Entity,
        invite: &baylee_world_protocol::PartyInvitation,
        grouped: bool,
    ) {
        let leader = &invite.leader;
        let label = match (grouped, invite.size > 1) {
            (true, true) => Phrase::AdventureSocialMerge.fill(self.lang(), &[&leader.name]),
            (true, false) => Phrase::AdventureSocialJoinRequest.fill(self.lang(), &[&leader.name]),
            (false, true) => Phrase::AdventureSocialGroupInvite
                .fill(self.lang(), &[&leader.name, &invite.size.to_string()]),
            (false, false) => Phrase::WorldPartyInvite.fill(self.lang(), &[&leader.name]),
        };
        self.body(pane, &label);
        let row = self.row(pane, 8.);
        let answer = |accept| {
            Action::Send(Intent::Answer {
                leader: leader.id,
                invitation: invite.id,
                accept,
            })
        };
        self.compact(
            row,
            glyph::CHECK,
            self.tr(Phrase::PlaceAccept),
            button("answer", answer(true)),
        );
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(Phrase::PlaceDecline),
            button("decline", answer(false)),
        );
    }

    pub(super) fn ready(&mut self, view: &Snapshot, target: baylee_world_protocol::ReadyCheck) {
        let pane = self.sheet(false);
        self.headline(pane, glyph::SHIELD, self.tr(Phrase::WorldProposed));
        let body = self.scroller(pane);
        if let Some(enemy) = npc(view, target.enemy) {
            self.title(body, words(&enemy.name, self.lang()));
            self.enemy_rewards(body, view, enemy.id, tokens::GOLD);
        }
        self.roster(body, view);
        if !view.party.iter().any(|m| m.id == view.me.id && m.ready) {
            self.submit(
                pane,
                self.tr(Phrase::HostedReady),
                button(
                    "answer",
                    Action::Send(Intent::Ready {
                        check: target.id,
                        accept: true,
                    }),
                ),
            );
        }
        self.compact(
            pane,
            glyph::CLOSE,
            self.tr(Phrase::ActCancel),
            button(
                "decline",
                Action::Send(Intent::Ready {
                    check: target.id,
                    accept: false,
                }),
            ),
        );
    }

    pub(super) fn party(&mut self, view: &Snapshot) {
        let title = format!(
            "{}  ·  {}/{}",
            self.tr(Phrase::WorldParty),
            view.party.len().max(1),
            PARTY_LIMIT
        );
        let body = self.detail(glyph::FRIENDS, &title);
        let links = self.row(body, 0.);
        self.shortcut(
            links,
            glyph::FRIENDS,
            self.tr(Phrase::ActFriends),
            "friends",
            Panel::Friends,
        );
        if let Some(trade) = view.trade {
            self.trade_offer(body, view, trade);
            self.rule(body);
        } else if let Some(leader) = &view.invitation {
            self.answer_invitation(body, leader, !view.party.is_empty());
            self.rule(body);
        }
        self.roster(body, view);
        // Keep the original actor index for keyboard and pointer activation.
        let mut nearby = (0u8..)
            .zip(&view.actors)
            .filter(|(_, actor)| {
                actor.id != view.me.id && !view.party.iter().any(|m| m.id == actor.id)
            })
            .peekable();
        if !view.party.is_empty() {
            self.compact(
                body,
                glyph::USER_MINUS,
                self.tr(Phrase::WorldLeaveParty),
                button("leave", Action::Send(Intent::LeaveParty)),
            );
            if nearby.peek().is_none() {
                return;
            }
            self.rule(body);
        }
        self.bold(body, self.tr(Phrase::WorldNearby), tokens::ACCENT);
        if nearby.peek().is_none() {
            self.note(body, self.tr(Phrase::WorldAlone), tokens::MUTED);
        }
        let invite = leader(view) && view.party.len() < PARTY_LIMIT;
        for (index, actor) in nearby {
            let row = self.row(body, 8.);
            self.icon(row, glyph::PERSON, self.kit.m.text, tokens::MUTED);
            let name = self.profile_area(row, "nearby-player", index, actor.id);
            self.body(name, &actor.name);
            if actor.busy {
                self.icon(row, glyph::HOURGLASS, self.kit.m.text, tokens::GOLD);
            } else if invite {
                self.compact(
                    row,
                    glyph::USER_PLUS,
                    self.tr(Phrase::WorldInvite),
                    choice(
                        "invite",
                        index,
                        false,
                        Action::Send(Intent::Invite(actor.id)),
                    ),
                );
            }
        }
    }
}
