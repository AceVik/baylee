//! Lane "targets", December 2026: targets on the stack said by several kinds
//! ("target activated ability, triggered ability, or legendary spell", "target
//! spell or permanent that's red or green").

use super::{Params, Tx};

const SPELL_OR_ABILITY: &str = "Spell,Activated,Triggered";
const ABILITY: &str = "Filter::AbilityFrom(&Filter::Any)";
const ACTIVATED: &str = "Filter::ActivatedAbilityFrom(&Filter::Any)";
const TRIGGERED: &str = "Filter::TriggeredAbilityFrom(&Filter::Any)";

impl Tx<'_> {
    /// "Copy target instant or sorcery spell" without a kind beside it: a card
    /// of either type is a spell wherever it can be copied from.
    pub(super) fn lane_copied_spell(valid: &str, p: &mut Params) {
        let spells = valid.split(',').all(|alternative| {
            let base = alternative.split('.').next().unwrap_or_default().trim();
            matches!(base, "Instant" | "Sorcery")
        });
        if spells && !p.has("TargetType") && !p.has("Defined") {
            (p.entries).push(("TargetType".to_string(), "Spell".to_string()));
        }
    }

    /// A target that is one of several kinds of spell or ability. The line's
    /// `TargetType$` then says plainly that it is either, which is all its
    /// effect asks. `None` leaves every plainer line to its reader.
    pub(super) fn lane_stack_kinds(
        &mut self,
        api: &str,
        valid: &str,
        p: &mut Params,
    ) -> Option<String> {
        if !matches!(api, "Counter" | "CopySpellAbility")
            || !matches!(valid, "Card" | "Card,Emblem" | "Emblem,Card")
            || p.has("TargetValidTargeting")
        {
            return None;
        }
        let raw = p.peek("TargetType")?.to_string();
        let (mut activated, mut triggered, mut spells) = (false, false, Vec::new());
        for kind in raw.split(',').map(str::trim) {
            match kind {
                "Activated" => activated = true,
                "Triggered" => triggered = true,
                "Instant" | "Sorcery" => spells.push(kind.to_string()),
                _ => spells.push(match kind.strip_prefix("Spell.")? {
                    kind @ ("Instant" | "Sorcery") => kind.to_string(),
                    quality @ ("Colorless" | "Legendary" | "nonCreature") => {
                        format!("Card.{quality}")
                    }
                    _ => return None,
                }),
            }
        }
        let abilities = match (activated, triggered) {
            (true, true) => ABILITY.to_string(),
            (true, false) => ACTIVATED.to_string(),
            (false, true) => TRIGGERED.to_string(),
            (false, false) => return None,
        };
        if spells.is_empty() {
            return None;
        }
        let spell = self.filter_expr_in_zone(&spells.join(","), true)?;
        let filter = format!(
            "Filter::Or(&[{abilities}, \
             Filter::And(&[Filter::Not(&{ABILITY}), {spell}])])"
        );
        let name = self.body.filter_static("TARGET", &filter);
        p.take("TargetType");
        (p.entries).push(("TargetType".to_string(), SPELL_OR_ABILITY.to_string()));
        Some(format!("TargetSpec::SpellOrAbility(&{name})"))
    }

    /// "Target spell or permanent that's red or green", where the line says
    /// the same of a spell and of a permanent. No spell is a land, so
    /// "nonland" of the permanent alone says nothing else.
    pub(super) fn lane_spell_or_permanent(&mut self, valid: &str) -> Option<String> {
        let (mut spells, mut permanents) = (Vec::new(), Vec::new());
        let mut nonland = false;
        for alternative in valid.split(',').map(str::trim) {
            let (base, atoms) = alternative.split_once('.')?;
            let mut atoms: Vec<_> = atoms.split('+').collect();
            let count = atoms.len();
            atoms.retain(|atom| *atom != "inZoneStack");
            let on_stack = atoms.len() < count;
            if !on_stack {
                let count = atoms.len();
                atoms.retain(|atom| *atom != "nonLand");
                nonland |= atoms.len() < count;
            }
            match (base, on_stack) {
                ("Card", true) => spells.push(atoms.join("+")),
                ("Permanent", false) => permanents.push(atoms.join("+")),
                _ => return None,
            }
        }
        spells.sort();
        permanents.sort();
        if spells != permanents || spells.is_empty() || nonland && spells.len() > 1 {
            return None;
        }
        let nonland = if nonland { "+nonLand" } else { "" };
        let said: Vec<_> = spells
            .iter()
            .map(|quality| format!("Card.{quality}{nonland}"))
            .collect();
        let expr = self.filter_expr_in_zone(&said.join(","), true)?;
        let name = self.body.filter_static("TARGET", &expr);
        Some(format!("TargetSpec::StackOrBattlefield(&{name})"))
    }

    /// "If that creature is attacking" with the target named inside the filter:
    /// the same words as a `ConditionDefined$ Targeted` beside it.
    pub(super) fn lane_targeted_condition(p: &mut Params) {
        if p.has("ConditionDefined") {
            return;
        }
        if let Some(plain) = p.peek("ConditionPresent").and_then(without_targeted) {
            p.take("ConditionPresent");
            (p.entries).push(("ConditionPresent".to_string(), plain));
            (p.entries).push(("ConditionDefined".to_string(), "Targeted".to_string()));
        }
    }

    /// "If that creature's power is 2 or less or if you control another
    /// Lizard": a count of the target and of others, asked for at least one.
    pub(super) fn lane_targeted_or(
        &mut self,
        var: &str,
        cmp: &str,
        target: Option<&str>,
    ) -> Option<String> {
        if cmp.trim() != "GE1" || !target?.starts_with("TargetSpec::Object(") {
            return None;
        }
        let count = self.svars.get(var.trim())?.trim();
        let (valid, other) = count.strip_prefix("Count$Valid ")?.split_once("/Plus.")?;
        let (plain, other) = (without_targeted(valid)?, other.to_string());
        let expr = self.filter_expr(&plain)?;
        let filter = self.body.filter_static("COND", &expr);
        let others = self.svar_condition(&other, "GE1")?;
        Some(format!(
            "Condition::Any(&[Condition::ObjectMatches {{ what: \
             &TargetSpec::Object(&Filter::Any), filter: &{filter} }}, {others}])"
        ))
    }

    /// "Each white or blue creature that player controls", of a player
    /// targeted before. Not on a card that gathers its damage: what it deals
    /// to the player and to the creatures is dealt at once.
    pub(super) fn lane_targeted_players_cards(&mut self, valid: &str) -> Option<String> {
        if self.current_single_player_rel != Some("PlayerRel::Chosen")
            || self
                .svars
                .values()
                .any(|body| body.contains("DamageResolve"))
        {
            return None;
        }
        let plain =
            Self::strip_remembered_ctrl_or_own(valid, "TargetedPlayerCtrl", "TargetedPlayerCtrl")?;
        let expr = self.filter_expr(&plain)?;
        Some(format!(
            "Filter::And(&[{expr}, Filter::ControlledBy(PlayerRel::Chosen)])"
        ))
    }
}

/// `valid` without the word that it is the target, where it is one filter
/// that says so.
fn without_targeted(valid: &str) -> Option<String> {
    let (base, atoms) = valid.split_once('.')?;
    let kept: Vec<_> = atoms.split('+').filter(|a| *a != "targetedBy").collect();
    if valid.contains(',') || kept.is_empty() || kept.len() == atoms.split('+').count() {
        return None;
    }
    Some(format!("{base}.{}", kept.join("+")))
}
