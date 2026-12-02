//! Bringer of the Red Dawn — {7}{R}{R} — Creature — Bringer
//! Oracle: You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
//! Oracle: Trample
//! Oracle: At the beginning of your upkeep, you may untap target creature and gain control of it until end of turn. That creature gains haste until end of turn.
//! Set: 5DN #62 — Fifth Dawn | Scryfall ID: 16a58bb1-4c4d-41f2-9c69-d3c3a8a8ab09 | Oracle ID: 2ac11645-1290-4026-af19-e47e59c277b2
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BRINGER_OF_THE_RED_DAWN,
    oracle_id = "2ac11645-1290-4026-af19-e47e59c277b2",
    scryfall_id = "16a58bb1-4c4d-41f2-9c69-d3c3a8a8ab09",
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::White
    ]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Bringer of the Red Dawn",
        mana_cost = mana!("{7}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BRINGER],
        power = Some(5),
        toughness = Some(5),
        alternative_costs = &[AlternativeCost {
            cost: cost!("{W}{U}{B}{R}{G}"),
            condition: AltCondition::Always
        }],
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[
            Effect::MayDo {
                effects: &[
                    Effect::UntapTarget,
                    Effect::continuous(
                        &Filter::This,
                        Modifier::GainControl,
                        Duration::UntilEndOfTurn
                    ),
                ]
            },
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::HASTE,
                duration: Duration::UntilEndOfTurn
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
