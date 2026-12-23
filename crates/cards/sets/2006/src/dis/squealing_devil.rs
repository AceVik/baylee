//! Squealing Devil — {1}{R} — Creature — Devil
//! Oracle: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Oracle: When this creature enters, you may pay {X}. If you do, target creature gets +X/+0 until end of turn.
//! Oracle: When this creature enters, sacrifice it unless {B} was spent to cast it.
//! Set: DIS #72 — Dissension | Scryfall ID: 1b445a0e-798d-4f82-88cc-04f600d38e49 | Oracle ID: 9a5b404c-b55f-47ad-8f5d-322a1ec6650f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SQUEALING_DEVIL,
    oracle_id = "9a5b404c-b55f-47ad-8f5d-322a1ec6650f",
    scryfall_id = "1b445a0e-798d-4f82-88cc-04f600d38e49",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FEAR,
    faces = &[face!(
        name = "Squealing Devil",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DEVIL],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::ChooseNumberEx {
                chooser: PlayerRel::You,
                min: Amount::Fixed(0),
                max: Amount::Fixed(u32::MAX),
                prompt: NumberChoiceKind::ManaPayment,
                pay_cost: Some(VariablePayKind::GenericMana),
                then: &[Effect::PumpTarget {
                    power: Amount::ResolutionChosenNumber,
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::IfCondition {
                condition: Condition::Not(&Condition::AmountAtLeast(
                    Amount::ManaColorSpentToCast(ManaColor::Black),
                    1
                )),
                then: &[Effect::SacrificeSelf],
                otherwise: &[]
            }]
        ),
    ],
);
