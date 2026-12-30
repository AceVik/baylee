//! Salt Vampire as rules revision 8 holds it: The chooser saw only eligible
//! cards from the opponent's hand. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SALT_VAMPIRE,
    oracle_id = "31c7453e-33b8-4eb6-abac-28cdb35fb993",
    scryfall_id = "78faba81-01a3-489f-927e-1adaa8fe4436",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::LIFELINK,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Salt Vampire",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::VAMPIRE,
            subtypes::creature::SHAPESHIFTER
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Hand(PlayerRel::Chosen),
            filter: &Filter::NONLAND,
            min: 0,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::Exile,
            not_chosen_movement: ChooseMove::None,
            then: &[Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::Chosen
            }],
            for_unchosen: &[]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
