//! Nullstone Gargoyle before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Condition = Condition::AmountAtLeast(
    Amount::SpellsCastMatchingThisTurn {
        filter: &Filter::NONCREATURE,
        caster: PlayerRel::EachPlayer,
    },
    2,
);

card!(
    index = index::NULLSTONE_GARGOYLE,
    oracle_id = "7b175a33-a05c-49fa-802a-36f7013c892a",
    scryfall_id = "1dc3aa88-2555-4862-a771-e9d5b9eab3ad",
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Nullstone Gargoyle",
        mana_cost = mana!("{9}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::GARGOYLE],
        power = Some(4),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::NONCREATURE),
        &[Effect::CounterEventSpellOrAbility],
        condition = Some(Condition::All(&[
            Condition::AmountAtLeast(
                Amount::SpellsCastMatchingThisTurn {
                    filter: &Filter::NONCREATURE,
                    caster: PlayerRel::EachPlayer
                },
                1
            ),
            Condition::Not(&CHECK1)
        ]))
    ),],
);
