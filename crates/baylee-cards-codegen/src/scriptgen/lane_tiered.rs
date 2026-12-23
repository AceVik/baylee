//! Tiered (CR 702.183a): "Choose one. As an additional cost to cast this
//! spell, pay the cost associated with that mode."

use super::Tx;

impl Tx<'_> {
    /// `K:Tiered`. The keyword says that exactly one mode is chosen and that
    /// each has a cost of its own, which is what the modes carry then
    /// (`SpellMode::additional_cost`): nothing is left to say on the face.
    pub(super) fn lane_tiered_keyword(&mut self) -> Option<()> {
        if !self.is_spell_card_type() || self.type_line.is_empty() || self.tiered {
            return self.deny("`Tiered` where no modal spell prints it once".to_string());
        }
        self.tiered = true;
        self.body.notes.push("tiered".to_string());
        Some(())
    }

    /// A face with tiered has the modes that carry its costs.
    pub(super) fn lane_tiered_has_modes(&self) -> Option<()> {
        if self.tiered
            && !(self.body.abilities.iter())
                .any(|ability| ability.starts_with("AbilityDef::ModalSpell {"))
        {
            return self.deny("`Tiered` without a modal spell".to_string());
        }
        Some(())
    }
}

/// What tripling adds to a power or a toughness: twice what it is (CR 701.11b).
pub(super) fn twice(side: &str) -> String {
    format!("Amount::Times {{ base: &Amount::{side}, factor: 2 }}")
}
