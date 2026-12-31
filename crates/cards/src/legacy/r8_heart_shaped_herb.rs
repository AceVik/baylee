//! Heart-Shaped Herb before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HEART_SHAPED_HERB,
    oracle_id = "20418984-bc6d-42e5-ada6-30b5281925c0",
    scryfall_id = "1725b91a-bac4-4f91-b2b5-bb66086b54a3",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Heart-Shaped Herb",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        static_ability!(
            Filter::Not(&Filter::Any),
            Modifier::PreventDamagePerSource {
                sources: &Filter::ControlledByOpponent,
                include_you: true,
                combat_only: false,
                amount: Amount::Fixed(1)
            }
        ),
        activated!(
            cost!("{2}", TapSelf, SacrificeSelf),
            &[Effect::CaptureAffected {
                first: &[Effect::MayDo {
                    effects: &[Effect::SacrificeFilter {
                        who: PlayerRel::You,
                        filter: &Filter::CREATURE
                    }]
                }],
                then: &[
                    Effect::ForEachRemembered {
                        filter: &Filter::Any,
                        effects: &[Effect::MoveAndModify {
                            subject: MoveSubject::Target(TargetSpec::EventObject),
                            expected_origin: None,
                            blink: false,
                            owner_control: false,
                            tapped: false,
                            face: None,
                            counters: Some((CounterKind::P1P1, Amount::Fixed(3))),
                            modifiers: &[],
                            duration: Duration::Indefinitely,
                            attach_source: false,
                            when_source_leaves: None
                        }]
                    },
                    Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::RememberedCount,
                            op: AmountCmp::AtLeast,
                            right: &Amount::Fixed(1)
                        },
                        then: &[Effect::BecomeMonarch(PlayerRel::You)],
                        otherwise: &[]
                    }
                ]
            }]
        ),
    ],
);
