//! "At the beginning of the next upkeep, create a token for each creature
//! returned to your hand this way": a delayed trigger that speaks of a number
//! only the resolution that makes it can count (`TriggerRemember::Counting`).

use super::effects::RememberedThisWay;
use super::{Params, Tx};

impl Tx<'_> {
    /// Whether the line behind `p` is such a trigger about what `p` moved. It
    /// says nothing of the targets, so `p` may have any number of them.
    pub(super) fn lane_carried_count_follows(&self, p: &Params) -> bool {
        p.peek("RememberChanged") == Some("True")
            && p.peek("SubAbility")
                .and_then(|next| self.svars.get(next.trim()))
                .and_then(|body| Params::parse(body))
                .is_some_and(|(api, line)| self.carried_count(&api, &line).is_some())
    }

    /// What the trigger's instructions call the number, if `line` makes one
    /// trigger for a step and they use no more of what is remembered.
    fn carried_count(&self, api: &str, line: &Params) -> Option<String> {
        if api != "Effect"
            || line.peek("RememberObjects") != Some("Remembered")
            || line.peek("Duration") != Some("Permanent")
        {
            return None;
        }
        let (mode, trigger) = Params::parse(self.svars.get(line.peek("Triggers")?.trim())?)?;
        let (_, body) = Params::parse(self.svars.get(trigger.peek("Execute")?.trim())?)?;
        if mode != "Phase"
            || body.has("SubAbility")
            || body.entries.iter().any(|(_, v)| v.contains("Remembered"))
        {
            return None;
        }
        body.entries
            .iter()
            .map(|(_, value)| value.trim())
            .find(|value| {
                self.svars
                    .get(*value)
                    .is_some_and(|def| def.trim() == "Remembered$Amount")
            })
            .map(str::to_string)
    }

    /// Reads that line, its `SubAbility$` taken already.
    pub(super) fn lane_carried_count(
        &mut self,
        api: &str,
        line: &mut Params,
        kind: RememberedThisWay,
    ) -> Option<Vec<String>> {
        let named = self.carried_count(api, line)?;
        let (count, false) = self.remembered_this_way_amount(&named, kind)? else {
            return None;
        };
        let (_, mut trigger) = Params::parse(self.svars.get(line.peek("Triggers")?.trim())?)?;
        trigger.drop_prose();
        let outer = self.carried_count.replace(named);
        let made = self.effect_phase_delayed_trigger(
            &mut trigger,
            Some("Permanent"),
            None,
            "TriggerRemember::None",
        );
        self.carried_count = outer;
        let made = made.filter(|effect| effect.contains("Amount::EventAmount"))?;
        for key in ["Triggers", "RememberObjects", "Duration"] {
            line.take(key);
        }
        line.exhausted().then(|| {
            vec![made.replacen(
                "remember: TriggerRemember::None",
                &format!("remember: TriggerRemember::Counting(&{count})"),
                1,
            )]
        })
    }
}
