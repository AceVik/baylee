//! Wayta, Trainer Prodigy as rules revision 2 holds it: the definition the
//! reader wrote before reader rules this file had not been regenerated through,
//! until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::Reference)]);

card!(
    index = index::WAYTA_TRAINER_PRODIGY,
    oracle_id = "e507df33-d150-4b21-8ddb-90799f412dd8",
    scryfall_id = "04f2d7ee-43a4-48e8-af64-d9fad4b9c5f1",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Wayta, Trainer Prodigy",
        mana_cost = mana!("{R}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(1),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            cost!("{2}{G}", TapSelf),
            &[
                Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::Fight {
                    fighter: TargetSlot::First,
                    foe: TargetSlot::Second
                }
            ],
            target = Some(TargetSpec::Object(&Filter::YOUR_CREATURE)),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
            cost_reduction = Some(CostReduction::IfTargetsMatch {
                filter: &Filter::YOUR_CREATURE,
                min_count: 2,
                amount: 2
            })
        ),
        AbilityDef::Replacement(ReplacementRule::TriggerMultiplierMatching {
            source_filter: &Filter::ControlledByYou,
            cause: TriggerCause::DealtDamage(&Filter::YOUR_CREATURE),
            condition: None
        }),
    ],
);
