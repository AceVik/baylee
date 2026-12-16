//! Reward projections use only the hero frozen at admission. The coordinator
//! owns the resulting write and the placement of a hero who must respawn.

use super::{MAX_XP, first_quest_gold};
use crate::{Character, Outcome};

/// At this level advantage, even personal bonuses grant no combat XP.
pub const XP_CUTOFF: u8 = 8;
/// An eliminated member of a victorious party retains one part in five.
pub const ELIMINATION_DIVISOR: u8 = 5;

/// Default enemy level when the world pack supplies only a difficulty tier.
#[must_use]
pub const fn enemy_level(tier: u8) -> u8 {
    match tier {
        1 => 5,
        2 => 10,
        _ => 1,
    }
}

/// Post-encounter world life before any respawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BattleLife {
    /// Zero means the player must respawn.
    pub life: u8,
    /// Tenths of a point towards the next victory's regeneration.
    pub recovery: u8,
}

/// Apply personal bonuses and the encounter multiplier before rounding.
/// Even the largest u32 base fits the intermediate u64 products.
fn adjusted(base: u32, percent: u8, numerator: u8, denominator: u8) -> u32 {
    let reward = u64::from(base) * (100 + u64::from(percent)) * u64::from(numerator);
    let divisor = 100 * u64::from(denominator);
    u32::try_from((reward + divisor / 2) / divisor).unwrap_or(u32::MAX)
}

fn boosted(base: u32, percent: u8) -> u32 {
    adjusted(base, percent, 1, 1)
}

fn scaled_xp(base: u32, hero: u8, enemy: u8, bonus: u8, eliminated: bool) -> u32 {
    if base == 0 || hero.saturating_sub(enemy) >= XP_CUTOFF {
        return 0;
    }
    let (numerator, denominator) = if hero > enemy {
        (XP_CUTOFF - (hero - enemy), XP_CUTOFF)
    } else {
        (10 + (enemy - hero).min(5), 10)
    };
    let share = if eliminated { ELIMINATION_DIVISOR } else { 1 };
    adjusted(base, bonus, numerator, denominator * share).max(1)
}

impl Character {
    /// Gold on this particular quest turn-in, including a one-time grant.
    #[must_use]
    pub fn quest_gold(&self, base: u16) -> u32 {
        let grant = if self.completed.is_empty() {
            first_quest_gold(self.appearance.people)
        } else {
            0
        };
        u32::from(base).saturating_add(grant)
    }

    /// Apply personal bonuses to the authored payout. Flat gear gold comes last.
    #[must_use]
    pub fn victory_gold(&self, base: u16) -> u32 {
        let reward = boosted(u32::from(base), self.effects().fight_gold_percent);
        self.equipped.iter().fold(reward, |gold, item| {
            gold.saturating_add(u32::from(item.gold_bonus()))
        })
    }

    /// Personal XP bonus alone, used for quests regardless of level.
    #[must_use]
    pub fn boosted_xp(&self, base: u32) -> u32 {
        boosted(base, self.effects().xp_percent)
    }

    /// XP earned for winning, evaluated against this hero's level at entry.
    /// Pass false for the ordinary victory preview. Elimination is a separate
    /// fact recorded by the engine, independent of the seat's ending life.
    #[must_use]
    pub fn encounter_xp(&self, base: u32, enemy: u8, eliminated: bool) -> u32 {
        scaled_xp(
            base,
            self.level(),
            enemy,
            self.effects().xp_percent,
            eliminated,
        )
        .min(MAX_XP.saturating_sub(self.rpg.xp))
    }

    /// Evaluate the trusted terminal life of one seat. The effective risk
    /// already includes protection for the character entering this encounter.
    /// An eliminated teammate on the winning side returns at one plus recovery.
    #[must_use]
    pub fn battle_life(&self, result: Outcome, final_life: i32, risk: u8) -> BattleLife {
        let entry = self.current_life();
        let retained = u8::try_from(final_life.clamp(1, i32::from(entry))).unwrap_or(entry);
        let after_defeat = entry.saturating_sub(risk);
        let mut recovery = self.rpg.recovery;
        let life = match result {
            Outcome::Victory => {
                // Only net healing above entry counts. Convert 20% to
                // tenths. Bound the excess *before* multiplying, even on
                // an infinite loop. A mythic amulet can raise the cap.
                let cap = self.heal_bonus_cap().saturating_mul(10);
                let excess = final_life
                    .saturating_sub(i32::from(entry))
                    .clamp(0, i32::from(cap));
                let conversion = 20 + i32::from(self.effects().heal_percent);
                let extra = u8::try_from(excess * conversion / 10)
                    .unwrap_or(cap)
                    .min(cap);
                let total = recovery
                    .saturating_add(self.regen_tenths())
                    .saturating_add(extra);
                recovery = total % 10;
                // A close win must never leave the party worse off than conceding.
                retained.saturating_add(total / 10).max(after_defeat)
            }
            Outcome::Defeat => after_defeat,
            Outcome::Draw => retained,
            Outcome::Active | Outcome::Aborted => {
                return BattleLife {
                    life: entry,
                    recovery,
                };
            }
        };
        let maximum = self.max_life();
        BattleLife {
            life: life.min(maximum),
            recovery: if life == 0 || life >= maximum {
                0
            } else {
                recovery
            },
        }
    }
}

#[test]
fn rewards_are_rounded_without_intermediate_overflow() {
    assert_eq!(boosted(7, 8), 8);
    assert_eq!(boosted(6, 8), 6);
    assert_eq!(boosted(5, 10), 6);
    assert_eq!(boosted(u32::MAX, 0), u32::MAX);
    assert_eq!(boosted(u32::MAX, u8::MAX), u32::MAX);
}

#[test]
fn enemy_level_scaling_is_per_hero_and_rounds_once() {
    assert_eq!([0, 1, 2].map(enemy_level), [1, 5, 10]);
    for (hero, xp) in [
        (1, 120),
        (5, 120),
        (6, 112),
        (9, 88),
        (10, 80),
        (11, 70),
        (12, 60),
        (13, 50),
        (14, 40),
        (15, 30),
        (16, 20),
        (17, 10),
        (18, 0),
        (50, 0),
    ] {
        assert_eq!(scaled_xp(80, hero, 10, 0, false), xp);
        assert_eq!(scaled_xp(80, hero, 10, 0, true), (xp + 2) / 5);
    }
    assert_eq!(scaled_xp(45, 1, 2, 10, false), 54);
    assert_eq!(scaled_xp(45, 1, 2, 10, true), 11);
    assert_eq!(scaled_xp(1, 8, 1, 0, true), 1);
    assert_eq!(scaled_xp(1, 9, 1, 100, true), 0);
    assert_eq!(scaled_xp(0, 1, 50, u8::MAX, false), 0);
    assert_eq!(scaled_xp(u32::MAX, 1, 50, u8::MAX, false), u32::MAX);
}
