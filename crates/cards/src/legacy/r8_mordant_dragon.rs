//! Mordant Dragon before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MORDANT_DRAGON,
    oracle_id = "c02ed1b7-1f8d-4196-a9b6-65e1b5a763d7",
    scryfall_id = "b278baec-573a-4864-9bc5-4941ceb5adb2",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mordant Dragon",
        mana_cost = mana!("{3}{R}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{R}"),
            &[Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::MayDo {
                effects: &[Effect::DealDamage {
                    amount: Amount::SourcePower,
                    target: TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE)
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(
                &Filter::CREATURE
            )))
        ),
    ],
);
