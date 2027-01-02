//! Taborax, Hope's Demise as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::IsToken),
    Filter::Another,
    Filter::ControlledByYou,
]);

static COND2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::CLERIC),
]);

card!(
    index = index::TABORAX_HOPE_S_DEMISE,
    oracle_id = "955abada-aba2-41c2-96ff-58e3679ad7e5",
    scryfall_id = "505ffef6-511b-4eca-85e1-195a56004611",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Taborax, Hope's Demise",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DEMON, subtypes::creature::CLERIC],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[Filter::This, Filter::CountersAtLeast(CounterKind::P1P1, 5)]),
            Modifier::AddKeyword(KeywordSet::LIFELINK)
        ),
        triggered!(
            Trigger::Dies(&TRIGGER1),
            &[
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                },
                Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TargetSpec::EventObject,
                        filter: &COND2
                    },
                    then: &[Effect::MayDo {
                        effects: &[
                            Effect::draw(1),
                            Effect::LoseLife {
                                amount: Amount::Fixed(1),
                                target: PlayerRel::You
                            }
                        ]
                    }],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
