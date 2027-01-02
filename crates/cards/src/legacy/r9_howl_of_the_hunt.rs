//! Howl of the Hunt as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::WOLF),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::WEREWOLF),
    ]),
]);

card!(
    index = index::HOWL_OF_THE_HUNT,
    oracle_id = "22fe038e-033e-4632-a0d7-116492cded83",
    scryfall_id = "7a48a42e-5cc5-4f9a-8745-99936f4cae5f",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Howl of the Hunt",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::UntapAll {
                filter: &Filter::AttachedToBySource
            }],
            condition = Some(Condition::AttachedMatches(&CHECK1))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(2, 2)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::VIGILANCE)
        ),
    ],
);
