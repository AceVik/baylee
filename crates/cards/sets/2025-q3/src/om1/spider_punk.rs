//! Spider-Punk — {1}{R} — Legendary Creature — Spider Human Hero
//! Oracle: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Oracle: Other Spiders you control have riot.
//! Oracle: Spells and abilities can't be countered.
//! Oracle: Damage can't be prevented.
//! Set: SPM #92 — Marvel's Spider-Man | Scryfall ID: 0bd41879-fcd4-4211-9b98-47e7cdba5399 | Oracle ID: 03bf7a90-78c1-4e83-8553-e22d85e49876
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_SPIDERS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SPIDER),
    Filter::ControlledByYou,
    Filter::Another,
]);

card!(
    index = index::SPIDER_PUNK,
    oracle_id = "03bf7a90-78c1-4e83-8553-e22d85e49876",
    scryfall_id = "0bd41879-fcd4-4211-9b98-47e7cdba5399",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::RIOT,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Spider-Punk",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::SPIDER,
            subtypes::creature::HUMAN,
            subtypes::creature::HERO
        ],
        power = Some(2),
        toughness = Some(1)
    )],
    abilities = &[
        static_ability!(OTHER_SPIDERS, Modifier::AddKeyword(KeywordSet::RIOT)),
        static_ability!(
            Filter::Any,
            Modifier::SpellsCantBeCountered {
                who: PlayerRel::EachPlayer,
                filter: &Filter::Any
            }
        ),
        static_ability!(
            Filter::Any,
            Modifier::Rule(StaticRule::AbilitiesCantBeCountered)
        ),
        static_ability!(Filter::Any, Modifier::DamageCantBePrevented)
    ],
);
