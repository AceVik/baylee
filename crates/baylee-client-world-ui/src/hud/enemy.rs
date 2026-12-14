//! A look at an opponent is local, read-only and never intercepts a click.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_world_protocol::{Disposition, NpcRole, Snapshot};
use bevy::prelude::*;

use crate::{
    projection::{Goal, item_name, leader, npc, words},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn enemy_card(&mut self, view: &Snapshot, id: u16) {
        let Some(enemy) = npc(view, id).filter(|n| n.role == NpcRole::Enemy) else {
            return;
        };
        let (kind, hint, ink) = match enemy.disposition {
            Disposition::Aggressive => (
                Phrase::WorldAggressiveEnemy,
                Phrase::WorldAggressiveTip,
                Color::srgb_u8(255, 99, 86),
            ),
            Disposition::Neutral => (
                Phrase::WorldNeutralEnemy,
                Phrase::WorldNeutralTip,
                tokens::GOLD,
            ),
        };
        let m = self.kit.m;
        let pane = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                right: m.px(20.),
                bottom: px_fixed(m.hit + m.scaled(44.)),
                width: m.px(329.),
                max_width: Val::Percent(32.),
                max_height: Val::Percent(46.),
                overflow: Overflow::clip(),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(m.px(14.)),
                row_gap: m.px(7.),
                ..default()
            },
        );
        self.cmd.entity(pane).insert((
            Name::new("Adventure · enemy"),
            Pickable::IGNORE,
            BorderColor::all(ink.with_alpha(0.7)),
        ));
        let row = self.row(pane, 8.);
        self.icon(row, glyph::SKULL, m.text, ink);
        let name = self.column(row, 0.);
        self.bold(name, words(&enemy.name, self.lang()), ink);
        self.badge(row, self.tr(kind), ink);
        self.rule(pane);
        self.body(pane, self.tr(hint));
        if !view.party.is_empty() {
            let party = if leader(view) {
                Phrase::WorldGather
            } else {
                Phrase::WorldLead
            };
            self.note(pane, self.tr(party), tokens::INK);
        }
        if let Some(q) = &view.quest
            && Goal::for_quest(view, q).targets(enemy)
        {
            let row = self.row(pane, 7.);
            self.icon(row, glyph::LOG, m.small, tokens::GOLD);
            let title = self.column(row, 0.);
            self.note(title, words(&q.title, self.lang()), tokens::GOLD);
        }
        if !enemy.equipped.is_empty() {
            let worn = enemy
                .equipped
                .iter()
                .map(|&item| self.tr(item_name(item)))
                .collect::<Vec<_>>()
                .join(" · ");
            let row = self.row(pane, 7.);
            self.icon(row, glyph::SHIELD, m.small, tokens::ACCENT);
            let gear = self.column(row, 0.);
            self.note(gear, &worn, tokens::INK);
        }
        self.note(pane, words(&enemy.dialogue, self.lang()), tokens::MUTED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{
        app,
        layout::{bounds, layout},
        press, show, snapshot,
    };
    use baylee_client_world::EnemyHover;
    use baylee_world_client_core::WorldClient;
    use baylee_world_protocol::Event as UpdateEvent;

    #[test]
    fn activating_a_nearby_neutral_enemy_starts_one_challenge_directly() {
        let mut game = app();
        let mut view = snapshot();
        let id = view.npcs[0].id;
        view.npcs[0].role = NpcRole::Enemy;
        view.npcs[0].offers.clear();
        view.me.at = view.npcs[0].at;
        show(&mut game, UpdateEvent::View(view));
        press(&mut game, "interact", 0);
        let client = game.world().resource::<WorldClient>();
        assert!(client.dialogue.is_none());
        assert_eq!(
            client.outbox,
            [baylee_world_protocol::Command::Challenge(id)]
        );
    }

    #[test]
    fn hover_card_stays_in_the_lower_right_and_never_issues_commands() {
        for size in [UVec2::new(1280, 720), UVec2::new(1920, 1080)] {
            let mut game = layout(size);
            let mut view = snapshot();
            view.npcs[0].role = NpcRole::Enemy;
            view.npcs[0].offers.clear();
            view.npcs[0].disposition = Disposition::Aggressive;
            view.npcs[0]
                .equipped
                .push(baylee_world_protocol::Item::Hood);
            view.me.active = view.quest.as_ref().map(|q| q.id);
            game.insert_resource(EnemyHover(Some(view.npcs[0].id)));
            show(&mut game, UpdateEvent::View(view));
            game.update();
            let world = game.world_mut();
            let (card, _, pickable) = world
                .query::<(Entity, &Name, &Pickable)>()
                .iter(world)
                .find(|(_, name, _)| name.as_str() == "Adventure · enemy")
                .expect("enemy card");
            assert!(!pickable.should_block_lower && !pickable.is_hoverable);
            let rect = bounds(world, card);
            let screen = size.as_vec2();
            assert!(rect.center().cmpgt(screen * 0.5).all(), "{rect:?}");
            assert!(
                rect.max.cmple(screen).all() && rect.width() > 0.,
                "{rect:?}"
            );
            world.resource_mut::<EnemyHover>().0 = None;
            game.update();
            assert!(game.world().get_entity(card).is_err());
            assert!(game.world().resource::<WorldClient>().outbox.is_empty());
        }
    }
}
