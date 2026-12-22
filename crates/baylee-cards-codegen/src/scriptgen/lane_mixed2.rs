//! Wordings of the lane "mixed2": filters, targets and conditions the card
//! language learnt for the newest sets. Each function answers `None` for a
//! wording that is not its own, so the reader that called it goes on.

use super::{Params, Tx};

/// The atoms of one alternative of a valid-string.
fn atoms(alternative: &str) -> Vec<&str> {
    alternative
        .split(['.', '+'])
        .map(str::trim)
        .filter(|atom| !atom.is_empty())
        .collect()
}

impl Tx<'_> {
    /// One atom of a valid-string no older reader has a filter for.
    pub(super) fn lane_mixed2_atom(&self, atom: &str) -> Option<String> {
        self.lane_mixed2_toughness_atom(atom)
    }

    /// "With toughness less than or equal to the number of Islands you
    /// control", "with toughness less than this creature's toughness".
    fn lane_mixed2_toughness_atom(&self, atom: &str) -> Option<String> {
        let (cmp, var) = atom.strip_prefix("toughness")?.split_at_checked(2)?;
        if var.is_empty() || !var.chars().all(|c| c.is_ascii_alphabetic()) || var == "Chosen" {
            return None;
        }
        let amount = if self.svars.get(var).map(|def| def.trim()) == Some("Count$CardToughness") {
            // A spell's own toughness is nothing a sweep can be measured by.
            if self.on_a_spell {
                return None;
            }
            "Amount::SourceToughness".to_string()
        } else {
            self.dynamic_filter_amount(var, 0)?
        };
        match cmp {
            "LE" => Some(format!("Filter::ToughnessAtMostAmount(&{amount})")),
            "LT" => Some(format!(
                "Filter::Not(&Filter::ToughnessAtLeastAmount(&{amount}))"
            )),
            "GE" => Some(format!("Filter::ToughnessAtLeastAmount(&{amount})")),
            "GT" => Some(format!(
                "Filter::Not(&Filter::ToughnessAtMostAmount(&{amount}))"
            )),
            _ => None,
        }
    }

    /// "Whenever another creature you control enters, if it has greater power
    /// or toughness than this creature": the comparison evolve makes
    /// (CR 702.100c), asked as the ability would trigger and again as it
    /// resolves (CR 603.4), about both creatures as they last were on the
    /// battlefield where one has left.
    ///
    /// The script writes it as two alternatives of the entering creature and
    /// repeats them as a condition of the effect; the trigger keeps what the
    /// alternatives share and the effect loses its condition.
    pub(super) fn lane_mixed2_outgrown_entry(&mut self, p: &mut Params) -> Option<&'static str> {
        if p.peek("Destination") != Some("Battlefield") {
            return None;
        }
        let valid = p.peek("ValidCard")?.to_string();
        let shared = self.lane_mixed2_outgrown(&valid)?;
        if !shared.contains(&"Creature") || !shared.contains(&"Other") {
            return None;
        }
        let line = self.svars.get(p.peek("Execute")?.trim())?;
        let (_, asked) = Params::parse(line)?;
        if asked.has("ConditionSVarCompare") || asked.has("ConditionPresent") {
            return None;
        }
        let check = asked.peek("ConditionCheckSVar")?.to_string();
        let again = self.svars.get(&check)?.trim();
        let again = again.strip_prefix("TriggeredCard$Valid ")?.to_string();
        if self.lane_mixed2_outgrown(&again)? != ["Creature"] {
            return None;
        }
        let shared = shared[0].to_string() + "." + &shared[1..].join("+");
        self.outgrown_check = Some(check);
        for (key, value) in &mut p.entries {
            if key == "ValidCard" {
                value.clone_from(&shared);
            }
        }
        Some("Condition::EvolveFromEvent")
    }

    /// What `<T>+powerGT<Y>,<T>+toughnessGT<Z>` share, where `Y` and `Z` are
    /// the power and the toughness of the card itself.
    fn lane_mixed2_outgrown<'v>(&self, valid: &'v str) -> Option<Vec<&'v str>> {
        let (first, second) = valid.split_once(',')?;
        let without = |alternative: &'v str, stat: &str, own: &str| {
            let (compared, rest): (Vec<_>, Vec<_>) = atoms(alternative)
                .into_iter()
                .partition(|atom| atom.starts_with(stat));
            let [atom] = compared.as_slice() else {
                return None;
            };
            let var = atom.strip_prefix(stat)?;
            (self.svars.get(var).map(|def| def.trim()) == Some(own)).then_some(rest)
        };
        let by_power = without(first, "powerGT", "Count$CardPower")?;
        let by_toughness = without(second, "toughnessGT", "Count$CardToughness")?;
        (by_power == by_toughness).then_some(by_power)
    }
}
