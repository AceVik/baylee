//! "When you do, …" after an instruction that made tokens or put counters
//! (CR 603.12).
//!
//! The reference counts what the instruction made and creates its reflexive
//! trigger `TriggerAmount$` times, a number written so that it comes out at
//! one: `Remembered$Amount/DivideEvenlyDown.2` after "create two …". The
//! printed sentence triggers once for the instruction (CR 603.12a, "when"
//! and not "whenever"), so a line is read here only where its number and its
//! words both say one; anything else means a trigger for each thing made.
//!
//! "When you do" says nothing where nothing was done, and both halves keep
//! that: the engine arms no trigger that remembers created tokens when there
//! are none, and a trigger after counters waits for the instruction to have
//! put one (the source may have left, or may not take counters).

use super::chains::LineFlags;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// `Token | RememberOriginalTokens$ True` or `PutCounter |
    /// RememberAmount$ True`, together with the `ImmediateTrigger` it leads
    /// to. Reads both lines or claims nothing.
    pub(super) fn when_you_do_chain(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        flags: LineFlags,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        let (flag, counted) = match api {
            "Token" => ("RememberOriginalTokens", "Remembered$Amount"),
            "PutCounter" => ("RememberAmount", "Count$RememberedNumber"),
            _ => return None,
        };
        if p.peek(flag) != Some("True") {
            return None;
        }
        let (next, mut trigger) = Params::parse(self.svars.get(sub.as_deref()?.trim())?)?;
        if next != "ImmediateTrigger" {
            return None;
        }
        let says_when = trigger
            .peek("TriggerDescription")
            .or_else(|| trigger.peek("SpellDescription"))
            .is_some_and(|words| words.trim_start().starts_with("When you do,"));
        trigger.drop_prose();
        let times = trigger.take("TriggerAmount")?;
        let made = Self::things_made(api, p, flags)?;
        // The engine remembers every token of the resolution so far, so an
        // earlier line's token would answer for this one.
        if api == "Token" && chain.effects.iter().any(|e| e.contains("Token")) {
            return self.deny("a reflexive trigger after two token lines".into());
        }
        if !says_when || Self::things_per_trigger(&times, counted) != Some(made) {
            return self.deny(format!(
                "a reflexive trigger `{times}` times after {made} of `{api}`"
            ));
        }

        let after = trigger.take("SubAbility");
        let mut first = p.clone();
        first.take(flag);
        let effects = self.effect_of_inner(api, &mut first, target, flags)?;
        if effects.is_empty() || !first.exhausted() {
            return None;
        }

        let effects = if api == "Token" {
            // One trigger can remember one token: "that token" of a line that
            // makes one, whatever a replacement adds to it.
            let each = trigger.take("RememberEach");
            match trigger.take("RememberObjects").as_deref() {
                None if each.is_none() => {}
                Some("Remembered")
                    if made == 1 && matches!(each.as_deref(), None | Some("True")) => {}
                _ => return self.deny("a reflexive trigger over several created tokens".into()),
            }
            // Remembered even where the trigger never names the token: this
            // is what keeps it from triggering when none was made.
            trigger
                .entries
                .push(("RememberObjects".to_string(), "Remembered".to_string()));
            let made = Chain {
                effects: effects.clone(),
                ..Chain::default()
            };
            let reflexive = self.immediate_trigger(&mut trigger, None, &made, false)?;
            let mut effects = effects;
            effects.push(reflexive);
            effects
        } else {
            if trigger
                .peek("RememberObjects")
                .is_some_and(|what| what.starts_with("Remembered"))
            {
                return self.deny("a reflexive trigger remembering counters".into());
            }
            let reflexive = self.immediate_trigger(&mut trigger, target, chain, false)?;
            vec![format!(
                "Effect::CaptureAffected {{ first: &[{}], then: &[Effect::IfCondition {{ \
                 condition: Condition::AmountCompare {{ left: &Amount::RememberedCount, \
                 op: AmountCmp::AtLeast, right: &Amount::Fixed(1) }}, \
                 then: &[{reflexive}], otherwise: &[] }}] }}",
                effects.join(", ")
            )]
        };
        let after = self.wave29c_consume_remember_cleanup(after)?;
        *p = first;
        *sub = after;
        Some(effects)
    }

    /// How many things the instruction itself makes, before any replacement:
    /// your tokens of all its scripts, or counters of one kind on one object.
    /// `None` where the script leaves the number open, and where it is not
    /// *you* who creates the tokens.
    fn things_made(api: &str, p: &Params, flags: LineFlags) -> Option<u32> {
        let (number, scripts) = if api == "Token" {
            if flags.targets_here || !matches!(p.peek("TokenOwner"), None | Some("You")) {
                return None;
            }
            ("TokenAmount", p.peek("TokenScript")?.split(',').count())
        } else {
            let one_object = if flags.targets_here {
                flags.single_target && !p.has("Defined")
            } else {
                p.peek("Defined") == Some("Self")
            };
            if !one_object || p.peek("CounterType")?.contains(',') {
                return None;
            }
            ("CounterNum", 1)
        };
        let each: u32 = p.peek(number).map_or(Some(1), |n| n.trim().parse().ok())?;
        each.checked_mul(u32::try_from(scripts).ok()?)
            .filter(|&n| n > 0)
    }

    /// The number of things one trigger stands for in a `TriggerAmount$` that
    /// divides what was `counted`, one where it is not divided.
    fn things_per_trigger(times: &str, counted: &str) -> Option<u32> {
        match times.trim().strip_prefix(counted)? {
            "" => Some(1),
            rest => rest.strip_prefix("/DivideEvenlyDown.")?.parse().ok(),
        }
    }
}
