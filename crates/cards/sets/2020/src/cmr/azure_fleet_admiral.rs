//! Azure Fleet Admiral — {3}{U} — Creature — Human Pirate
//! Oracle: When this creature enters, you become the monarch.
//! Oracle: This creature can't be blocked by creatures the monarch controls.
//! Set: LCC #144 — The Lost Caverns of Ixalan Commander | Scryfall ID: adb04bab-a10a-40da-813e-6afa68956efc | Oracle ID: b39f228f-d146-49c6-bab4-5304e0f742d8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THE_MONARCHS: Filter = Filter::ControllerIs(DefenderIs::Monarch);

card!(
    index = index::AZURE_FLEET_ADMIRAL,
    oracle_id = "b39f228f-d146-49c6-bab4-5304e0f742d8",
    scryfall_id = "adb04bab-a10a-40da-813e-6afa68956efc",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Azure Fleet Admiral",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::PIRATE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::BecomeMonarch(PlayerRel::You)]),
        static_ability!(Filter::This, Modifier::CantBeBlockedBy(&THE_MONARCHS)),
    ],
);
