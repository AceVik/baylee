//! Mindleech Mass — {5}{U}{B}{B} — Creature — Horror
//! Oracle: Trample
//! Oracle: Whenever this creature deals combat damage to a player, you may look at that player's hand. If you do, you may cast a spell from among those cards without paying its mana cost.
//! Set: RVR #201 — Ravnica Remastered | Scryfall ID: 88df246f-708b-4fbb-94e4-6df9471e626e | Oracle ID: facc2d6f-3f28-4b87-b643-44fdf939a2b5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MINDLEECH_MASS,
    oracle_id = "facc2d6f-3f28-4b87-b643-44fdf939a2b5",
    scryfall_id = "88df246f-708b-4fbb-94e4-6df9471e626e",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRAMPLE,
    faces = &[face!(
        name = "Mindleech Mass",
        mana_cost = mana!("{5}{U}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HORROR],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[Effect::MayDo {
            effects: &[
                Effect::LookAtRandomFromHand {
                    who: PlayerRel::DamagedPlayer,
                    count: Amount::Fixed(255)
                },
                Effect::Play {
                    source: PlaySource::Zone {
                        zone: ZoneRef::Hand,
                        owner: PlayerRel::DamagedPlayer
                    },
                    filter: &Filter::NONLAND,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::WithoutPayingManaCost,
                    cast_only: true,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }
            ]
        }]
    ),],
);
