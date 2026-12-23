//! Astor, Bearer of Blades as rules revision 5 holds it: it revealed every card
//! its player only looks at. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DIG1: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
]);

static GRANTED_ACTIVATED_2: AbilityDef = equip!(cost!("{1}"));

static GRANTED_ACTIVATED_3: AbilityDef = crew!(1);

card!(
    index = index::ASTOR_BEARER_OF_BLADES,
    oracle_id = "196962f0-6aff-4198-9e0c-eaf42aeaf147",
    scryfall_id = "40f3a0ba-b917-488b-adbf-60a0d3c58a56",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Astor, Bearer of Blades",
        mana_cost = mana!("{2}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(7),
                reveal_all: true,
                reveal_chosen: false,
                filter: &DIG1,
                min_pick: 0,
                max_pick: 1,
                picked: PeekPickDest::Hand,
                rest: PeekRestDest::BottomOfLibrary { random: true },
                if_picked: &[]
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
                Filter::ControlledByYou
            ]),
            Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_2)
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::artifact::VEHICLE),
                Filter::ControlledByYou
            ]),
            Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_3)
        ),
    ],
);
