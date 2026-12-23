//! Nautiloid Ship — {4} — Artifact — Vehicle
//! Oracle: Flying
//! Oracle: When this Vehicle enters, exile target player's graveyard.
//! Oracle: Whenever this Vehicle deals combat damage to a player, you may put a creature card exiled with this Vehicle onto the battlefield under your control.
//! Oracle: Crew 3
//! Set: CLB #328 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: d4e2f75e-75f3-4255-969f-0eab32f7bd1e | Oracle ID: 613a8774-165e-4cf6-ad43-124f9ffc9980
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::NAUTILOID_SHIP,
    oracle_id = "613a8774-165e-4cf6-ad43-124f9ffc9980",
    scryfall_id = "d4e2f75e-75f3-4255-969f-0eab32f7bd1e",
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Nautiloid Ship",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        crew!(3),
        triggered!(
            Trigger::ETB,
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Graveyard(PlayerRel::Chosen),
                filter: &Filter::Any,
                min: 0,
                max: Amount::Fixed(0),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::ExileLinked,
                then: &[],
                for_unchosen: &[]
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::MayDo {
                effects: &[Effect::ReturnChosenLinkedToBattlefield {
                    filter: &Filter::CREATURE,
                    other_to_hand: false
                }]
            }]
        ),
    ],
);
