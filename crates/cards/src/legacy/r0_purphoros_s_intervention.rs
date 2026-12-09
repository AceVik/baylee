//! Purphoros's Intervention as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::PURPHOROS_S_INTERVENTION,
    oracle_id = "e190f086-ebee-447f-907f-7b37ec8824ac",
    scryfall_id = "ecc911ee-0e12-4b10-add7-9a9d63c29443",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Purphoros's Intervention",
        mana_cost = mana!("{X}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: &[
            mode!(&[
                Effect::CreateTokenSized {
                    token: &generated_tokens::ELEMENTAL_X_1_RED_HASTE_TRAMPLE,
                    amount: Amount::Fixed(1),
                    power: Amount::X,
                    toughness: Amount::Fixed(1),
                    who: PlayerRel::You,
                    tapped: false,
                    attacking: false,
                    haste_until_eot: false,
                    cleanup: CopyCleanup::None
                },
                Effect::AtNextEndStepForCreatedTokens {
                    effects: &[Effect::SacrificeEvent]
                }
            ]),
            mode!(
                &[Effect::DealDamage {
                    amount: Amount::DoubleX,
                    target: TargetSpec::Object(&Filter::CREATURE_OR_PLANESWALKER)
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(
                    &Filter::CREATURE_OR_PLANESWALKER
                )))
            )
        ]
    },],
);
