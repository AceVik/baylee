use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, tokens,
};
use baylee_world_protocol::{
    Character,
    rpg::{Attribute, MAX_LEVEL, Progress, TalentEffects, free_budget, xp_for},
};
use bevy::prelude::*;

use super::{Page, Reset, progress};
use crate::{
    input::choice,
    rpg::{attribute_name, life_tenths},
    shell::Canvas,
};

/// Show the resulting total rather than an estimate from the raw score.
/// Several of these numbers also include passives and are capped.
fn outcome(me: &Character, effects: &TalentEffects, attribute: Attribute, lang: Lang) -> String {
    let percent =
        |phrase: Phrase, sign: char, value: u8| format!("{}  {sign}{value} %", phrase.text(lang));
    match attribute {
        Attribute::Vitality => format!("{}  {}", Phrase::GrowthMaximum.text(lang), me.max_life()),
        Attribute::Constitution => {
            Phrase::WorldRpgRecovery.fill(lang, &[&life_tenths(lang, me.regen_tenths())])
        }
        Attribute::Intelligence => percent(Phrase::GrowthCards, '+', effects.card_percent),
        Attribute::Willpower => format!(
            "{}  −{}",
            Phrase::GrowthLoss.text(lang),
            effects.defeat_guard
        ),
        Attribute::Perception => percent(Phrase::GrowthAggro, '−', effects.aggro_percent),
        Attribute::Luck => percent(Phrase::GrowthQuality, '+', effects.luck_percent),
        Attribute::Charisma => percent(Phrase::GrowthDiscount, '−', effects.discount_percent),
        Attribute::Dexterity => percent(Phrase::GrowthSpeed, '+', effects.speed_percent),
    }
}

fn upcoming(me: &Character, lang: Lang) -> String {
    if me.level() >= MAX_LEVEL {
        return String::new();
    }
    let mut next = me.clone();
    next.rpg.xp = xp_for(me.level() + 1);
    let before = me.attributes();
    let after = next.attributes();
    Attribute::ALL
        .into_iter()
        .filter_map(|stat| {
            let add = after[stat.index()].saturating_sub(before[stat.index()]);
            (add > 0).then(|| format!("{} +{add}", attribute_name(stat).text(lang)))
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

impl Canvas<'_, '_, '_> {
    fn spend_point(&mut self, row: Entity, me: &Character, attribute: Attribute, value: u8) {
        let change = Progress::Allocate(attribute);
        let mut next = me.clone();
        if !change.apply(&mut next) {
            return;
        }
        let effects = next.effects();
        let hint = format!(
            "{}  {value} → {}\n{}",
            self.tr(attribute_name(attribute)),
            effects.attributes[attribute.index()],
            outcome(&next, &effects, attribute, self.lang())
        );
        let control = controls::button_compact_squared(
            self.cmd,
            self.kit,
            Some(glyph::PLUS),
            "",
            Weight::Secondary,
            Live::Yes,
            choice(
                "growth-attribute",
                attribute.index() as u8,
                false,
                progress(self.plan, me, change),
            ),
        );
        self.cmd.entity(control).insert(controls::FocusTooltip);
        controls::attach_tooltip(self.cmd, control, self.kit, &hint);
        self.cmd.entity(row).add_child(control);
    }

    pub(super) fn growth_attributes(&mut self, pane: Entity, me: &Character, page: Page) {
        let budget = free_budget(me.level());
        let spent = me.rpg.allocated.iter().sum::<u8>();
        let available = budget.saturating_sub(spent);
        self.section(pane, self.tr(Phrase::WorldRpgAttributes), "");
        self.bold(
            pane,
            &format!("{}  ·  {available}", self.tr(Phrase::GrowthAttributePoints)),
            if available == 0 {
                tokens::SILVER
            } else {
                tokens::GAIN
            },
        );
        let effects = me.effects();
        for attr in Attribute::ALL {
            if attr == Attribute::Perception {
                self.rule(pane);
            }
            let row = self.row(pane, 8.);
            let text = self.column(row, 1.);
            self.bold(text, self.tr(attribute_name(attr)), tokens::INK);
            self.note(
                text,
                &outcome(me, &effects, attr, self.lang()),
                tokens::SILVER,
            );
            let added = me.rpg.allocated[attr.index()];
            if added > 0 {
                self.badge(row, &format!("+{added}"), tokens::GAIN);
            }
            let value = effects.attributes[attr.index()];
            self.badge(row, &value.to_string(), tokens::GOLD);
            if available > 0 {
                self.spend_point(row, me, attr, value);
            }
        }
        if spent > 0 {
            self.reset_link(pane, me, page, Reset::Attributes);
        }
        if me.level() < MAX_LEVEL {
            let next = upcoming(me, self.lang());
            self.section(pane, self.tr(Phrase::GrowthNext), "");
            self.note(pane, &next, tokens::GAIN);
        }
        if me.current_life() < me.max_life() {
            self.rule(pane);
            self.note(pane, self.tr(Phrase::GrowthTown), tokens::SILVER);
        }
    }
}
