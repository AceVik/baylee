//! Lane "targets", December 2026: "target creature you control deals damage
//! equal to its power to any other target. Then sacrifice it": a second target
//! that may be a player, and the first one kept for a later sentence.

use super::{Params, Tx};

/// "Any other target", as its two spellings say it.
const OTHER: &str = "Any.NotDefinedParentTarget,Player";
/// Sentences behind the one that keeps its target.
const STEPS: usize = 6;

impl Tx<'_> {
    /// "Any other target" behind a first one. What keeps the two apart stays
    /// on the line, for the requirement of the second group.
    pub(super) fn lane_other_target(api: &str, valid: &str, p: &mut Params) -> Option<String> {
        if api != "DealDamage" || p.peek("DamageSource") != Some("ParentTarget") {
            return None;
        }
        match (valid, p.peek("TargetUnique")) {
            ("Any", Some("True")) => {}
            (OTHER, None) => p
                .entries
                .push(("TargetUnique".to_string(), "True".to_string())),
            _ => return None,
        }
        Some("TargetSpec::AnyTarget".to_string())
    }

    /// Whether the line keeps its one target only for "then sacrifice it".
    /// What was kept belongs to one ability, whose readers start by letting go
    /// of it.
    pub(super) fn lane_keeps_its_target(&mut self, api: &str, p: &mut Params) {
        // "Choose target opponent": the target is the choice, and the players
        // it is made from stand in `ValidTgts$`.
        if api == "TargetOnly"
            && p.peek("Choices") == Some("Player")
            && matches!(p.peek("ValidTgts"), Some("Player" | "Opponent"))
        {
            p.take("Choices");
        }
        if api != "TargetOnly"
            || p.peek("RememberObjects") != Some("ThisTargetedCard")
            || p.has("TargetMin")
            || p.has("TargetMax")
            || p.peek("ValidTgts").is_none_or(names_a_player)
        {
            return;
        }
        let mut next = p.peek("SubAbility").map(str::to_string);
        for _ in 0..STEPS {
            let Some((api, line)) = next
                .and_then(|name| self.svars.get(name.trim()))
                .and_then(|body| Params::parse(body))
            else {
                return;
            };
            if api == "SacrificeAll" && line.peek("Defined") == Some("Remembered") {
                self.keeps_target = true;
                p.take("RememberObjects");
                return;
            }
            if ["RememberObjects", "RememberTargets", "Defined"]
                .iter()
                .any(|key| line.has(key))
            {
                return;
            }
            next = line.peek("SubAbility").map(str::to_string);
        }
    }

    /// "Then sacrifice it", of the target a line in front kept: the first one,
    /// though a second has been named since.
    pub(super) fn lane_sacrifices_kept(&self, defined: Option<&str>) -> bool {
        defined == Some("Remembered") && self.keeps_target
    }
}

/// Whether a target of these words may be a player, whom nobody sacrifices.
fn names_a_player(valid: &str) -> bool {
    valid.split(',').any(|one| {
        let noun = one.split('.').next().unwrap_or(one).trim();
        matches!(noun, "Any" | "Player" | "Opponent" | "You")
    })
}
