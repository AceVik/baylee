//! Guardian of the Ages as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::CREATURE, Filter::AttackingYouOrYourPlaneswalker]);

static CHECK2: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::HasKeyword(KeywordSet::DEFENDER),
]);

card!(
    index = index::GUARDIAN_OF_THE_AGES,
    oracle_id = "1bf88f66-b673-4652-981b-3ea5d28f5c29",
    scryfall_id = "c825c138-97de-44b9-8aec-70608ae035b6",
    keywords = KeywordSet::DEFENDER,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Guardian of the Ages",
        mana_cost = mana!("{7}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::GOLEM],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&TRIGGER1),
        &[
            Effect::continuous(
                &Filter::This,
                Modifier::AddKeyword(KeywordSet::TRAMPLE),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::RemoveKeyword(KeywordSet::DEFENDER),
                Duration::Indefinitely
            )
        ],
        condition = Some(Condition::SourceMatches(&CHECK2))
    ),],
);
