//! Katara, Water Tribe's Hope — {2}{W}{U}{U} — Legendary Creature — Human Warrior Ally
//! Oracle: Vigilance
//! Oracle: When Katara enters, create a 1/1 white Ally creature token.
//! Oracle: Waterbend {X}: Creatures you control have base power and toughness X/X until end of turn. X can't be 0. Activate only during your turn. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
//! Set: TLA #231 — Avatar: The Last Airbender | Scryfall ID: 9ec03308-59a2-417a-938f-bdda75080e43 | Oracle ID: 234fb291-0b62-4092-9071-81311c71bd53
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KATARA_WATER_TRIBE_S_HOPE,
    oracle_id = "234fb291-0b62-4092-9071-81311c71bd53",
    scryfall_id = "9ec03308-59a2-417a-938f-bdda75080e43",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Katara, Water Tribe's Hope",
        mana_cost = mana!("{2}{W}{U}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::WARRIOR,
            subtypes::creature::ALLY
        ],
        power = Some(3),
        toughness = Some(3)
    )],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::ALLY_1_1_WHITE
            }]
        ),
        activated!(
            cost!(WaterbendX),
            &[Effect::SetPTFilter {
                filter: &Filter::YOUR_CREATURE,
                power: Amount::X,
                toughness: Amount::X,
                duration: Duration::UntilEndOfTurn
            }],
            condition = Some(Condition::YourTurn),
            x_value = ActivationX::AtLeast(1)
        )
    ],
);
