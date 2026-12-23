//! Ogre Marauder as rules revision 5 holds it: the sentence it gains is written as
//! a rule about it, which outlives the loss of its abilities from revision 6.
//! A verbatim copy of the definition from before the fix. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::OGRE_MARAUDER,
    oracle_id = "d9dafa31-41ea-4f1c-bc63-ec84b01d57fa",
    scryfall_id = "f083bd50-d171-4e49-b8e6-972802879c24",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ogre Marauder",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::OGRE, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::PlayerMayPayCostOr {
            player: PlayerRel::DefendingPlayer,
            cost: &CostPart::Sacrifice(&Filter::YOUR_CREATURE),
            effect: &Effect::continuous(
                &Filter::This,
                Modifier::AddKeyword(KeywordSet::UNBLOCKABLE),
                Duration::UntilEndOfTurn
            )
        }]
    ),],
);
