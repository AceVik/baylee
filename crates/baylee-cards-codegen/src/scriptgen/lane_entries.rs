//! Triggers on what enters from a certain zone, on a source that deals
//! damage to a permanent, on counters a player gets, on creatures blocked by
//! so many others and on exhaust abilities; and "you may remove a counter
//! from this. When you do".

use super::triggers::DamageHeard;
use super::{Params, Tx, counter_kind};

/// "Whenever a source deals damage to this creature": the trigger that knows
/// the source's controller.
pub(super) fn by_a_source(trigger: &str) -> bool {
    trigger.starts_with("Trigger::DamagedBySource {")
}

/// The reflexive trigger `effects`, behind "you may remove a counter from
/// this permanent".
pub(super) fn behind_a_counter(effects: &str, has_targets: bool) -> Option<String> {
    const ALWAYS: &str =
        "Effect::ReflexiveTrigger { when: ReflexiveWhen::Always, once: true, condition: None, ";
    let body = effects.strip_prefix(ALWAYS)?;
    if has_targets || body.contains("Effect::ReflexiveTrigger") || !body.ends_with('}') {
        return None;
    }
    Some(format!(
        "Effect::MayDo {{ effects: &[Effect::RemoveCounters {{ \
         subject: RemoveCounterSubject::Source, kind: None, \
         count: RemoveCounterCount::Exact(Amount::Fixed(1)) }}] }}, \
         Effect::ReflexiveTrigger {{ \
         when: ReflexiveWhen::Number(Amount::ThisWay(ThisWay::CountersRemovedAny)), \
         once: true, condition: None, {body}"
    ))
}

/// Whether a price is one counter of any kind from the permanent itself.
pub(super) fn is_a_counter_of_its_own(cost: &str) -> bool {
    cost.strip_prefix("RemoveAnyCounter<1/Any/")
        .and_then(|rest| rest.strip_suffix('>'))
        .and_then(|rest| rest.split('/').next())
        .is_some_and(|what| matches!(what, "CARDNAME" | "NICKNAME"))
}

impl Tx<'_> {
    /// `ValidTarget$ Card.Self` with no source: any source.
    pub(super) fn damaged_by_a_source_trigger(
        &self,
        p: &Params,
        target: Option<&str>,
        damage: DamageHeard,
    ) -> Option<String> {
        if damage != DamageHeard::Any
            || !matches!(target, Some("Card.Self" | "Creature.Self"))
            || p.has("DamageAmount")
        {
            return None;
        }
        Some(
            "Trigger::DamagedBySource { source: &Filter::Any, recipient: &Filter::This }"
                .to_string(),
        )
    }

    /// "Whenever a creature deals damage to this, …" that goes on to say what
    /// happens to that creature or to its controller: the trigger that knows
    /// each source of the damage. `None` where the effect names neither.
    pub(super) fn damaged_by_such_a_source_trigger(
        &mut self,
        p: &Params,
        source: &str,
        target: Option<&str>,
        damage: DamageHeard,
    ) -> Option<String> {
        let target = target?;
        let one_permanent =
            matches!(target, "Card.Self" | "Creature.Self") || target.ends_with(".EnchantedBy");
        if damage != DamageHeard::Any || !one_permanent || p.has("DamageAmount") {
            return None;
        }
        let effect = self.svars.get(p.peek("Execute")?.trim())?;
        let names = |what: &str| {
            effect
                .split('|')
                .any(|part| part.trim().strip_prefix("Defined$ ").map(str::trim) == Some(what))
        };
        if names("TriggeredSourceLKICopy") || names("TriggeredSource") {
            return self.damage_at_once(Some(source), Some(target), damage.word(), "Source");
        }
        if !names("TriggeredSourceController") {
            return None;
        }
        let source = self.lane_triggers_damage_source(Some(source))?;
        let recipient = self.lane_triggers_filter(target)?;
        Some(format!(
            "Trigger::DamagedBySource {{ source: {source}, recipient: {recipient} }}"
        ))
    }

    /// `ChangesZone` onto the battlefield from this zone.
    pub(super) fn enters_from_trigger(&self, origin: &str, filter: &str) -> Option<String> {
        let from = match origin {
            "Graveyard" => "Graveyard",
            "Exile" => "Exile",
            _ => return self.deny(format!("trigger on a move from {origin} to Battlefield")),
        };
        Some(format!(
            "Trigger::EntersFrom {{ from: ZoneRef::{from}, filter: {filter} }}"
        ))
    }

    /// `CounterAddedOnce` for a player.
    pub(super) fn player_gets_counters_trigger(&self, p: &mut Params) -> Option<String> {
        let refused = || "a `CounterAddedOnce` trigger with no `ValidCard$`".to_string();
        let who = match p.take("ValidPlayer").as_deref() {
            Some("You") => "PlayerRel::You",
            _ => return self.deny(refused()),
        };
        let code = p.take("CounterType").unwrap_or_default();
        if code != "ENERGY" || p.has("ValidSource") || p.has("FirstTime") {
            return self.deny(refused());
        }
        let kind = counter_kind(&code)?;
        Some(format!(
            "Trigger::PlayerGetsCounters {{ who: {who}, kind: {kind} }}"
        ))
    }

    /// `AttackerBlocked` that names both sides, or how many block.
    pub(super) fn blocked_by_at_least_trigger(
        &mut self,
        attacker: Option<&str>,
        blockers: &str,
        p: &mut Params,
    ) -> Option<String> {
        let at_least = match p.take("ValidBlockerAmount").as_deref() {
            None => 1,
            Some(raw) => match raw.strip_prefix("GE").and_then(|n| n.parse::<u8>().ok()) {
                Some(n) if n > 0 => n,
                _ => return self.deny(format!("a creature blocked by `{raw}` others")),
            },
        };
        let attacker = match attacker {
            None => "&Filter::Any".to_string(),
            Some(valid) => self.lane_triggers_filter(valid)?,
        };
        let blockers = self.lane_triggers_filter(blockers)?;
        Some(format!(
            "Trigger::BlockedByAtLeast {{ attacker: {attacker}, blockers: {blockers}, \
             at_least: {at_least} }}"
        ))
    }

    /// `AbilityCast` of an exhaust ability.
    pub(super) fn exhaust_activated_trigger(&self, who: &str, p: &mut Params) -> Option<String> {
        if p.has("ValidCard") {
            return self.deny("an exhaust ability of a certain permanent".to_string());
        }
        p.take("ValidSA");
        Some(format!(
            "Trigger::Performs {{ action: KeywordAction::ActivateExhaust, who: {who}, \
             filter: &Filter::Any }}"
        ))
    }
}
