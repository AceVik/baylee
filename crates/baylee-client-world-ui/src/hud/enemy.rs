//! A look at an opponent is local, read-only and never intercepts a click.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_world_protocol::{
    BossOpening, Disposition, EnemySetup, NpcRole, Snapshot,
    rpg::{ELIMINATION_DIVISOR, MAX_XP, XP_CUTOFF},
};
use bevy::prelude::*;

use crate::{
    projection::{Goal, item_name, npc, opponent_table, words},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    /// The hover card and the ready check show the same personal offer.
    pub(super) fn enemy_rewards(&mut self, pane: Entity, view: &Snapshot, id: u16, ink: Color) {
        let Some(&(_, level, xp, loss)) = view.enemy_rpg.iter().find(|row| row.0 == id) else {
            return;
        };
        let label = Phrase::WorldRpgLevel.fill(self.lang(), &[&level.to_string()]);
        self.note(pane, &label, tokens::INK);
        let risk = Phrase::WorldRpgEnemyRisk.fill(self.lang(), &[&loss.to_string()]);
        self.note(pane, &risk, ink);
        let xp = xp.min(MAX_XP.saturating_sub(view.me.rpg.xp));
        if xp == 0 && view.me.level().saturating_sub(level) >= XP_CUTOFF {
            let reason = Phrase::WorldRpgOutlevelled.fill(self.lang(), &[&XP_CUTOFF.to_string()]);
            self.note(pane, &reason, tokens::MUTED);
            return;
        }
        let reward = Phrase::WorldRpgXpReward.fill(self.lang(), &[&xp.to_string()]);
        self.note(
            pane,
            &reward,
            if xp > 0 { tokens::GAIN } else { tokens::MUTED },
        );
        if xp > 0 && view.party.len() > 1 {
            let percent = 100 / ELIMINATION_DIVISOR;
            let note = Phrase::WorldRpgPartyXp.fill(self.lang(), &[&percent.to_string()]);
            self.note(pane, &note, tokens::GOLD);
        }
    }

    pub(crate) fn enemy_card(&mut self, view: &Snapshot, id: u16) {
        let Some(enemy) = npc(view, id).filter(|n| n.role == NpcRole::Enemy) else {
            return;
        };
        let watching = opponent_table(view, id).is_some();
        let (kind, hint, ink) = match enemy.disposition {
            _ if watching => (
                Phrase::AdventurePartyInBattle,
                Phrase::AdventurePartyWatch,
                tokens::ACCENT,
            ),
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
                width: m.px(362.),
                max_width: Val::Percent(32.),
                // A regional guardian can show starting life, a permanent,
                // gear and a party penalty together. Let the card grow
                // upwards from the action bar on short windows.
                max_height: Val::Percent(72.),
                overflow: Overflow::clip(),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(m.px(14.)),
                row_gap: m.px(5.),
                ..default()
            },
        );
        self.cmd.entity(pane).insert((
            Name::new("Adventure · enemy"),
            crate::shell::motion::Piece::Enemy,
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
        if watching {
            return;
        }
        self.enemy_rewards(pane, view, enemy.id, ink);
        if let Some((_, setup)) = view.enemy_setup.iter().find(|(id, _)| *id == enemy.id) {
            self.enemy_opening(pane, *setup, ink);
        }
        if !view.party.is_empty() {
            self.note(pane, self.tr(Phrase::WorldGather), tokens::INK);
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

    fn enemy_opening(&mut self, pane: Entity, setup: EnemySetup, ink: Color) {
        if let Some(life) = setup.life {
            let label = format!("{}  {life}", self.tr(Phrase::CreateLife));
            self.note(pane, &label, ink);
        }
        if let Some(opening) = setup.opening {
            let detail = match opening {
                BossOpening::Vanguard => Phrase::RunicRewardSoldier.fill_count(self.lang(), 1, &[]),
                BossOpening::Supplies => self.tr(Phrase::GrowthFoodHelp).into(),
                BossOpening::Treasure => self.tr(Phrase::GrowthTreasureHelp).into(),
                BossOpening::Insight => {
                    let count = setup.effects().scry.to_string();
                    Phrase::RunicRewardScry.fill(self.lang(), &[&count])
                }
                BossOpening::Wisdom => format!("{} +1", self.tr(Phrase::GrowthStartingHand)),
                BossOpening::Fortune => self.tr(Phrase::GrowthMulligan).into(),
            };
            let label = Phrase::WorldRpgEnemyOpening.fill(self.lang(), &[&detail]);
            self.note(pane, &label, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{
        app,
        layout::{bounds, layout},
        show, snapshot,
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
        crate::tests::interact(&mut game);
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
            view.enemy_rpg.push((view.npcs[0].id, 5, 31, 2));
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
            for label in ["Stufe 5", "Bei Niederlage −2 Leben", "+31 EP"] {
                assert!(
                    world
                        .query::<&Text>()
                        .iter(world)
                        .any(|text| text.0 == label)
                );
            }
            world.resource_mut::<EnemyHover>().0 = None;
            game.update();
            assert!(game.world().get_entity(card).is_err());
            assert!(game.world().resource::<WorldClient>().outbox.is_empty());
        }
    }

    #[test]
    fn hover_explains_the_zero_reward_at_eight_levels_above_the_enemy() {
        let mut game = layout(UVec2::new(1280, 720));
        let mut view = snapshot();
        view.me.rpg.xp = baylee_world_protocol::rpg::xp_for(9);
        view.npcs[0].role = NpcRole::Enemy;
        view.npcs[0].offers.clear();
        view.enemy_rpg.push((view.npcs[0].id, 1, 0, 1));
        game.insert_resource(EnemyHover(Some(view.npcs[0].id)));
        show(&mut game, UpdateEvent::View(view));
        game.update();
        let world = game.world_mut();
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .any(|text| text.0 == "0 EP · Du bist mindestens 8 Stufen höher.")
        );
    }

    #[test]
    fn hover_displays_the_custom_opening_only_for_its_enemy() {
        use baylee_client_table::settings::ClientSettings;

        let mut game = app();
        game.world_mut().resource_mut::<ClientSettings>().lang = "en".into();
        let mut view = snapshot();
        let boss = &mut view.npcs[0];
        boss.role = NpcRole::Enemy;
        boss.offers.clear();
        let id = boss.id;
        let mut other = boss.clone();
        other.id += 1;
        game.insert_resource(EnemyHover(Some(id)));
        view.enemy_setup.push((
            id,
            EnemySetup {
                life: Some(17),
                opening: Some(BossOpening::Insight),
            },
        ));
        let other_id = other.id;
        view.npcs.push(other);
        view.actors[0].id = view.me.id;
        view.enemy_rpg
            .extend([(id, 10, 150, 3), (other_id, 1, 45, 1)]);
        assert!(view.valid());
        show(&mut game, UpdateEvent::View(view));
        for label in ["Starting life  17", "Opening advantage · Scry 2"] {
            let world = game.world_mut();
            assert!(
                world
                    .query::<&Text>()
                    .iter(world)
                    .any(|text| text.0 == label)
            );
        }
        game.world_mut().resource_mut::<EnemyHover>().0 = Some(other_id);
        game.update();
        let world = game.world_mut();
        assert!(!world.query::<&Text>().iter(world).any(|text| {
            text.0 == "Starting life  17" || text.0 == "Opening advantage · Scry 2"
        }));
    }
}
