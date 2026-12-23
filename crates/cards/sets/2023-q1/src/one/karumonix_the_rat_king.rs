//! Karumonix, the Rat King — {1}{B}{B} — Legendary Creature — Phyrexian Rat
//! Oracle: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! Oracle: Other Rats you control have toxic 1.
//! Oracle: When Karumonix enters, look at the top five cards of your library. You may reveal any number of Rat cards from among them and put the revealed cards into your hand. Put the rest on the bottom of your library in a random order.
//! Set: ONE #98 — Phyrexia: All Will Be One | Scryfall ID: f16e282d-8941-46c7-a974-c05b6f73c964 | Oracle ID: c017f54c-e4c0-411e-b8c1-eb20b1b86c56
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static RATS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::RAT),
    Filter::ControlledByYou,
    Filter::Not(&Filter::This),
]);

card!(
    index = index::KARUMONIX_THE_RAT_KING,
    oracle_id = "c017f54c-e4c0-411e-b8c1-eb20b1b86c56",
    scryfall_id = "f16e282d-8941-46c7-a974-c05b6f73c964",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Karumonix, the Rat King",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::RAT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        AbilityDef::Toxic { poison: 1 },
        static_ability!(RATS, Modifier::GrantToxic(1)),
        triggered!(
            Trigger::ETB,
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(5),
                reveal_all: false,
                reveal_chosen: true,
                filter: &Filter::HasSubtype(subtypes::creature::RAT),
                min_pick: 0,
                max_pick: u8::MAX,
                picked: PeekPickDest::Hand,
                rest: PeekRestDest::BottomOfLibrary { random: true },
                if_picked: &[]
            }]
        ),
    ],
);
