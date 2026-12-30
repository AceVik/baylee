//! Compound Fracture as rules revision 8 holds it: The count included other
//! players' graveyards. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static COUNT1: Filter = Filter::Named("Compound Fracture");

card!(
    index = index::COMPOUND_FRACTURE,
    oracle_id = "1722d6d0-b435-4d4a-af33-21aab2199f6c",
    scryfall_id = "fba3d009-6cd3-4a2a-9154-954812097069",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Compound Fracture",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::NegXFixed(1),
                toughness: Amount::NegXFixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::PumpTarget {
                power: Amount::Negated(&Amount::CountOf {
                    filter: &COUNT1,
                    zone: ZoneSel::GraveyardAll
                }),
                toughness: Amount::Negated(&Amount::CountOf {
                    filter: &COUNT1,
                    zone: ZoneSel::GraveyardAll
                }),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
