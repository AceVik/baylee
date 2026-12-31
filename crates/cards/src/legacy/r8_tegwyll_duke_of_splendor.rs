//! Tegwyll, Duke of Splendor before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::FAERIE),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::TEGWYLL_DUKE_OF_SPLENDOR,
    oracle_id = "868f0a0a-ca9e-4baf-8295-6b228aa834e5",
    scryfall_id = "03fab911-7bd4-45fa-ba07-cd0e51b0cd95",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::DEATHTOUCH),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tegwyll, Duke of Splendor",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::FAERIE, subtypes::creature::NOBLE],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::FAERIE),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::Dies(&TRIGGER1),
            &[
                Effect::draw(1),
                Effect::LoseLife {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::You
                }
            ]
        ),
    ],
);
