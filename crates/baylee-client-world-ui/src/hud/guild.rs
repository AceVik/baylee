//! The guild sheet combines a private, live directory with the two
//! reputations a hero brings to any guild. All changes await realm events.
use crate::{
    input::{Action, button, choice},
    shell::Canvas,
};
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, tokens};
use baylee_world_protocol::{
    Character, Command as Intent, GUILD_LIMIT, Guild, GuildCommand, GuildInvitation, GuildResult,
    RENOWN, Snapshot, discount, reputation,
};
use bevy::prelude::*;

impl Canvas<'_, '_, '_> {
    pub(super) fn guild(&mut self, view: &Snapshot) {
        let body = self.detail(glyph::SHIELD, self.tr(Phrase::GuildTitle));
        let info = self.guild_info;
        let result = info.and_then(|state| state.result);
        let message = result.and_then(|reply| match reply {
            GuildResult::Taken => Some(Phrase::GuildTaken),
            GuildResult::Sent => Some(Phrase::GuildSent),
            GuildResult::Full => Some(Phrase::GuildFull),
            GuildResult::Unavailable => Some(Phrase::GuildUnavailable),
            GuildResult::InvalidName | GuildResult::Left => None,
        });
        if let Some(phrase) = message {
            self.bold(body, self.tr(phrase), tokens::GOLD);
        }
        if let Some(group) = info.and_then(|state| state.guild.as_ref()) {
            self.title(body, &group.name);
            self.guild_reputation(body, &view.me);
            self.directory(body, view, group);
        } else {
            if let Some(invite) = info.and_then(|state| state.invitation.as_ref()) {
                self.guild_invitation(body, invite);
                self.rule(body);
            }
            self.guild_name_field(body);
            if result == Some(GuildResult::InvalidName) {
                self.bold(body, self.tr(Phrase::GuildRule), tokens::DANGER);
            } else {
                self.note(body, self.tr(Phrase::GuildRule), tokens::MUTED);
            }
            self.submit(
                body,
                self.tr(Phrase::GuildFound),
                button("guild-found", Action::FoundGuild),
            );
            self.note(body, self.tr(Phrase::GuildTip), tokens::MUTED);
            self.guild_reputation(body, &view.me);
        }
    }

    pub(super) fn guild_invitation(&mut self, pane: Entity, invite: &GuildInvitation) {
        self.bold(pane, self.tr(Phrase::GuildInvitation), tokens::GOLD);
        self.body(pane, &format!("{}  ·  {}", invite.name, invite.keeper));
        let row = self.row(pane, 8.);
        let answer = |accept| {
            Action::Send(Intent::Guild(GuildCommand::Answer {
                invitation: invite.id,
                accept,
            }))
        };
        self.compact(
            row,
            glyph::CHECK,
            self.tr(Phrase::GuildJoin),
            button("guild-answer", answer(true)),
        );
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(Phrase::GuildDecline),
            button("guild-decline", answer(false)),
        );
    }

    fn directory(&mut self, body: Entity, view: &Snapshot, group: &Guild) {
        self.section(
            body,
            self.tr(Phrase::GuildMembers),
            &format!("{}/{}", group.members.len(), GUILD_LIMIT),
        );
        for (index, member) in (0u8..).zip(&group.members) {
            let row = self.row(body, 8.);
            let keeper = index == 0;
            self.icon(
                row,
                if keeper { glyph::SHIELD } else { glyph::PERSON },
                self.kit.m.text,
                if keeper { tokens::GOLD } else { tokens::MUTED },
            );
            let col = if member.id == view.me.id {
                self.column(row, 0.)
            } else {
                self.profile_area(row, "guild-player", index, member.id)
            };
            self.body(col, &member.name);
            if keeper {
                self.note(col, self.tr(Phrase::GuildKeeper), tokens::GOLD);
            }
            let (label, color) = if member.online {
                (Phrase::GuildOnline, tokens::ACCENT)
            } else {
                (Phrase::GuildOffline, tokens::MUTED)
            };
            self.note(row, self.tr(label), color);
        }
        self.note(body, self.tr(Phrase::GuildTip), tokens::MUTED);
        let confirm = self.guild_confirm == Some(group.id);
        self.compact(
            body,
            glyph::USER_MINUS,
            self.tr(if confirm {
                Phrase::GuildConfirm
            } else {
                Phrase::GuildLeave
            }),
            button("guild-leave", Action::LeaveGuild(group.id)),
        );
        if group
            .members
            .first()
            .is_none_or(|keeper| keeper.id != view.me.id)
            || group.members.len() >= GUILD_LIMIT
        {
            return;
        }
        self.section(body, self.tr(Phrase::GuildNearby), "");
        let mut nearby = view
            .actors
            .iter()
            .filter(|actor| !actor.busy && !group.contains(actor.id))
            .peekable();
        if nearby.peek().is_none() {
            self.note(body, self.tr(Phrase::WorldAlone), tokens::MUTED);
        }
        for (index, actor) in (0u8..).zip(nearby) {
            let row = self.row(body, 8.);
            let col = self.profile_area(row, "guild-nearby", index, actor.id);
            self.body(col, &actor.name);
            self.compact(
                row,
                glyph::USER_PLUS,
                self.tr(Phrase::GuildInvite),
                choice(
                    "guild-invite",
                    index,
                    false,
                    Action::Send(Intent::Guild(GuildCommand::Invite(actor.id))),
                ),
            );
        }
    }

    fn guild_reputation(&mut self, body: Entity, hero: &Character) {
        self.section(body, self.tr(Phrase::GuildReputation), "");
        for (points, (faction, activity)) in reputation(hero).into_iter().zip([
            (Phrase::GuildCitizens, Phrase::GuildQuests),
            (Phrase::GuildWardens, Phrase::GuildWins),
        ]) {
            let tier = RENOWN.partition_point(|&threshold| threshold <= points);
            let name = [
                Phrase::GuildUnknown,
                Phrase::GuildKnown,
                Phrase::GuildFriend,
                Phrase::GuildExalted,
            ][tier];
            let line = self.row(body, 8.);
            let left = self.column(line, 0.);
            self.bold(left, self.tr(faction), tokens::INK);
            let progress = RENOWN
                .get(tier)
                .map_or_else(|| points.to_string(), |goal| format!("{points} / {goal}"));
            self.note(
                left,
                &format!("{}  {progress}", self.tr(activity)),
                tokens::MUTED,
            );
            self.badge(line, self.tr(name), tokens::GOLD);
            let bar = self.node(
                body,
                Node {
                    height: self.kit.m.px(4.),
                    flex_shrink: 0.,
                    ..default()
                },
            );
            self.cmd
                .entity(bar)
                .insert(BackgroundColor(tokens::CONTROL));
            let goal = RENOWN.get(tier).copied().unwrap_or(RENOWN[2]);
            let fraction = u8::try_from(points.min(goal) * 100 / goal).unwrap_or_default();
            let fill = self.node(
                bar,
                Node {
                    width: Val::Percent(f32::from(fraction)),
                    ..default()
                },
            );
            self.cmd
                .entity(fill)
                .insert(BackgroundColor(tokens::ACCENT));
        }
        self.note(
            body,
            &format!("{}  {} %", self.tr(Phrase::GuildDiscount), discount(hero)),
            tokens::ACCENT,
        );
    }
}
