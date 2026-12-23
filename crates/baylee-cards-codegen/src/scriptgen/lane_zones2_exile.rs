//! Cards in exile as what a line is about: targets, suspended cards (CR
//! 702.62b) and the counters put on them and taken off.

use super::constants::counter_kind;
use super::{Chain, Params, Tx};

/// The effects of one line for each card in exile that matches `filter`.
fn for_each_exiled(filter: &str, then: &str) -> String {
    format!(
        "Effect::RepeatEachObject {{ zone: ZoneSel::ExileAll, filter: &{filter}, \
         only_found: false, then: &[{then}] }}"
    )
}

impl Tx<'_> {
    /// What can be done to a card in exile: counters, and moving it.
    pub(super) fn zones2_acts_in_exile(api: &str) -> bool {
        matches!(
            api,
            "PutCounter" | "RemoveCounter" | "AddOrRemoveCounter" | "ChangeZone"
        )
    }

    /// `TgtZone$ Exile`, and "target permanent or suspended card" with
    /// `TgtZone$ Battlefield,Exile`: each alternative says its zone.
    pub(super) fn zones2_exile_target(&mut self, valid: &str, zones: &str) -> Option<String> {
        if zones == "Exile" {
            let expr = self.filter_expr_in_zone(valid, true)?;
            let card = self.body.filter_static("EXILED", &expr);
            return Some(format!("TargetSpec::CardInExile(&{card})"));
        }
        let mut permanents = Vec::new();
        let mut cards = Vec::new();
        for alternative in valid.split(',').map(str::trim) {
            let (base, atoms) = alternative.split_once('.').unwrap_or((alternative, ""));
            let atoms: Vec<&str> = atoms.split('+').filter(|atom| !atom.is_empty()).collect();
            let kept: Vec<&str> = atoms
                .iter()
                .copied()
                .filter(|atom| *atom != "inZoneBattlefield")
                .collect();
            if kept.len() < atoms.len() {
                permanents.push(if kept.is_empty() {
                    base.to_string()
                } else {
                    format!("{base}.{}", kept.join("+"))
                });
            } else if atoms.contains(&"suspended") {
                cards.push(alternative);
            } else {
                return self.deny(format!("which zone `{alternative}` is in"));
            }
        }
        if permanents.is_empty() || cards.is_empty() {
            return None;
        }
        let permanent = self.filter_expr(&permanents.join(","))?;
        let card = self.filter_expr_in_zone(&cards.join(","), true)?;
        let permanent = self.body.filter_static("TARGET", &permanent);
        let card = self.body.filter_static("EXILED", &card);
        Some(format!(
            "TargetSpec::ObjectOrCardInExile(&{permanent}, &{card})"
        ))
    }

    /// Remembers whether the trigger being read works from exile, where its
    /// source takes counters like a suspended card and not like a permanent.
    pub(super) fn zones2_trigger_zone(&mut self, zone: &str) {
        self.zones2.from_exile = zone.contains("TriggerZone::Exile");
    }

    /// "Put a time counter on [this card]", said by a card in exile.
    pub(super) fn zones2_time_on_itself(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if !self.zones2.from_exile
            || self.trigger_mode.is_none()
            || p.peek("CounterType") != Some("TIME")
            || p.has("ValidTgts")
            || !matches!(p.peek("Defined"), None | Some("Self"))
        {
            return None;
        }
        p.take("CounterType");
        p.take("Defined");
        let n = self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
        Some(vec![format!(
            "Effect::SuspendCard {{ target: TargetSpec::ThisObject, counters: {n} }}"
        )])
    }

    /// "Remove two time counters from each suspended card", "put two time
    /// counters on each suspended card".
    pub(super) fn zones2_counters_on_exiled(
        &mut self,
        api: &str,
        p: &mut Params,
    ) -> Option<Vec<String>> {
        if p.take("ValidZone").as_deref() != Some("Exile") {
            return None;
        }
        let valid = p.take("ValidCards")?;
        let code = p.take("CounterType")?;
        let n = self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
        let suspended = valid
            .split(',')
            .all(|one| one.split(['.', '+']).any(|atom| atom.trim() == "suspended"));
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let then = if api == "RemoveCounterAll" {
            let Some(kind) = counter_kind(&code) else {
                return self.deny(format!("counter `{code}`"));
            };
            taken_off("Event", &kind, &n)
        } else if code == "TIME" && suspended {
            format!("Effect::SuspendCard {{ target: TargetSpec::EventObject, counters: {n} }}")
        } else {
            return self.deny(format!("`{code}` counters put on `{valid}` in exile"));
        };
        let filter = self.body.filter_static("EXILED", &expr);
        Some(vec![for_each_exiled(&filter, &then)])
    }

    /// "Choose a suspended card you own and remove that many time counters
    /// from it."
    pub(super) fn zones2_counters_off_a_chosen_card(
        &mut self,
        p: &mut Params,
    ) -> Option<Vec<String>> {
        if p.take("ChoiceZone").as_deref() != Some("Exile") {
            return None;
        }
        let valid = p.take("Choices")?;
        let code = p.take("CounterType")?;
        let Some(kind) = counter_kind(&code) else {
            return self.deny(format!("counter `{code}`"));
        };
        let n = self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("EXILED", &expr);
        let then = taken_off("Event", &kind, &n);
        Some(vec![format!(
            "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Exile(PlayerRel::EachPlayer), filter: &{filter}, min: 1, \
             max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::None, \
             not_chosen_movement: ChooseMove::None, then: &[{then}], for_unchosen: &[] }}"
        )])
    }

    /// "You may remove a time counter from it or put another time counter on
    /// it": two offers, the second for who refuses the first. A line with a
    /// target the older rules have not read.
    pub(super) fn zones2_line_with_an_exiled_target(
        &mut self,
        api: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if chain.target.is_some() || self.line_is_gated_on_kicking(&p) {
            return None;
        }
        p.claim_label("ValidTgtsDesc", "ValidTgts");
        let valid = p.take("ValidTgts")?;
        self.chain_target(api, &mut p, &valid, chain, None)?;
        let target = chain.target.clone()?;
        let mut sub = p.take("SubAbility");
        let effects = match api {
            "AddOrRemoveCounter" => {
                if !self
                    .zones2_prints(&["you may remove a time counter from it or put another time"])
                    || p.take("CounterType").as_deref() != Some("TIME")
                    || p.take("CounterNum").as_deref() != Some("1")
                    || p.take("ConditionDefined").as_deref() != Some("Targeted")
                    || p.take("ConditionPresent").as_deref() != Some("Card.counters_GE1_TIME")
                {
                    return None;
                }
                let off = taken_off("Targets", "CounterKind::Time", "Amount::Fixed(1)");
                let on = "Effect::AddCounter { kind: CounterKind::Time, amount: Amount::Fixed(1) }";
                vec![format!(
                    "Effect::IfTargetMatches {{ filter: &Filter::HasCounter(CounterKind::Time), \
                     then: &[Effect::MayDoElse {{ then: &[{off}], \
                     otherwise: &[Effect::MayDo {{ effects: &[{on}] }}] }}] }}"
                )]
            }
            "ChangeZone" if p.take("Destination").as_deref() == Some("Hand") => {
                vec![format!("Effect::bounce({target})")]
            }
            _ => return None,
        };
        let effects = self.wrap_line_condition(api, &mut p, &mut sub, Some(&target), effects)?;
        if !p.exhausted() {
            return None;
        }
        chain.effects.extend(effects);
        self.chain_sub_ability(sub, chain)
    }
}

fn taken_off(subject: &str, kind: &str, n: &str) -> String {
    format!(
        "Effect::RemoveCounters {{ subject: RemoveCounterSubject::{subject}, kind: Some({kind}), \
         count: RemoveCounterCount::Exact({n}) }}"
    )
}
