//! "Whenever you attack with exactly two creatures": the trigger, and an
//! observer over those creatures for the rest of the combat.

use super::{CardScript, Chain, Params, Tx};

const YOURS: &str = "IsPresent$ Creature.attacking+YouCtrl";

/// The script counts the attacking creatures beside the trigger and asks once
/// (`NoResolvingCheck$`), since the number belongs to the event (CR 603.2).
/// Written with the parameter of the mode that says so itself:
/// `ValidAttackersAmount$ EQ<n>`.
pub(super) fn in_known_words(script: &mut CardScript) {
    for (kind, spec) in &mut script.rules {
        if *kind != 'T' || !spec.starts_with("Mode$ AttackersDeclared | ") {
            continue;
        }
        let parts: Vec<&str> = spec.split(" | ").collect();
        let count = parts
            .iter()
            .find_map(|part| part.strip_prefix("PresentCompare$ EQ"))
            .filter(|n| n.parse::<u8>().is_ok_and(|n| n > 0));
        let Some(count) = count else { continue };
        let about_you = parts.contains(&YOURS)
            && parts.contains(&"NoResolvingCheck$ True")
            && parts.contains(&"ValidAttackers$ Creature")
            && !parts.iter().any(|part| {
                part.starts_with("AttackingPlayer$ ") && *part != "AttackingPlayer$ You"
            });
        if !about_you {
            continue;
        }
        let amount = format!("ValidAttackersAmount$ EQ{count}");
        let mut known: Vec<&str> = parts
            .into_iter()
            .filter(|part| {
                *part != YOURS
                    && *part != "NoResolvingCheck$ True"
                    && *part != "AttackingPlayer$ You"
                    && !part.starts_with("PresentCompare$ ")
            })
            .collect();
        known.push("AttackingPlayer$ You");
        known.push(&amount);
        *spec = known.join(" | ");
    }
}

impl Tx<'_> {
    /// `ValidAttackersAmount$ EQ<n>` on a declaration of yours.
    pub(super) fn attack_with_exactly(
        amount: &str,
        valid_attackers: Option<&str>,
    ) -> Option<String> {
        let n: u8 = amount.strip_prefix("EQ")?.parse().ok()?;
        (n > 0
            && matches!(
                valid_attackers,
                None | Some("Creature" | "Creature.YouCtrl")
            ))
        .then(|| format!("Trigger::AttackWithExactly({n})"))
    }

    /// What such a trigger does to "those creatures": a pump of each, and what
    /// follows it.
    pub(super) fn exact_attackers_chain(&mut self, body: &str, chain: &mut Chain) -> Option<()> {
        let (api, p) = Params::parse(body)?;
        if api != "Pump" || p.peek("Defined") != Some("TriggeredAttackers") {
            return None;
        }
        self.wave25c_attackers_at_target_chain(body, false, chain)
    }

    /// What the observer does, with "it" for the creature that dealt the
    /// damage.
    fn watched_damage_body(&mut self, body: &str, mode: String) -> Option<String> {
        let mut inner = Chain::default();
        let saved = (
            std::mem::replace(&mut self.in_delayed, true),
            self.trigger_mode.replace(mode),
            std::mem::replace(&mut self.trigger_is_self, false),
            std::mem::replace(&mut self.damage_trigger_binds_source, true),
            self.block_line.take(),
        );
        let read = self.chain(body, &mut inner);
        (
            self.in_delayed,
            self.trigger_mode,
            self.trigger_is_self,
            self.damage_trigger_binds_source,
            self.block_line,
        ) = saved;
        read?;
        let plain = !inner.effects.is_empty()
            && inner.target.is_none()
            && inner.second_target.is_none()
            && inner.third_target.is_none()
            && !inner.could_add_mana;
        plain.then(|| inner.effects.join(", "))
    }

    /// "Whenever either of those creatures deals combat damage to a player
    /// this combat, …": one observer for each of them, which sees only that
    /// creature as it is now (CR 400.7) and ends with the combat.
    pub(super) fn watched_attackers(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if self.trigger_mode.as_deref() != Some("AttackersDeclaredExactly")
            || p.peek("RememberObjects") != Some("TriggeredAttackers")
        {
            return None;
        }
        let mut own = p.clone();
        own.take("RememberObjects");
        if own.take("Duration").as_deref() != Some("UntilEndOfCombat") {
            return None;
        }
        let watched = own.take("Triggers")?;
        if !own.exhausted() {
            return None;
        }
        let (mode, mut event) = Params::parse(self.svars.get(watched.trim())?)?;
        event.drop_prose();
        let damage = mode == "DamageDone"
            && event.take("ValidSource").as_deref() == Some("Creature.IsRemembered")
            && event.take("ValidTarget").as_deref() == Some("Player")
            && event.take("CombatDamage").as_deref() == Some("True");
        let run = event.take("Execute")?;
        if !damage || !event.exhausted() {
            return None;
        }
        let body = self.svars.get(run.trim())?.clone();
        if body.contains("Remembered") {
            return None;
        }
        let effects = self.watched_damage_body(&body, mode)?;
        *p = own;
        Some(vec![format!(
            "Effect::RepeatEachObject {{ zone: ZoneSel::Battlefield, filter: &Filter::Any, \
             only_found: true, then: &[Effect::RegisterDelayedTrigger {{ \
             when: DelayedTriggerWhen::OnTrigger {{ \
             trigger: &Trigger::DealsCombatDamageToPlayer(&Filter::This), \
             watch: TriggerRemember::EventObject, duration: DelayedDuration::ThisCombat }}, \
             condition: None, targets: None, remember: TriggerRemember::None, \
             effects: &[{effects}] }}] }}"
        )])
    }
}
