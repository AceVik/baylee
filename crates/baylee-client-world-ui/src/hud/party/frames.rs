//! One portrait and status vocabulary for the field and the larger roster.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_world_protocol::{Member, Snapshot, Zone};
use bevy::prelude::*;

use crate::{projection::zone_name, shell::Canvas};

fn status(member: &Member) -> (char, Color, Phrase) {
    if member.battling {
        return (
            glyph::SHIELD,
            Color::srgb(1., 0.39, 0.26),
            Phrase::AdventurePartyInBattle,
        );
    }
    let (mark, ink) = match member.zone {
        Zone::Town | Zone::Capital | Zone::Harbor => (glyph::HOUSE, tokens::GOLD),
        Zone::Forest | Zone::Meadow | Zone::Fen | Zone::Ridge => (glyph::COMPASS, tokens::GAIN),
        Zone::Dungeon => (glyph::SKULL, Color::srgb(0.76, 0.66, 1.)),
    };
    (mark, ink, zone_name(member.zone))
}

fn role(index: u8) -> Phrase {
    if index == 0 {
        Phrase::AdventurePartyLeader
    } else {
        Phrase::AdventurePartyMember
    }
}

impl Canvas<'_, '_, '_> {
    pub(in crate::hud) fn party_frames(
        &mut self,
        stack: Entity,
        view: &Snapshot,
        interactive: bool,
    ) {
        if view.party.len() < 2 {
            return;
        }
        let m = self.kit.m;
        // Leave the bottom-left corner free for chat even on short screens.
        let compact = self.size.y < m.scaled(840.);
        let frames = self.node(
            stack,
            Node {
                width: if compact {
                    Val::Percent(100.)
                } else {
                    m.px(260.)
                },
                max_width: Val::Percent(100.),
                flex_direction: if compact {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                column_gap: m.px(8.),
                row_gap: m.px(5.),
                ..default()
            },
        );
        for (index, member) in (0u8..).zip(&view.party) {
            // The local hero already has a full character card above us.
            if member.id == view.me.id {
                continue;
            }
            let face = self.member_frame(frames, compact);
            self.emblem(face, member, index, 42.);
            if !compact {
                self.member_text(face, member, index, false);
            }
            let (_, _, state) = status(member);
            let label = format!(
                "{} · {} · {}",
                member.name,
                self.tr(role(index)),
                self.tr(state)
            );
            self.cmd.entity(face).insert(AccessibleLabel::new(label));
            if interactive && !view.committed() && !view.paused && !view.battling {
                self.profile_target(
                    face,
                    "party-frame",
                    index,
                    member.id,
                    &format!(
                        "{} · {} · {}",
                        member.name,
                        self.tr(state),
                        self.tr(Phrase::AdventureSocialActions)
                    ),
                );
            } else {
                self.cmd.entity(face).insert(Pickable::IGNORE);
            }
        }
    }

    fn member_frame(&mut self, parent: Entity, compact: bool) -> Entity {
        let m = self.kit.m;
        let node = Node {
            column_gap: m.px(12.),
            min_height: px_fixed(m.hit),
            padding: if compact {
                UiRect::all(m.px(5.))
            } else {
                UiRect::axes(m.px(19.), m.px(10.))
            },
            align_items: AlignItems::Center,
            ..default()
        };
        if compact {
            let frame = self.node(parent, node);
            self.cmd.entity(frame).insert(Pickable::default());
            frame
        } else {
            self.plate(parent, node)
        }
    }

    fn emblem(&mut self, parent: Entity, member: &Member, index: u8, size: f32) {
        let mount = self.row(parent, 0.);
        self.medallion(mount, member.people, size + 10.);
        let (mark, ink, _) = status(member);
        self.seal(mount, mark, ink, false);
        if index == 0 {
            self.seal(mount, glyph::CROWN, tokens::GOLD, true);
        }
    }

    fn seal(&mut self, parent: Entity, mark: char, ink: Color, crown: bool) {
        let m = self.kit.m;
        let side = m.px(21.);
        let overhang = m.px(-6.);
        let dot = self.node(
            parent,
            Node {
                position_type: PositionType::Absolute,
                left: if crown { overhang } else { Val::Auto },
                top: if crown { m.px(-4.) } else { Val::Auto },
                right: if crown { Val::Auto } else { overhang },
                bottom: if crown { Val::Auto } else { m.px(-3.) },
                width: side,
                height: side,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
        );
        self.cmd.entity(dot).insert((
            BorderColor::all(ink.with_alpha(0.77)),
            BackgroundColor(tokens::OPAQUE),
        ));
        self.icon(dot, mark, m.scaled(11.), ink);
    }

    fn member_text(&mut self, row: Entity, member: &Member, index: u8, detailed: bool) {
        let text = self.column(row, 1.);
        self.bold(text, &member.name, tokens::INK);
        let (_, ink, state) = status(member);
        let state = if member.ready && !member.battling {
            Phrase::AdventurePartyReady
        } else {
            state
        };
        if detailed {
            let line = format!("{} · {}", self.tr(role(index)), self.tr(state));
            self.note(text, &line, ink);
        } else {
            self.note(text, self.tr(state), ink);
        }
    }

    pub(super) fn roster(&mut self, body: Entity, view: &Snapshot) {
        for (index, member) in (0u8..).zip(&view.party) {
            let row = self.member_frame(body, false);
            let face = self.node(
                row,
                Node {
                    align_items: AlignItems::Center,
                    min_height: px_fixed(self.kit.m.hit),
                    min_width: px_fixed(0.),
                    flex_grow: 1.,
                    column_gap: self.kit.m.px(14.),
                    ..default()
                },
            );
            self.emblem(face, member, index, 48.);
            self.member_text(face, member, index, true);
            if member.id != view.me.id {
                self.profile_link(face, "party-player", index, member.id);
                self.icon(face, glyph::MORE, self.kit.m.small, tokens::ACCENT);
            }
            self.trade_link(row, view, member.id, index);
        }
    }
}
