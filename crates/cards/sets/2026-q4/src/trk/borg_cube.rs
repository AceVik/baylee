//! Borg Cube — {5}{W}{B} — Artifact — Spacecraft
//! Oracle: Affinity for artifact creatures
//! Oracle: Whenever this Spacecraft enters or attacks, assimilate a creature card exiled with it. If you can't, exile up to one target creature. (To assimilate a card, put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
//! Oracle: Station
//! Oracle: 12+ | Artifact creatures you control have flying.
//! Set: TRK #227 — Star Trek | Scryfall ID: e58f7310-3fd5-48d5-b6b7-a5d3e1808bbc | Oracle ID: a59b854c-0e04-4581-b9d3-1516263d7ace

// IMPLEMENTED — affinity for artifact creatures, ETB/attack linked-exile assimilate or exile up to one target creature, Station 12+ creature animation and flying anthem.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_ARTIFACT_CREATURE: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::CREATURE, Filter::ControlledByYou]);

static ASSIMILATE_OR_EXILE: &[Effect] = &[Effect::IfCondition {
    condition: Condition::AmountAtLeast(
        Amount::CountOf {
            filter: &Filter::CREATURE,
            zone: ZoneSel::LinkedExile,
        },
        1,
    ),
    then: &[Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::LinkedExile,
        filter: &Filter::CREATURE,
        min: 1,
        max: Amount::Fixed(1),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: ChooseMove::None,
        then: &[Effect::CaptureAffected {
            first: &[Effect::Assimilate {
                target: TargetSpec::EventObject,
            }],
            then: &[Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::RememberedCount,
                    op: AmountCmp::Equal,
                    right: &Amount::Fixed(0),
                },
                then: &[Effect::ExileLinked {
                    target: TargetSpec::Object(&Filter::CREATURE),
                    until: None,
                }],
                otherwise: &[],
            }],
        }],
        for_unchosen: &[],
    }],
    otherwise: &[Effect::ExileLinked {
        target: TargetSpec::Object(&Filter::CREATURE),
        until: None,
    }],
}];

card!(
    index = index::BORG_CUBE,
    oracle_id = "a59b854c-0e04-4581-b9d3-1516263d7ace",
    scryfall_id = "e58f7310-3fd5-48d5-b6b7-a5d3e1808bbc",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Borg Cube",
        mana_cost = mana!("{5}{W}{B}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::SPACECRAFT],
        power = Some(6),
        toughness = Some(6),
        cost_reduction = Some(CostReduction::PerCount {
            amount: Amount::CountOf {
                filter: &YOUR_ARTIFACT_CREATURE,
                zone: ZoneSel::Battlefield,
            },
            each: 1,
        }),
    ),],
    abilities = &[
        activated!(
            cost!(TapOther(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
            &[Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::TappedPower,
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
        triggered!(
            Trigger::ETB,
            ASSIMILATE_OR_EXILE,
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            ASSIMILATE_OR_EXILE,
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddTypeIfCountersAtLeast {
                kind: CounterKind::Charge,
                at_least: 12,
                types: TypeSet::CREATURE,
            }
        ),
        static_ability!(
            YOUR_ARTIFACT_CREATURE,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::Station(12))
        ),
    ],
);
