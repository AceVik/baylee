//! Academy Wall as rules revision 5 holds it: its "you may" was asked twice,
//! one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::And(&[Filter::HasType(TypeSet::INSTANT), Filter::ControlledByYou]),
    Filter::And(&[Filter::HasType(TypeSet::SORCERY), Filter::ControlledByYou]),
]);

card!(
    index = index::ACADEMY_WALL,
    oracle_id = "0cd77ee1-408c-4c51-ac87-24f4fc50083d",
    scryfall_id = "d2028115-f0de-4e8b-99bc-7369352e1e07",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::DEFENDER,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Academy Wall",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::WALL],
        power = Some(0),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&TRIGGER1),
        &[Effect::MayDo {
            effects: &[Effect::MayDo {
                effects: &[
                    Effect::draw(1),
                    Effect::DiscardForPlayers {
                        who: PlayerRel::You,
                        count: 1
                    }
                ]
            }]
        }],
        once_per_turn = true
    ),],
);
