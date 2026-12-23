//! The ability a card in exile was given: "Exile a card from your hand: Create
//! a copy of this card. You may cast the copy."

use baylee_cards_dsl::{Effect, PlaySource, TargetSpec};
use baylee_core::ids::ObjectId;
use baylee_view::PlayerView;

/// What it is worth to this seat to cast a copy of the exiled card `source`
/// through the ability granted to it under `slot`: more the more the card
/// costs, less the card of the hand it takes. `None` for any other granted
/// ability, and for a copy this seat has not the mana for.
pub(super) fn worth(view: &PlayerView, source: ObjectId, slot: u32) -> Option<i64> {
    let exile = view.exile.get(usize::from(view.seat.get()))?;
    let object = exile.iter().find(|object| object.id == source)?;
    let grant = object.grant(slot)?;
    let grantor = grant.rules?;
    let given = baylee_cards::by_index(grantor.card)?
        .abilities_for_face(usize::from(grantor.face))
        .iter()
        .find_map(baylee_cards::lines::ability_given)?;
    let (_, effects) = super::activated(given)?;
    let copies = |effect: &Effect| {
        matches!(
            effect,
            Effect::Play {
                source: PlaySource::Subject(TargetSpec::ThisObject),
                copy: true,
                ..
            }
        )
    };
    if !effects.iter().any(copies) {
        return None;
    }
    let card = object.card?;
    let face = baylee_cards::by_index(card.index)?
        .faces
        .get(usize::from(card.face))?;
    crate::policy::can_pay(view, &face.mana_cost).then(|| i64::from(face.mana_cost.cmc()) * 60 - 60)
}
