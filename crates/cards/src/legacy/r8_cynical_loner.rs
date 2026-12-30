//! Cynical Loner as rules revision 8 holds it: Survival required the tapped
//! creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::GLIMMER),
]);

static CHECK2: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

card!(
    index = index::CYNICAL_LONER,
    oracle_id = "9d5ff568-1c55-4757-94d0-5743ca674bab",
    scryfall_id = "cc93bcb8-778d-491e-877b-e6ad432764cb",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cynical Loner",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SURVIVOR],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::This]),
            Modifier::CantBeBlockedBy(&BLOCKER1)
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::SecondMain,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[Effect::SearchLibrary {
                    filter: &Filter::Any,
                    finds: &[Find::GRAVEYARD],
                    optional: false
                }]
            }],
            condition = Some(Condition::SourceMatches(&CHECK2))
        ),
    ],
);
