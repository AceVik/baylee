//! Kalitas, Bloodchief of Ghet as rules revision 5 holds it: it made a token of
//! a creature that was exiled instead of dying too. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KALITAS_BLOODCHIEF_OF_GHET,
    oracle_id = "003bf21f-6815-4098-a186-aa15f5947541",
    scryfall_id = "859aab70-8192-414c-839b-dd0fbcbd8bf1",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kalitas, Bloodchief of Ghet",
        mana_cost = mana!("{5}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::WARRIOR],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[activated!(
        cost!("{B}{B}{B}", TapSelf),
        &[Effect::CaptureAffected {
            first: &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
            then: &[Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::RememberedCount,
                    op: AmountCmp::AtLeast,
                    right: &Amount::Fixed(1)
                },
                then: &[Effect::CreateTokenSized {
                    token: &generated_tokens::VAMPIRE_X_X_BLACK,
                    amount: Amount::Fixed(1),
                    power: Amount::RememberedPower,
                    toughness: Amount::RememberedToughness,
                    who: PlayerRel::You,
                    tapped: false,
                    attacking: false,
                    haste_until_eot: false,
                    cleanup: CopyCleanup::None
                }],
                otherwise: &[]
            }]
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
