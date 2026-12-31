//! Fell Flagship before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FELL_FLAGSHIP,
    oracle_id = "e5afa88a-8bde-47fe-a890-3759f807360f",
    scryfall_id = "2774bdb6-7a02-43c9-9e6f-75d0b09570ca",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Fell Flagship",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        crew!(3),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::PIRATE),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 0)
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::DiscardForPlayers {
                who: PlayerRel::DamagedPlayer,
                count: 1
            }]
        ),
    ],
);
