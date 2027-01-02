//! Burden of Proof as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::AttachedToBySource,
        Filter::Not(&Filter::HasSubtype(subtypes::creature::DETECTIVE)),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::AttachedToBySource,
        Filter::Not(&Filter::ControlledByYou),
    ]),
]);

card!(
    index = index::BURDEN_OF_PROOF,
    oracle_id = "d1767573-713d-4f63-a09d-e94150655093",
    scryfall_id = "4ea29c34-4b55-4170-9120-0a8dda61f2eb",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Burden of Proof",
        mana_cost = mana!("{1}{U}"),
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
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::AttachedToBySource,
                Filter::HasSubtype(subtypes::creature::DETECTIVE),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(2, 2)
        ),
        static_ability!(
            Filter::Or(&[
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::AttachedToBySource,
                    Filter::Not(&Filter::HasSubtype(subtypes::creature::DETECTIVE))
                ]),
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::AttachedToBySource,
                    Filter::Not(&Filter::ControlledByYou)
                ])
            ]),
            Modifier::SetPT(1, 1)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::DETECTIVE)
            ]),
            Modifier::CantBeBlockedBy(&BLOCKER1)
        ),
    ],
);
