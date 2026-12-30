//! Arahbo, Roar of the World before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::CAT),
    Filter::ControlledByYou,
    Filter::Another,
]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::CAT),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::ARAHBO_ROAR_OF_THE_WORLD,
    oracle_id = "66944a11-40a1-4f3a-9f83-52324e0edfef",
    scryfall_id = "81dc3d00-97cd-4549-b5a4-15a1e08767f5",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Arahbo, Roar of the World",
        mana_cost = mana!("{3}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::AVATAR],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[Effect::PumpTarget {
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
            condition = Some(Condition::SourceInZone(ZoneRef::Battlefield))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[Effect::PumpTarget {
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }],
            zone = TriggerZone::Command,
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
            condition = Some(Condition::SourceInZone(ZoneRef::Command))
        ),
        triggered!(
            Trigger::Attacks(&TRIGGER2),
            &[Effect::PlayerMayPayManaThen {
                player: PlayerRel::You,
                cost: mana!("{1}{G}{W}"),
                effects: &[Effect::PumpFilter {
                    filter: &Filter::Reference,
                    controlled_by: None,
                    power: Amount::EventPower,
                    toughness: Amount::EventPower,
                    keywords: KeywordSet::TRAMPLE,
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        ),
    ],
);
