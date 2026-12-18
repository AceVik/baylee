use crate::shell::Canvas;
use baylee_client_core::Phrase;
use baylee_client_kit::{px_fixed, tokens};
use baylee_world_protocol::{
    RENOWN, Snapshot, reputation,
    rpg::{MAX_LEVEL, xp_for},
};
use bevy::{
    prelude::*,
    ui::{ColorStop, LinearGradient},
};

impl Canvas<'_, '_, '_> {
    pub(super) fn progress(&mut self, frame: Entity, view: &Snapshot) {
        let me = &view.me;
        let level = me.level();
        let base = xp_for(level);
        let (xp, target) = if level == MAX_LEVEL {
            (1, 1)
        } else {
            (me.rpg.xp - base, xp_for(level + 1) - base)
        };
        let faction = usize::from(!me.zone.is_town());
        let name = self.tr([Phrase::GuildCitizens, Phrase::GuildWardens][faction]);
        let points = reputation(me)[faction];
        let tier = RENOWN.partition_point(|&goal| goal <= points);
        let from = tier.checked_sub(1).map_or(0, |i| RENOWN[i]);
        let goal = RENOWN.get(tier).copied().unwrap_or(from);
        let row = self.node(
            frame,
            Node {
                padding: UiRect::horizontal(self.kit.m.px(23.)),
                column_gap: self.kit.m.px(18.),
                align_items: AlignItems::Center,
                ..default()
            },
        );
        for (caption, value, total, color) in [
            (self.rpg_xp(me), xp, target, Color::srgb(0.6, 0.36, 0.97)),
            (
                format!("{name}  {} / {goal}", points.min(goal)),
                points - from,
                goal - from,
                Color::srgb(0.16, 0.78, 0.65),
            ),
        ] {
            let lane = self.node(
                row,
                Node {
                    align_items: AlignItems::Center,
                    flex_basis: px_fixed(0.),
                    flex_grow: 1.,
                    column_gap: self.kit.m.px(7.),
                    ..default()
                },
            );
            self.badge(lane, &caption, tokens::INK);
            self.meter(lane, value, total, color, true);
        }
    }

    pub(in crate::hud) fn meter(
        &mut self,
        parent: Entity,
        value: u32,
        total: u32,
        color: Color,
        ticks: bool,
    ) {
        let track = self.node(
            parent,
            Node {
                height: self.kit.m.px(9.),
                flex_grow: f32::from(ticks),
                overflow: Overflow::clip(),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(4.)),
                ..default()
            },
        );
        self.cmd.entity(track).insert((
            BackgroundColor(Color::srgba(0.01, 0.015, 0.03, 0.88)),
            BorderColor::all(tokens::GOLD.with_alpha(0.46)),
        ));
        #[allow(
            clippy::cast_precision_loss,
            reason = "a bar's fill: counts far below 2^24 convert exactly"
        )]
        let percent = if total == 0 {
            100.
        } else {
            100. * value.min(total) as f32 / total as f32
        };
        let fill = self.node(
            track,
            Node {
                width: Val::Percent(percent),
                height: Val::Percent(100.),
                ..default()
            },
        );
        self.cmd
            .entity(fill)
            .insert(BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::percent(color.lighter(0.19), 0.),
                ColorStop::percent(color, 42.),
                ColorStop::percent(color.darker(0.18), 100.),
            ])));
        if ticks {
            for i in 1..10_u8 {
                let tick = self.node(
                    track,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(10. * f32::from(i)),
                        height: Val::Percent(100.),
                        width: px_fixed(1.),
                        ..default()
                    },
                );
                self.cmd
                    .entity(tick)
                    .insert(BackgroundColor(tokens::GOLD.with_alpha(0.68)));
            }
        }
    }
}
