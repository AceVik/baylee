//! Lion Sash as rules revision 2 holds it: "if it was a permanent card"
//! asks nothing, and the +1/+1 counter follows the ability's target, so
//! every card exiled this way takes the counter in exile and the Sash never
//! grows (report 01a26eb2; fixed in revision 3, `COMPAT(rules_revision 3)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LION_SASH,
    oracle_id = "50330e48-db74-4c5f-a0bc-f9a8607e8f31",
    scryfall_id = "3e1766e9-2fa7-4446-a255-7beea1467ece",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Lion Sash",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::artifact::EQUIPMENT, subtypes::creature::CAT],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::RemoveType(TypeSet::CREATURE),
            condition = Some(Condition::SourceMatches(&Filter::IsAttached))
        ),
        activated!(
            cost!("{2}"),
            &[Effect::ReconfigureAttach],
            target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
            timing = ActivationTiming::SorcerySpeed
        ),
        activated!(
            cost!("{2}"),
            &[Effect::DetachSource],
            timing = ActivationTiming::SorcerySpeed,
            condition = Some(Condition::SourceMatches(&Filter::IsAttached))
        ),
        activated!(
            cost!("{W}"),
            &[
                Effect::exile(TargetSpec::CardInGraveyard(
                    &Filter::Any,
                    PlayerRel::EachPlayer
                )),
                Effect::IfCondition {
                    condition: Condition::AmountAtLeast(
                        Amount::ThisWay(ThisWay::ExiledFromGraveyard(&Filter::Any)),
                        1
                    ),
                    then: &[Effect::AddCounter {
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(1)
                    }],
                    otherwise: &[]
                }
            ],
            target = Some(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::ModifyPTByCount(PtCount::CountersOnThis(CounterKind::P1P1))
        ),
    ],
);
