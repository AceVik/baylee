//! Soulherder as rules revision 8 holds it: The optional effect was declined by
//! choosing no target. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

card!(
    index = index::SOULHERDER,
    oracle_id = "92019547-f6db-4ea6-8356-d0a90ace5662",
    scryfall_id = "50bc0f5b-7421-45b9-af85-86dd9821b7d8",
    faces = &[face!(
        name = "Soulherder",
        mana_cost = mana!("{1}{W}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::SPIRIT],
        power = Some(1),
        toughness = Some(1),
    )],
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    coverage = Coverage::Implemented,
    abilities = &[
        triggered!(
            Trigger::ExiledFromBattlefield(&Filter::CREATURE),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You,
            },
            &[Effect::blink_to_owner(TargetSpec::Object(
                &Filter::ANOTHER_CREATURE_YOU_CONTROL
            ))],
            targets = Some(TargetReq {
                spec: TargetSpec::Object(&Filter::ANOTHER_CREATURE_YOU_CONTROL),
                min: 0,
                max: 1,
                count_is_x: false,
                count_is_times_kicked: false,
                distinct_mana_values: false,
                chooser: baylee_cards_dsl::TargetChooser::Controller,
            })
        ),
    ],
);
