//! `K:Teamwork:<N>`: "As an additional cost to cast this spell, you may tap
//! any number of creatures you control with total power N or more."
//!
//! It is the optional additional cost of its face (`FaceDef::optional_cost`),
//! so what a card says about "if this spell was cast using teamwork" is what
//! other cards say about their optional cost. The script writes it with words
//! of its own; [`in_known_words`] writes them as the older readers know them,
//! and only on a face that has the keyword.

use super::{CardScript, Params, Tx};

const PRESENT: &str = "ConditionPresent$ Card.Self+Teamwork";

/// Rewrites the script's own words for "cast using teamwork" on a face with
/// the keyword.
pub(super) fn in_known_words(script: &mut CardScript) {
    if !script
        .keywords
        .iter()
        .any(|keyword| keyword.starts_with("Teamwork:"))
    {
        return;
    }
    for body in script.svars.values_mut() {
        if let Some(rest) = body.strip_prefix("Count$Teamwork.") {
            *body = format!("Count$OptionalGenericCostPaid.{rest}");
        } else if let Some(known) = condition_in_known_words(body) {
            *body = known;
        }
    }
    for (_, spec) in &mut script.rules {
        if let Some(known) = condition_in_known_words(spec) {
            *spec = known;
        }
    }
}

/// "If this spell was cast using teamwork" on one line, asked of the spell on
/// the stack. `None` for a line that does not ask it, or asks it in a way this
/// does not know.
fn condition_in_known_words(line: &str) -> Option<String> {
    let parts: Vec<&str> = line.split(" | ").collect();
    if !parts.contains(&PRESENT) || !parts.contains(&"ConditionZone$ Stack") {
        return None;
    }
    let mut paid = "True";
    let mut known = Vec::with_capacity(parts.len());
    for part in parts {
        if part == "ConditionZone$ Stack" {
            continue;
        }
        if part == PRESENT {
            known.push("Condition$ OptionalCost");
            continue;
        }
        match part.strip_prefix("ConditionCompare$ ") {
            None => known.push(part),
            Some("GE1" | "EQ1") => {}
            Some("EQ0") => paid = "False",
            Some(_) => return None,
        }
    }
    let paid = format!("ConditionOptionalPaid$ {paid}");
    known.push(&paid);
    Some(known.join(" | "))
}

impl Tx<'_> {
    /// The keyword line.
    pub(super) fn teamwork(&mut self, rest: &str) -> Option<()> {
        if self.type_line.is_empty() || self.is_land_card_type() {
            return self.deny("`Teamwork` on a land or untyped card".to_string());
        }
        if self.body.optional_cost.is_some() {
            return self.deny("a second optional additional cost on one face".to_string());
        }
        let Some(total) = rest.trim().parse::<u8>().ok().filter(|&total| total > 0) else {
            return self.deny(format!("`Teamwork:{rest}`"));
        };
        let cost = crate::body::cost_literal("", &[format!("Teamwork({total})")]);
        self.body.optional_cost = Some(format!("Some({cost})"));
        self.body.notes.push("teamwork".to_string());
        Some(())
    }

    /// "You may cast this spell as though it had flash if it's cast using
    /// teamwork" (`S: Mode$ CastWithFlash | ValidSA$ Spell.Teamwork`), the
    /// timing a paid optional cost gives. `None` for any other line.
    #[allow(clippy::option_option)] // Not this line, this line refused, this line read.
    pub(super) fn teamwork_flash(&mut self, spec: &str) -> Option<Option<()>> {
        let (mode, mut p) = Params::parse(spec)?;
        if mode != "CastWithFlash" || p.peek("ValidSA") != Some("Spell.Teamwork") {
            return None;
        }
        p.drop_prose();
        let own = p.take("ValidSA").is_some()
            && p.take("ValidCard").as_deref() == Some("Card.Self")
            && p.take("EffectZone").as_deref() == Some("All")
            && p.take("Caster").as_deref() == Some("You")
            && p.first_key().is_none();
        if !own
            || !self
                .body
                .optional_cost
                .as_deref()
                .is_some_and(|cost| cost.contains("Teamwork("))
        {
            return Some(self.deny("`CastWithFlash` for a spell using teamwork".to_string()));
        }
        self.body.optional_cost_grants_flash = true;
        Some(Some(()))
    }
}
