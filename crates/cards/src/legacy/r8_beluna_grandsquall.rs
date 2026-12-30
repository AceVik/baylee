//! Beluna Grandsquall // Seek Thrills before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BELUNA_GRANDSQUALL,
    oracle_id = "06374e6d-62fa-4833-81cd-b4d0a35e7365",
    scryfall_id = "3f5acc0d-33a6-476f-95ca-a1ad788334dd",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Beluna Grandsquall",
            mana_cost = mana!("{G}{U}{R}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::GIANT, subtypes::creature::NOBLE],
            power = Some(4),
            toughness = Some(4),
            keywords = KeywordSet::TRAMPLE,
            abilities = &[static_ability!(
                Filter::And(&[Filter::HasAdventure, Filter::ControlledByYou]),
                Modifier::SpellsCostLess(1)
            ),],
        ),
        face!(
            name = "Seek Thrills",
            mana_cost = mana!("{2}{G}{U}{R}"),
            types = TypeSet::INSTANT,
            subtypes = &[subtypes::spell::ADVENTURE],
            abilities = &[spell!(&[Effect::CaptureAffected {
                first: &[Effect::Mill {
                    amount: Amount::Fixed(7),
                    target: PlayerRel::You
                }],
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::HasAdventure,
                    effects: &[Effect::ReturnToHand {
                        target: TargetSpec::EventObject
                    }]
                }]
            }]),],
            adventure = true,
        ),
    ],
);
