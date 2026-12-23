//! Cemetery Gatekeeper — {1}{R} — Creature — Vampire
//! Oracle: First strike
//! Oracle: When this creature enters, exile a card from a graveyard.
//! Oracle: Whenever a player plays a land or casts a spell, if it shares a card type with the exiled card, this creature deals 2 damage to that player.
//! Set: VOW #148 — Innistrad: Crimson Vow | Scryfall ID: 457086c4-1b4e-4f79-8f2a-10b16174c8bb | Oracle ID: fa450433-85b0-4f95-bd4e-f141ba036bee
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "If it shares a card type with the exiled card."
const OF_ITS_TYPE: Condition = Condition::ObjectMatches {
    what: &TargetSpec::EventObject,
    filter: &Filter::Shares(Shared::CardType, SharedWith::ExiledWithSource),
};
const TWO_TO_THAT_PLAYER: &[Effect] = &[Effect::DealDamage {
    amount: Amount::Fixed(2),
    target: TargetSpec::Player(PlayerRel::EventPlayer),
}];

card!(
    index = index::CEMETERY_GATEKEEPER,
    oracle_id = "fa450433-85b0-4f95-bd4e-f141ba036bee",
    scryfall_id = "457086c4-1b4e-4f79-8f2a-10b16174c8bb",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FIRST_STRIKE,
    faces = &[face!(
        name = "Cemetery Gatekeeper",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(2),
        toughness = Some(1),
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
            Trigger::PlaysLand(PlayerRel::EachPlayer),
            TWO_TO_THAT_PLAYER,
            condition = Some(OF_ITS_TYPE)
        ),
        triggered!(
            Trigger::SpellCast(&Filter::Any),
            TWO_TO_THAT_PLAYER,
            condition = Some(OF_ITS_TYPE)
        ),
    ],
);
