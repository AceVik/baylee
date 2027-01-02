//! Kargan Intimidator as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::COWARD),
]);

static TARGET2: Filter = Filter::HasSubtype(subtypes::creature::WARRIOR);

card!(
    index = index::KARGAN_INTIMIDATOR,
    oracle_id = "045bf1fd-f375-47a0-9983-7e2ebfed7854",
    scryfall_id = "abfedc47-6010-4c27-b9df-2df1689c3ccf",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kargan Intimidator",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::WARRIOR)
            ]),
            Modifier::CantBeBlockedBy(&BLOCKER1)
        ),
        modal_activated!(
            cost!("{1}"),
            &[
                mode!(&[Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }]),
                mode!(
                    &[Effect::continuous(
                        &Filter::This,
                        Modifier::ReplaceCreatureTypes(subtypes::creature::COWARD),
                        Duration::UntilEndOfTurn
                    )],
                    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
                ),
                mode!(
                    &[Effect::PumpTarget {
                        power: Amount::Fixed(0),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::TRAMPLE,
                        duration: Duration::UntilEndOfTurn
                    }],
                    targets = Some(TargetReq::one(TargetSpec::Object(&TARGET2)))
                )
            ],
            limit = ActivationLimit::EachModeOncePerTurn
        ),
    ],
);
