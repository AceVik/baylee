//! L'Rell, Fierce Visionary as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::Or(&[
    Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]),
    Filter::And(&[Filter::ARTIFACT, Filter::Another, Filter::ControlledByYou]),
]);

card!(
    index = index::L_RELL_FIERCE_VISIONARY,
    oracle_id = "ea684e78-483c-4b89-b184-b2aeede83cc7",
    scryfall_id = "7b06bbb9-7c6d-4889-b55a-1de77c27fd18",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "L'Rell, Fierce Visionary",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::KLINGON, subtypes::creature::WARRIOR],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[
                Effect::CreateToken {
                    token: &generated_tokens::KLINGON_WARRIOR_2_1_RED_HASTE
                },
                Effect::AtNextEndStepForCreatedTokens {
                    effects: &[Effect::SacrificeEvent]
                }
            ]
        ),
        activated!(cost!("{2}", Sacrifice(&COST1)), &[Effect::surveil(1)]),
    ],
);
