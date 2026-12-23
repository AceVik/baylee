//! The card a question names as the one that says something.

use super::GameState;
use baylee_cards_dsl::{AbilityDef, Modifier};
use baylee_core::ids::{AbilityRef, ObjectId};

impl GameState {
    /// Where the static ability `says` of `source` is printed: on the card a
    /// copy copies, and on the card that gave it where a copy has it besides.
    /// `None` for a token's text, which no card prints.
    pub(crate) fn printed_static(&self, source: ObjectId, says: Modifier) -> Option<AbilityRef> {
        let list = self
            .object_or_departed(source)?
            .printed_ability_list(self.bases.as_ref());
        let index = list.abilities.iter().position(
            |ability| matches!(ability, AbilityDef::Static(printed) if printed.modifier == says),
        )?;
        list.entry(index)?.provenance.ability_ref()
    }

    /// The card whose rules text `source` has, for what is a keyword or was
    /// given to it.
    pub(crate) fn card_it_reads(&self, source: ObjectId) -> Option<baylee_core::ids::CardIndex> {
        self.object_or_departed(source)?
            .printed_ability_list(self.bases.as_ref())
            .printed
            .map(crate::object::PrintedFace::card)
    }
}
