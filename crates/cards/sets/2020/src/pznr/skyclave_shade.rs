//! Skyclave Shade — {1}{B} — Creature — Shade
//! Oracle: Kicker {2}{B}
//! Oracle: This creature can't block.
//! Oracle: If this creature was kicked, it enters with two +1/+1 counters on it.
//! Oracle: Landfall — Whenever a land you control enters, if this card is in your graveyard and it's your turn, you may cast it from your graveyard this turn.
//! Set: NCC #260 — New Capenna Commander | Scryfall ID: b4bdcf1d-3387-4e21-9159-9294af1ab0b4 | Oracle ID: 2345b243-ed0d-4556-8017-d533db1fbc74
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SKYCLAVE_SHADE,
    oracle_id = "2345b243-ed0d-4556-8017-d533db1fbc74",
    scryfall_id = "b4bdcf1d-3387-4e21-9159-9294af1ab0b4",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Skyclave Shade",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SHADE],
        power = Some(3),
        toughness = Some(1),
        enter_modifiers = &[EnterModifier::IfKicked {
            index: None,
            counters: 2,
            modifiers: &[]
        }],
        additional_costs = &[cost!("{2}{B}")],
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::CANT_BLOCK)),
        triggered!(
            Trigger::EntersBattlefield(&Filter::YOUR_LAND),
            &[Effect::continuous(
                &Filter::This,
                Modifier::MayCastFromGraveyardTargeted {
                    free: false,
                    exile_instead_of_graveyard: false
                },
                Duration::UntilEndOfTurn
            )],
            zone = TriggerZone::Graveyard,
            condition = Some(Condition::YourTurn)
        ),
    ],
);
