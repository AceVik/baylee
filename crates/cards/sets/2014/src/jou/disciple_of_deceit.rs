//! Disciple of Deceit — {U}{B} — Creature — Human Rogue
//! Oracle: Inspired — Whenever this creature becomes untapped, you may discard a nonland card. If you do, search your library for a card with the same mana value as that card, reveal it, put it into your hand, then shuffle.
//! Set: JOU #148 — Journey into Nyx | Scryfall ID: fbfe88fd-9bb9-42af-8134-96fd264b8405 | Oracle ID: 34ace274-8401-4e3c-89cd-75fe2337bf7d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SAME_MANA_VALUE: Filter = Filter::CmcEqualsAmount(&Amount::RememberedManaValue);

card!(
    index = index::DISCIPLE_OF_DECEIT,
    oracle_id = "34ace274-8401-4e3c-89cd-75fe2337bf7d",
    scryfall_id = "fbfe88fd-9bb9-42af-8134-96fd264b8405",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Disciple of Deceit",
        mana_cost = mana!("{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ROGUE],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::BecomesUntapped(&Filter::This),
        &[Effect::CaptureAffected {
            // Chosen first and discarded by the ability: a card discarded as a
            // price would not be remembered.
            first: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Hand(PlayerRel::You),
                filter: &Filter::NONLAND,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::DiscardDefined {
                    cards: DefinedObjects::Found
                }],
                for_unchosen: &[]
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::SearchLibrary {
                    filter: &SAME_MANA_VALUE,
                    finds: &[Find::HAND],
                    optional: false
                }]
            }]
        }]
    ),],
);
