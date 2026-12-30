//! Rootwise Survivor as rules revision 8 holds it: Survival required the tapped
//! creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

card!(
    index = index::ROOTWISE_SURVIVOR,
    oracle_id = "e42a6880-7ca6-498d-abc9-fb7ccd08b111",
    scryfall_id = "d843c242-088f-4131-9e52-7ee2d0db5e20",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Rootwise Survivor",
        mana_cost = mana!("{3}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SURVIVOR],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        },
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(3)
            },
            Effect::continuous(
                &Filter::This,
                Modifier::AddType(TypeSet::CREATURE),
                Duration::Indefinitely
            ),
            Effect::continuous(
                &Filter::This,
                Modifier::AddSubtype(subtypes::creature::ELEMENTAL),
                Duration::Indefinitely
            ),
            Effect::continuous(&Filter::This, Modifier::SetPT(0, 0), Duration::Indefinitely),
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::HASTE,
                duration: Duration::UntilYourNextTurn
            }
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::YOUR_LAND))),
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
