//! Myr Battlesphere — {7} — Artifact Creature — Myr Construct
//! Oracle: When this creature enters, create four 1/1 colorless Myr artifact creature tokens.
//! Oracle: Whenever this creature attacks, you may tap X untapped Myr you control. If you do, this creature gets +X/+0 until end of turn and deals X damage to the player or planeswalker it's attacking.
//! Set: TDC #322 — Tarkir: Dragonstorm Commander | Scryfall ID: 71e7ef4a-2032-4571-afc6-5207d4b40c3d | Oracle ID: c53ba31a-ba27-4e17-9a92-311acb1cab29
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static UNTAPPED_MYR: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::MYR),
    Filter::Untapped,
    Filter::ControlledByYou,
]);

card!(
    index = index::MYR_BATTLESPHERE,
    oracle_id = "c53ba31a-ba27-4e17-9a92-311acb1cab29",
    scryfall_id = "71e7ef4a-2032-4571-afc6-5207d4b40c3d",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Myr Battlesphere",
        mana_cost = mana!("{7}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::MYR, subtypes::creature::CONSTRUCT],
        power = Some(4),
        toughness = Some(7),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateTokenN {
                token: &generated_tokens::MYR_ARTIFACT_1_1,
                amount: Amount::Fixed(4)
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &UNTAPPED_MYR,
                    min: 0,
                    max: Amount::Fixed(u32::MAX),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::RepeatEachObject {
                        zone: ZoneSel::Battlefield,
                        filter: &Filter::Any,
                        only_found: true,
                        then: &[Effect::TapEventObject]
                    }],
                    for_unchosen: &[]
                }],
                then: &[
                    Effect::PumpFilter {
                        filter: &Filter::This,
                        controlled_by: None,
                        power: Amount::RememberedCount,
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::EMPTY,
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::DealDamageToAttackedBy {
                        attacker: TargetSlot::This,
                        by_attacker: false,
                        amount: Amount::RememberedCount
                    }
                ]
            }]
        ),
    ],
);
