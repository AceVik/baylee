//! Lane "targets", December 2026: "target spell that targets you", "target
//! spell or ability that targets only this creature", and a change of its
//! target to a kind of its own.

use super::{Params, Tx};

const ALONE: &str = "Filter::WithSingleTarget";

impl Tx<'_> {
    /// What a spell or ability has to target, where the alternatives are
    /// players or permanents, of whatever controller. `None` is a word this
    /// does not know; nothing else is said about it here.
    pub(super) fn lane_aimed_at(&mut self, raw: &str) -> Option<String> {
        let mut any = Vec::new();
        for alternative in raw.split(',').map(str::trim) {
            any.push(match alternative {
                "You" => "Filter::TargetsPlayer(PlayerRel::You)".to_string(),
                "Player" => "Filter::TargetsPlayer(PlayerRel::EachPlayer)".to_string(),
                "Opponent" => "Filter::TargetsPlayer(PlayerRel::Opponent)".to_string(),
                "Card.Self" => "Filter::TargetsPermanent(&Filter::This)".to_string(),
                _ => {
                    let (base, atoms) = alternative.split_once('.')?;
                    let kept: Vec<_> = atoms
                        .split('+')
                        .filter(|a| !matches!(*a, "inRealZoneBattlefield" | "inZoneBattlefield"))
                        .collect();
                    // A card in a graveyard may be a target, too: only a line
                    // that says where the permanent is has said enough.
                    if kept.len() == atoms.split('+').count() {
                        return None;
                    }
                    let wanted = if kept.is_empty() {
                        base.to_string()
                    } else {
                        format!("{base}.{}", kept.join("+"))
                    };
                    let filter = self.filter_expr(&wanted)?;
                    let filter = self.body.filter_static("AIMED", &filter);
                    format!("Filter::TargetsPermanent(&{filter})")
                }
            });
        }
        Some(match any.as_slice() {
            [only] => only.clone(),
            several => format!("Filter::Or(&[{}])", several.join(", ")),
        })
    }

    /// Whether the line's target is a spell or ability by what it targets.
    pub(super) fn lane_aimed(api: &str, p: &Params) -> bool {
        matches!(api, "CopySpellAbility" | "ChangeTargets")
            && (p.has("TargetValidTargeting")
                || p.peek("TargetType")
                    .is_some_and(|kind| kind.ends_with("+IsTargeting Self")))
    }

    /// The target of such a line. `TargetType$` stays for its effect.
    pub(super) fn lane_aimed_target(&mut self, valid: &str, p: &mut Params) -> Option<String> {
        let kind = p.peek("TargetType")?.trim().to_string();
        let (kind, itself) = match kind.strip_suffix("+IsTargeting Self") {
            Some(kind) => (kind.to_string(), Some("Card.Self".to_string())),
            None => (kind, None),
        };
        let (wrapper, alone) = match kind.as_str() {
            "Spell" => ("Spell", false),
            "Spell.numTargets EQ1" | "Spell.singleTarget" => ("Spell", true),
            "Spell,Activated,Triggered" | "SpellAbility" => ("SpellOrAbility", false),
            "SpellAbility.numTargets EQ1" | "SpellAbility.singleTarget" => ("SpellOrAbility", true),
            _ => return None,
        };
        let mut parts = Vec::new();
        if !matches!(valid, "Card" | "Card,Emblem" | "Emblem,Card") {
            if wrapper != "Spell" {
                return None;
            }
            parts.push(self.filter_expr_in_zone(valid, true)?);
        }
        if alone {
            parts.push(ALONE.to_string());
        }
        let aimed = p.take("TargetValidTargeting");
        if aimed.is_some() == itself.is_some() {
            return None;
        }
        parts.push(self.lane_aimed_at(&aimed.or(itself)?)?);
        let filter = match parts.as_slice() {
            [only] => only.clone(),
            several => format!("Filter::And(&[{}])", several.join(", ")),
        };
        let name = self.body.filter_static("TARGET", &filter);
        Some(format!("TargetSpec::{wrapper}(&{name})"))
    }

    /// "The new target must be a creature", "if target spell has only one
    /// target and that target is a creature, change that spell's target to
    /// another creature". The target a spell has is never offered as its new
    /// one (CR 115.7a), so "another" is said already.
    pub(super) fn lane_aimed_change(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        single_target: bool,
    ) -> Option<Vec<String>> {
        let to = p.take("TargetRestriction")?;
        let change = match to.trim() {
            "Player" => "Effect::ChangeTargetToPlayer".to_string(),
            kind => {
                let kind = kind.strip_suffix(".Other").unwrap_or(kind);
                let filter = self.filter_expr(kind)?;
                let filter = self.body.filter_static("CHANGED", &filter);
                format!("Effect::ChangeTarget {{ to: &{filter} }}")
            }
        };
        let raw = p.take("TargetType")?;
        let one = raw.contains("singleTarget") || raw.contains("numTargets EQ1");
        let asked = p.take("ConditionTargetValidTargeting");
        let alone = p.take("ConditionTargetsSingleTarget");
        if !single_target || !target?.starts_with("TargetSpec::Spell") || !p.exhausted() {
            return None;
        }
        match (asked, alone.as_deref()) {
            (None, None) if one => Some(vec![change]),
            (Some(asked), Some("True")) if !one => {
                let aimed = self.lane_aimed_at(&asked)?;
                let filter = self
                    .body
                    .filter_static("IF_AIMED", &format!("Filter::And(&[{ALONE}, {aimed}])"));
                Some(vec![format!(
                    "Effect::IfTargetMatches {{ filter: &{filter}, then: &[{change}] }}"
                )])
            }
            _ => None,
        }
    }
}
