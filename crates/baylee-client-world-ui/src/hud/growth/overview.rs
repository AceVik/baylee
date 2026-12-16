use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, tokens};
use baylee_world_protocol::{
    Character, Snapshot,
    rpg::{Progress, level, xp_for},
};
use bevy::prelude::*;

use super::{Page, Preview, progress};
use crate::{
    input::{Action, Panel, button},
    projection::ancestry,
    rpg::life_tenths,
    shell::Canvas,
};

/// The label reports cumulative XP. The bar starts over at each level
/// and stays full on reaching the final threshold.
fn xp_percent(xp: u32) -> u8 {
    let current = level(xp);
    let start = xp_for(current);
    let end = xp_for(current.saturating_add(1));
    if start == end {
        return 100;
    }
    let amount = u64::from(xp - start) * 100;
    (amount / u64::from(end - start)) as u8
}

impl Canvas<'_, '_, '_> {
    pub(super) fn growth_header(
        &mut self,
        pane: Entity,
        view: &Snapshot,
        me: &Character,
        page: Page,
    ) {
        let row = self.row(pane, 14.);
        self.portrait(row, me.appearance.people, 55.);
        let identity = self.column(row, 3.);
        self.title(
            identity,
            if self.plan.is_some() {
                self.tr(Phrase::GrowthPlanTitle)
            } else {
                self.player_name(view)
            },
        );
        let level = Phrase::WorldRpgLevel.fill(self.lang(), &[&me.level().to_string()]);
        let label = format!(
            "{}  ·  {level}  ·  {}",
            self.tr(ancestry(me.appearance.people)),
            self.rpg_xp(me)
        );
        self.note(identity, &label, tokens::GOLD);
        self.growth_meter(identity, f32::from(xp_percent(me.rpg.xp)), tokens::GOLD);

        self.build_summary(row, me);
        let health = self.column(row, 3.);
        let life = self.row(health, 7.);
        self.icon(life, glyph::HEART, self.kit.m.text, tokens::DANGER);
        let (current, max) = (me.current_life(), me.max_life());
        let label =
            Phrase::WorldRpgLife.fill(self.lang(), &[&current.to_string(), &max.to_string()]);
        self.badge(life, &label, tokens::INK);
        let regen = life_tenths(self.lang(), me.regen_tenths());
        let rate = Phrase::WorldRpgRecovery.fill(self.lang(), &[&regen]);
        self.note(health, &rate, tokens::GAIN);
        if me.rpg.recovery > 0 {
            let carry = life_tenths(self.lang(), me.rpg.recovery);
            let hint = Phrase::GrowthCarry.fill(self.lang(), &[&carry]);
            self.note(health, &hint, tokens::SILVER);
        }
        let life_percent = 100. * f32::from(current) / f32::from(max);
        self.growth_meter(health, life_percent, tokens::DANGER);
        if self.plan.is_none() && page.accepts(view, me.starter, Progress::Rest) {
            self.compact(
                row,
                glyph::HEART,
                self.tr(Phrase::GrowthRest),
                button("growth-rest", progress(self.plan, me, Progress::Rest)),
            );
        }
        if page.confirm.is_none() {
            let (action, label) = if self.plan.is_some() {
                (Preview::Close, Phrase::GrowthLeavePlan)
            } else {
                (Preview::Start, Phrase::GrowthPlan)
            };
            self.compact(
                row,
                glyph::COMPASS,
                self.tr(label),
                button("growth-plan", Action::Preview(action)),
            );
        }
        if self.plan.is_none() {
            self.compact(
                row,
                glyph::ZONES,
                self.tr(Phrase::WorldBag),
                button("inventory", Action::Open(Panel::Inventory)),
            );
        }
        self.close_icon(row);
        self.movable(pane, row);
        if self.plan.is_some() {
            self.badge(pane, self.tr(Phrase::GrowthPlanHint), tokens::GOLD);
        }
    }

    fn growth_meter(&mut self, parent: Entity, percent: f32, ink: Color) {
        let track = self.node(
            parent,
            Node {
                height: self.kit.m.px(4.),
                ..default()
            },
        );
        self.cmd
            .entity(track)
            .insert(BackgroundColor(tokens::BORDER));
        let fill = self.node(
            track,
            Node {
                width: Val::Percent(percent),
                ..default()
            },
        );
        self.cmd.entity(fill).insert(BackgroundColor(ink));
    }
}

#[test]
fn experience_meter_uses_the_current_interval() {
    use baylee_world_protocol::rpg::MAX_LEVEL;
    let left = xp_for(10);
    let right = xp_for(11);
    assert_eq!(xp_percent(left), 0);
    assert_eq!(xp_percent(u32::midpoint(left, right)), 50);
    assert_eq!(xp_percent(right), 0);
    assert_eq!(xp_percent(xp_for(MAX_LEVEL)), 100);
}
