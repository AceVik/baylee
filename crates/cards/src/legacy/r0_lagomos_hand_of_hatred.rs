//! Lagomos, Hand of Hatred as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LAGOMOS_HAND_OF_HATRED,
    oracle_id = "12c98c1e-7e02-473d-b494-ad8a0731fe82",
    scryfall_id = "1a6bb0c2-1e3c-48cd-8f10-49f047e0514c",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Lagomos, Hand of Hatred",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[
                Effect::CreateToken {
                    token: &generated_tokens::ELEMENTAL_2_1_RED_HASTE_TRAMPLE
                },
                Effect::AtNextEndStepForCreatedTokens {
                    effects: &[Effect::SacrificeEvent]
                }
            ]
        ),
        activated!(
            Cost::TAP,
            &[Effect::SearchLibrary {
                filter: &Filter::Any,
                finds: &[Find::HAND],
                optional: false
            }],
            condition = Some(Condition::CreaturesDiedThisTurnAtLeast(5))
        ),
    ],
);
