//! Gisa and Geralf as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GISA_AND_GERALF,
    oracle_id = "20e94d0f-6887-45f8-a137-877011d786c6",
    scryfall_id = "bce9bf8d-4d22-4967-bd9e-27fe444ef3f6",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Gisa and Geralf",
        mana_cost = mana!("{2}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::Mill {
                amount: Amount::Fixed(4),
                target: PlayerRel::You
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::ZOMBIE),
                Filter::OwnedByYou
            ]),
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::Zones(&[ZoneRef::Graveyard]),
                grant_zone_permission: true,
                allow_lands: false,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: true,
                price: AltCastPrice::Normal
            },
            condition = Some(Condition::YourTurn)
        ),
    ],
);
