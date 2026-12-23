//! Mimic Vat — {3} — Artifact
//! Oracle: Imprint — Whenever a nontoken creature dies, you may exile that card. If you do, return each other card exiled with this artifact to its owner's graveyard.
//! Oracle: {3}, {T}: Create a token that's a copy of a card exiled with this artifact. It gains haste. Exile it at the beginning of the next end step.
//! Set: NCC #372 — New Capenna Commander | Scryfall ID: dfa8757b-ef7d-44b8-ae80-45c436e85c1e | Oracle ID: 6ebdc9f3-6b23-4716-8011-48f00d7e30c8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MIMIC_VAT,
    oracle_id = "6ebdc9f3-6b23-4716-8011-48f00d7e30c8",
    scryfall_id = "dfa8757b-ef7d-44b8-ae80-45c436e85c1e",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mimic Vat",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&Filter::NONTOKEN_CREATURE),
            &[Effect::MayDo {
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::exile_linked(TargetSpec::EventObject)],
                    then: &[Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::RememberedCount,
                            op: AmountCmp::AtLeast,
                            right: &Amount::Fixed(1)
                        },
                        // Nobody chooses here: every other card exiled with it goes.
                        then: &[Effect::ChooseCardEx {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::LinkedExile,
                            filter: &Filter::NotRemembered,
                            min: 0,
                            max: Amount::Fixed(0),
                            reveal_chosen: false,
                            movement: ChooseMove::None,
                            not_chosen_movement: ChooseMove::Graveyard,
                            then: &[],
                            for_unchosen: &[]
                        }],
                        otherwise: &[]
                    }]
                }]
            }]
        ),
        activated!(
            cost!("{3}", TapSelf),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::LinkedExile,
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::CaptureAffected {
                    first: &[Effect::CreateTokenCopy {
                        target: TargetSpec::EventObject,
                        controller: PlayerRel::You,
                        amount: Amount::Fixed(1),
                        mods: &[],
                        tapped: false,
                        attacking: false,
                        haste_until_eot: false,
                        cleanup: CopyCleanup::ExileAtNextEndStep
                    }],
                    then: &[Effect::PumpFilter {
                        filter: &Filter::IsRemembered,
                        controlled_by: None,
                        power: Amount::Fixed(0),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::HASTE,
                        duration: Duration::Indefinitely
                    }]
                }],
                for_unchosen: &[]
            }]
        ),
    ],
);
