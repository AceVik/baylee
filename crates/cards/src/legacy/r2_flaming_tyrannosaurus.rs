//! Flaming Tyrannosaurus as rules revision 2 holds it: its +1/+1 counter line
//! followed the ability's target instead of going on the card itself. The
//! reader has written the source since Nurturing Pixie's rule (06.12.2026);
//! this file was not regenerated until the full run of 17.12.2026. Fixed in
//! revision 3 (`COMPAT(rules_revision 3)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::FLAMING_TYRANNOSAURUS,
    oracle_id = "89505f24-6c96-4062-8171-1851f7e7395b",
    scryfall_id = "0bc8ecfd-7388-4725-8c58-bed2cc61400f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Flaming Tyrannosaurus",
        mana_cost = mana!("{5}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&TRIGGER1),
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(3),
                    target: TargetSpec::AnyTarget
                },
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::DealDamage {
                amount: Amount::EventPower,
                target: TargetSpec::Player(PlayerRel::Opponent)
            }]
        ),
    ],
);
