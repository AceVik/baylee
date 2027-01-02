//! Dreadhorde Invasion as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ZOMBIE),
    Filter::IsToken,
    Filter::ControlledByYou,
    Filter::PowerAtLeast(6),
]);

card!(
    index = index::DREADHORDE_INVASION,
    oracle_id = "01deabbb-af6a-4998-99a7-35b7cfa9ef77",
    scryfall_id = "9bbfad2d-a3b5-4119-aea4-0793b7a9da88",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dreadhorde Invasion",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::LoseLife {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::You
                },
                Effect::Amass {
                    token: &generated_tokens::ZOMBIE_ARMY_0_0_BLACK,
                    subtype: subtypes::creature::ZOMBIE,
                    amount: Amount::Fixed(1)
                }
            ]
        ),
        triggered!(
            Trigger::Attacks(&TRIGGER1),
            &[Effect::PumpFilter {
                filter: &Filter::Reference,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::LIFELINK,
                duration: Duration::UntilEndOfTurn
            }]
        ),
    ],
);
