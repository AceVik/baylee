//! Surge Engine as rules revision 9 holds it: "activate only once" is an
//! exhaust ability, which other cards listen for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::Not(&Filter::HasKeyword(KeywordSet::DEFENDER)),
]);

static CHECK2: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::HasColor(ColorSet::from_slice(&[Color::Blue])),
]);

card!(
    index = index::SURGE_ENGINE,
    oracle_id = "864d9db7-34ca-4440-8d6d-096f9eddedd4",
    scryfall_id = "12b9c9c5-e992-4f1c-a779-124176c3aade",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::DEFENDER,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Surge Engine",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[
        activated!(
            cost!("{U}"),
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddKeyword(KeywordSet::UNBLOCKABLE),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::RemoveKeyword(KeywordSet::DEFENDER),
                    Duration::Indefinitely
                )
            ]
        ),
        activated!(
            cost!("{2}{U}"),
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::SetColor(ColorSet::from_slice(&[Color::Blue])),
                    Duration::Indefinitely
                ),
                Effect::continuous(&Filter::This, Modifier::SetPT(5, 4), Duration::Indefinitely)
            ],
            condition = Some(Condition::SourceMatches(&CHECK1))
        ),
        activated!(
            cost!("{4}{U}{U}"),
            &[Effect::draw(3)],
            limit = ActivationLimit::Exhaust,
            condition = Some(Condition::SourceMatches(&CHECK2))
        ),
    ],
);
