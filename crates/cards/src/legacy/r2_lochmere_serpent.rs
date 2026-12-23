//! Lochmere Serpent as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::land::ISLAND),
    Filter::ControlledByYou,
]);

static COST2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::land::SWAMP),
    Filter::ControlledByYou,
]);

card!(
    index = index::LOCHMERE_SERPENT,
    oracle_id = "99422efb-3b44-4025-ad1b-388fc48a669a",
    scryfall_id = "3287beea-747c-4cb6-aea5-051e85c5de8d",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Lochmere Serpent",
        mana_cost = mana!("{4}{U}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SERPENT],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[
        activated!(
            cost!("{U}", Sacrifice(&COST1)),
            &[Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::UNBLOCKABLE,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        activated!(
            cost!("{B}", Sacrifice(&COST2)),
            &[Effect::gain_life(1), Effect::draw(1)]
        ),
        activated!(
            cost!("{U}{B}"),
            &[
                Effect::exile(TargetSpec::CardInGraveyard(
                    &Filter::Any,
                    PlayerRel::Opponent
                )),
                Effect::bounce(TargetSpec::ThisObject)
            ],
            timing = ActivationTiming::SorcerySpeed,
            zone = ActivationZone::Graveyard,
            targets = Some(TargetReq::exactly(
                TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::Opponent),
                5
            ))
        ),
    ],
);
