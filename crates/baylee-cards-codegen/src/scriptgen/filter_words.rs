//! Words of a valid-string that came with `Filter::WithAbility` and its
//! neighbours: "with cycling", "with toughness greater than its power",
//! "enchanted by an Aura you control", "with lesser mana value".

use super::Tx;

/// "Enchanted by an Aura you control" and "with another Aura attached to it"
/// say something about the Aura, and a valid-string is split at every `.` and
/// `+`: as one word they stay whole.
const AURAS: [(&str, &str); 2] = [
    ("EnchantedBy Aura.YouCtrl", "wearsYourAura"),
    ("EnchantedBy Aura.Other", "wearsAnotherAura"),
];

/// The valid-string with such words made whole, if it has any.
pub(super) fn aura_words(valid: &str) -> Option<String> {
    if !valid.contains("EnchantedBy Aura.") {
        return None;
    }
    let whole = AURAS
        .iter()
        .fold(valid.to_string(), |said, (from, to)| said.replace(from, to));
    // "An Aura you control and …" would say more about one of the two.
    (!whole.contains("EnchantedBy Aura.")).then_some(whole)
}

impl Tx<'_> {
    /// One word no other reader has a filter for.
    pub(super) fn filter_word(&self, atom: &str, card_zone: bool) -> Option<String> {
        if let Some(number) = atom.strip_prefix("cmcLT") {
            return self.below_a_number(number, card_zone);
        }
        let (negated, name) = atom
            .strip_prefix('!')
            .map_or((false, atom), |rest| (true, rest));
        let ability = |named: &str| format!("Filter::WithAbility(NamedAbility::{named})");
        let filter = match name {
            "withCycling" | "withTypeCycling" => ability("Cycling"),
            "withFlashback" => ability("Flashback"),
            "withDisturb" => ability("Disturb"),
            "withConvoke" | "hasKeywordConvoke" => ability("Convoke"),
            "withCascade" => ability("Cascade"),
            "withMutate" => ability("Mutate"),
            "NoAbilities" => format!("Filter::Not(&{})", ability("Any")),
            "powerLTtoughness" => "Filter::PowerAgainstToughness(AmountCmp::LessThan)".to_string(),
            "equalPT" => "Filter::PowerAgainstToughness(AmountCmp::Equal)".to_string(),
            "wearsYourAura" => self.wears_an_aura("Filter::ControlledByYou")?,
            "wearsAnotherAura" if !self.on_a_spell => self.wears_an_aura("Filter::Another")?,
            _ => {
                let most = name.strip_prefix("totalPT_LE")?.parse::<i16>().ok()?;
                format!("Filter::PowerPlusToughnessAtMost({most})")
            }
        };
        Some(if negated {
            format!("Filter::Not(&{filter})")
        } else {
            filter
        })
    }

    /// What died is asked for the Aura it wore as it died (CR 603.10a), and
    /// the filter sees what is attached now.
    fn wears_an_aura(&self, which: &str) -> Option<String> {
        (self.trigger_mode.as_deref() != Some("ChangesZone")).then(|| {
            format!(
                "Filter::HasAttached(&Filter::And(&[Filter::HasSubtype(\
                 subtypes::enchantment::AURA), {which}]))"
            )
        })
    }

    /// "With lesser mana value", "with mana value less than that": below
    /// nought there is nothing, so it is not "one less or lower".
    fn below_a_number(&self, number: &str, card_zone: bool) -> Option<String> {
        if number.parse::<u32>().is_ok() {
            return None;
        }
        let most = format!("cmcLE{number}");
        let at_most = self
            .worded_atom(&most)
            .or_else(|| self.dynamic_amount_filter_atom(&most, card_zone))?;
        let amount = at_most
            .strip_prefix("Filter::CmcAtMostAmount(")?
            .strip_suffix(')')?;
        Some(format!(
            "Filter::And(&[{at_most}, Filter::Not(&Filter::CmcEqualsAmount({amount}))])"
        ))
    }
}

/// Whether a group that can't block is told by its power or toughness. They
/// are compared as blockers are declared (CR 509.1b), which a keyword, given
/// before they are known, cannot do.
pub(super) fn asks_its_numbers(valid: &str) -> bool {
    valid.contains("power") || valid.contains("toughness")
}
