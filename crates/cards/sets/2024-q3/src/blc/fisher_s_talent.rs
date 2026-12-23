//! Fisher's Talent — {2}{G}{U} — Enchantment — Class
//! Oracle: (Gain the next level as a sorcery to add its ability.)
//! Oracle: At the beginning of your upkeep, look at the top card of your library. You may reveal it if it's a land card. Create a 1/1 blue Fish creature token if you revealed it this way. Then draw a card.
//! Oracle: {G}{U}: Level 2
//! Oracle: If you would create a Fish token, create a 3/3 blue Shark creature token instead.
//! Oracle: {2}{G}{U}: Level 3
//! Oracle: If you would create a Shark token, create an 8/8 blue Octopus creature token instead.
//! Set: BLC #36 — Bloomburrow Commander | Scryfall ID: 47f0e0b9-d137-46ac-a6e4-13a529e30bb5 | Oracle ID: 44ba2aa5-2bf5-4267-ae82-f0daf8f5e3e8
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FISHER_S_TALENT,
    oracle_id = "44ba2aa5-2bf5-4267-ae82-f0daf8f5e3e8",
    scryfall_id = "47f0e0b9-d137-46ac-a6e4-13a529e30bb5",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fisher's Talent",
        mana_cost = mana!("{2}{G}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::CLASS],
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::PeekAndReveal {
                    library: PlayerRel::You,
                    count: Amount::Fixed(1),
                    reveal_all: false,
                    reveal_chosen: true,
                    filter: &Filter::LAND,
                    min_pick: 0,
                    max_pick: 1,
                    picked: PeekPickDest::StayOnTop,
                    rest: PeekRestDest::StayInOrder,
                    if_picked: &[Effect::CreateToken {
                        token: &generated_tokens::FISH_1_1_BLUE
                    }]
                },
                Effect::draw(1),
            ]
        ),
        activated!(
            cost!("{G}{U}"),
            &[Effect::SetClassLevel(2)],
            timing = ActivationTiming::SorcerySpeed,
            condition = Some(Condition::ClassLevelExactly(1))
        ),
        AbilityDef::Replacement(ReplacementRule::SubstituteTokenCreation {
            controller_filter: &Filter::ControlledByYou,
            token_filter: &Filter::HasSubtype(subtypes::creature::FISH),
            replacement: &generated_tokens::SHARK_3_3_BLUE,
            condition: Some(Condition::ClassLevelAtLeast(2))
        }),
        activated!(
            cost!("{2}{G}{U}"),
            &[Effect::SetClassLevel(3)],
            timing = ActivationTiming::SorcerySpeed,
            condition = Some(Condition::ClassLevelExactly(2))
        ),
        AbilityDef::Replacement(ReplacementRule::SubstituteTokenCreation {
            controller_filter: &Filter::ControlledByYou,
            token_filter: &Filter::HasSubtype(subtypes::creature::SHARK),
            replacement: &generated_tokens::OCTOPUS_8_8_BLUE,
            condition: Some(Condition::ClassLevelAtLeast(3))
        }),
    ],
);
