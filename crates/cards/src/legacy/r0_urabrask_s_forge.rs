//! Urabrask's Forge as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::URABRASK_S_FORGE,
    oracle_id = "7c4b2203-a937-4d91-8e39-2283fe686b45",
    scryfall_id = "68f9f9d8-9ea0-4608-a79c-a09a87918186",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Urabrask's Forge",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[
            Effect::AddCounter {
                kind: counters::OIL,
                amount: Amount::Fixed(1)
            },
            Effect::CreateTokenSized {
                token: &generated_tokens::PHYREXIAN_HORROR_X_1_RED_HASTE_TRAMPLE,
                amount: Amount::Fixed(1),
                power: Amount::CountersOnSource(counters::OIL),
                toughness: Amount::Fixed(1),
                who: PlayerRel::You,
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            },
            Effect::AtNextEndStepForCreatedTokens {
                effects: &[Effect::SacrificeEvent]
            }
        ]
    ),],
);
