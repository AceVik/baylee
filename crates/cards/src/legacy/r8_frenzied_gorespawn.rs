//! Frenzied Gorespawn before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FRENZIED_GORESPAWN,
    oracle_id = "197809b7-1ddb-4329-8d82-7651696538a8",
    scryfall_id = "fb8719b0-69d7-4d43-8d9b-fa268358a9b8",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Frenzied Gorespawn",
        mana_cost = mana!("{3}{B}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HORROR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::Goad {
                target: TargetSpec::ObjectOfEachOpponent(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::up_to(
                TargetSpec::ObjectOfEachOpponent(&Filter::CREATURE),
                255
            ))
        ),
        triggered!(
            Trigger::AttackersDeclaredAtTarget {
                attackers: &Filter::CREATURE,
                attacked: AttackedTargetKind::Opponent,
                exact_count: None
            },
            &[Effect::RepeatEachObject {
                zone: ZoneSel::Battlefield,
                filter: &Filter::Any,
                only_found: true,
                then: &[Effect::PumpEventObject {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::MENACE,
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        ),
    ],
);
