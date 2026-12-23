//! Cemetery Protector — {2}{W}{W} — Creature — Human Soldier
//! Oracle: Flash
//! Oracle: When this creature enters, exile a card from a graveyard.
//! Oracle: Whenever you play a land or cast a spell, if it shares a card type with the exiled card, create a 1/1 white Human creature token.
//! Set: VOW #6 — Innistrad: Crimson Vow | Scryfall ID: c00731eb-69fe-42f3-9919-66a4cdec00f7 | Oracle ID: 34c8fffd-1b23-4f40-ad29-1f0acb519e7e
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "If it shares a card type with the exiled card."
const OF_ITS_TYPE: Condition = Condition::ObjectMatches {
    what: &TargetSpec::EventObject,
    filter: &Filter::Shares(Shared::CardType, SharedWith::ExiledWithSource),
};
const A_HUMAN: &[Effect] = &[Effect::CreateToken {
    token: &generated_tokens::HUMAN_1_1_WHITE,
}];

card!(
    index = index::CEMETERY_PROTECTOR,
    oracle_id = "34c8fffd-1b23-4f40-ad29-1f0acb519e7e",
    scryfall_id = "c00731eb-69fe-42f3-9919-66a4cdec00f7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLASH,
    faces = &[face!(
        name = "Cemetery Protector",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::EachPlayer),
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::ExileLinked,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }]
        ),
        triggered!(
            Trigger::PlaysLand(PlayerRel::You),
            A_HUMAN,
            condition = Some(OF_ITS_TYPE)
        ),
        triggered!(
            Trigger::SpellCast(&Filter::ControlledByYou),
            A_HUMAN,
            condition = Some(OF_ITS_TYPE)
        ),
    ],
);
