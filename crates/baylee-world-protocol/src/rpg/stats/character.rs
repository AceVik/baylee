//! Owner projections and realm calculations share these derived values.
//! Keep explicit life separate from the cap so gear changes cannot heal.

use super::{
    Attribute, Attributes, MAX_AGGRO_PERCENT, MAX_SALE_PERCENT, MAX_SPEED_PERCENT, attributes,
    level, max_life, regen_tenths, risk,
};
use crate::{Character, bonus_life, rpg::TalentEffects};
use Attribute::{
    Charisma, Constitution, Dexterity, Intelligence, Luck, Perception, Vitality, Willpower,
};

fn combine(mut effect: TalentEffects, values: Attributes) -> TalentEffects {
    for (attribute, value) in effect.attributes.iter_mut().zip(values) {
        *attribute = attribute.saturating_add(value);
    }
    let stat = |attribute: Attribute| effect.attributes[attribute.index()];
    effect.card_percent = effect
        .card_percent
        .saturating_add(stat(Intelligence).div_ceil(4))
        .min(25);
    effect.defeat_guard = effect.defeat_guard.saturating_add(stat(Willpower) / 16);
    effect.aggro_percent = effect
        .aggro_percent
        .saturating_add(stat(Perception) / 4)
        .min(MAX_AGGRO_PERCENT);
    effect.luck_percent = effect.luck_percent.saturating_add(stat(Luck) / 2).min(25);
    effect.discount_percent = effect
        .discount_percent
        .saturating_add(stat(Charisma) / 4)
        .min(20);
    effect.sale_percent = effect.sale_percent.min(MAX_SALE_PERCENT);
    effect.speed_percent = effect
        .speed_percent
        .saturating_add(stat(Dexterity) / 4)
        .min(MAX_SPEED_PERCENT);
    effect
}

impl Character {
    /// Current level, derived solely from cumulative XP.
    #[must_use]
    pub fn level(&self) -> u8 {
        level(self.rpg.xp)
    }

    fn effects_at(&self, level: u8) -> TalentEffects {
        let people = self.appearance.people;
        let mut effect = self.rpg.talents.effects(people, self.starter);
        for &piece in &self.equipped {
            if let Some((attribute, amount)) = piece.attribute_bonus() {
                let value = &mut effect.attributes[attribute.index()];
                *value = value.saturating_add(amount);
            }
            effect.heal_percent = effect
                .heal_percent
                .saturating_add(piece.heal_bonus_percent());
        }
        combine(effect, attributes(people, level, self.rpg.allocated))
    }

    /// Active deck effects with total attributes and bounded world modifiers.
    #[must_use]
    pub fn effects(&self) -> TalentEffects {
        self.effects_at(self.level())
    }

    /// Current attributes including growth, allocations and passive bonuses.
    #[must_use]
    pub fn attributes(&self) -> Attributes {
        self.effects().attributes
    }

    /// Life cap if the raw equipment bonus changed, e.g. in a comparison.
    #[must_use]
    pub fn max_life_with_equipment(&self, equipment: u8) -> u8 {
        let level = self.level();
        let effect = self.effects_at(level);
        max_life(
            effect.attributes[Vitality.index()],
            level,
            equipment,
            effect.max_life,
        )
    }

    /// Maximum persistent world life with currently equipped items.
    #[must_use]
    pub fn max_life(&self) -> u8 {
        self.max_life_with_equipment(bonus_life(self))
    }

    /// Legacy characters arrive at full life. A lower cap takes effect
    /// immediately, including when previewing an equipment change.
    #[must_use]
    pub fn current_life(&self) -> u8 {
        let cap = self.max_life();
        self.rpg.life.unwrap_or(cap).clamp(1, cap)
    }

    /// Pin life after a transition. A respawn is resolved before this write.
    /// For changes to the cap pass the life from before changing the loadout.
    pub fn set_life(&mut self, life: u8, recovery: u8) {
        let cap = self.max_life();
        let life = life.clamp(1, cap);
        self.rpg.life = Some(life);
        self.rpg.recovery = if life == cap { 0 } else { recovery.min(9) };
    }

    /// Per-victory recovery, excluding personal carry and net healing.
    #[must_use]
    pub fn regen_tenths(&self) -> u8 {
        let effect = self.effects();
        regen_tenths(effect.attributes[Constitution.index()]).saturating_add(effect.regen_tenths)
    }

    /// Apply protection to the enemy's authored penalty, always risking life.
    #[must_use]
    pub fn adjusted_risk(&self, base: u8) -> u8 {
        base.saturating_sub(self.effects().defeat_guard).max(1)
    }

    /// Default world life lost on defeat at this enemy tier.
    #[must_use]
    pub fn risk(&self, tier: u8) -> u8 {
        self.adjusted_risk(risk(tier))
    }
}
