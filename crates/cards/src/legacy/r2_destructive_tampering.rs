//! Destructive Tampering as rules revision 2 holds it: the definition the
//! reader wrote before reader rules this file had not been regenerated through,
//! until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static EFFECT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING)),
]);

card!(
    index = index::DESTRUCTIVE_TAMPERING,
    oracle_id = "e6ae536a-95c0-495d-98b8-200b3564dd79",
    scryfall_id = "bfe6a3a9-8d62-47c4-a78b-9baa9133a540",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Destructive Tampering",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(
                &[Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT))],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)))
            ),
            mode!(&[Effect::continuous(
                &EFFECT1,
                Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                Duration::UntilEndOfTurn
            )])
        ]
    },],
);
