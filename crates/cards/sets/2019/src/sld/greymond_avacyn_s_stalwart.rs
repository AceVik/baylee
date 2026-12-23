//! Greymond, Avacyn's Stalwart — {2}{W}{W} — Legendary Creature — Human Soldier
//! Oracle: As Greymond, Avacyn's Stalwart enters, choose two abilities from among first strike, vigilance, and lifelink.
//! Oracle: Humans you control have each of the chosen abilities.
//! Oracle: As long as you control four or more Humans, Humans you control get +2/+2.
//! Set: SLX #18 — Universes Within | Scryfall ID: b7848325-c46e-4e63-90d0-c9524380eb63 | Oracle ID: 739a5220-50cd-4148-be58-1bbdeef2954e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static HUMANS_YOU_CONTROL: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

card!(
    index = index::GREYMOND_AVACYN_S_STALWART,
    oracle_id = "739a5220-50cd-4148-be58-1bbdeef2954e",
    scryfall_id = "b7848325-c46e-4e63-90d0-c9524380eb63",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Greymond, Avacyn's Stalwart",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(4),
        // Two of three abilities are one of three pairs.
        enter_modifiers = &[EnterModifier::ChooseMode(&[
            "First strike and vigilance",
            "First strike and lifelink",
            "Vigilance and lifelink",
        ])],
    ),],
    abilities = &[
        static_ability!(
            HUMANS_YOU_CONTROL,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE.union(KeywordSet::VIGILANCE)),
            condition = Some(Condition::ChosenMode(0))
        ),
        static_ability!(
            HUMANS_YOU_CONTROL,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE.union(KeywordSet::LIFELINK)),
            condition = Some(Condition::ChosenMode(1))
        ),
        static_ability!(
            HUMANS_YOU_CONTROL,
            Modifier::AddKeyword(KeywordSet::VIGILANCE.union(KeywordSet::LIFELINK)),
            condition = Some(Condition::ChosenMode(2))
        ),
        static_ability!(
            HUMANS_YOU_CONTROL,
            Modifier::ModifyPT(2, 2),
            condition = Some(Condition::ControlCount(&HUMANS_YOU_CONTROL, 4))
        ),
    ],
);
