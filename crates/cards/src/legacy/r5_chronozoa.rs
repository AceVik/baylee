//! Chronozoa as rules revision 5 holds it: the token
//! copies the card in the graveyard and not the creature as it died. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::This,
    Filter::Not(&Filter::CountersAtLeast(CounterKind::Time, 1)),
]);

card!(
    index = index::CHRONOZOA,
    oracle_id = "29ccf76e-dfa3-4144-8ec2-6d56ae0bfa9e",
    scryfall_id = "a77c1ac0-5548-42b0-aa46-d532b3518632",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Chronozoa",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ILLUSION],
        power = Some(3),
        toughness = Some(3),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::Time,
            amount: Amount::Fixed(3)
        }],
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::RemoveCounterSelf {
                kind: CounterKind::Time,
                n: 1
            }],
            condition = Some(Condition::CountersOnSelf(CounterKind::Time, 1))
        ),
        triggered!(
            Trigger::LastCounterRemoved {
                kind: CounterKind::Time,
                by: None
            },
            &[Effect::SacrificeSelf]
        ),
        triggered!(
            Trigger::Dies(&TRIGGER1),
            &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(2),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
            }]
        ),
    ],
);
