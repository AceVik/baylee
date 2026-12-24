//! "Put it into your hand or graveyard" (Dark Tutor): the hand is where a card
//! is cast from, so it goes there unless this seat has a way to get it onto
//! the battlefield out of the graveyard long before it could be cast.

use baylee_cards_dsl::{AbilityDef, Effect, PlayerRel, TargetSpec, ZoneRef};
use baylee_core::ids::ObjectId;
use baylee_core::types::TypeSet;
use baylee_view::{HandObject, PlayerView, PublicObject};

use crate::HeuristicAgent;

impl HeuristicAgent {
    /// Whether the card `id` is worth more in this seat's graveyard than in
    /// its hand: a creature out of reach of the lands, and a spell in hand
    /// within their reach that puts it onto the battlefield.
    pub(super) fn better_buried(&self, view: &PlayerView, id: ObjectId) -> bool {
        let lands = view
            .battlefield_of(view.seat)
            .filter(|it| it.types.contains(TypeSet::LAND))
            .count();
        // With the land of the next turn.
        let reach = u32::try_from(lands).unwrap_or(u32::MAX).saturating_add(1);
        view.object(id).is_some_and(|card| {
            card.types.contains(TypeSet::CREATURE)
                && card.mana_value > reach
                && view.hand.iter().any(|spell| {
                    spell.id != id && spell.mana_value <= reach && self.returns(view, spell, card)
                })
        })
    }

    /// Whether the spell `spell` may put `card` from this seat's graveyard
    /// onto the battlefield, under its own control.
    fn returns(&self, view: &PlayerView, spell: &HandObject, card: &PublicObject) -> bool {
        let abilities = baylee_cards::by_index(spell.card.index).map_or(&[][..], |def| {
            def.abilities_for_face(usize::from(spell.card.face))
        });
        abilities.iter().any(|ability| {
            let AbilityDef::Spell { effects, .. } = ability else {
                return false;
            };
            let mut found = false;
            Effect::walk(effects, &mut 0, &mut |effect| {
                if let Effect::GraveyardToBattlefield {
                    target:
                        TargetSpec::CardInGraveyard(filter, PlayerRel::You | PlayerRel::EachPlayer),
                    ..
                } = effect
                {
                    found |= self.filter_matches(filter, view, card, ZoneRef::Graveyard, None)
                        == Some(true);
                }
            });
            found
        })
    }
}
