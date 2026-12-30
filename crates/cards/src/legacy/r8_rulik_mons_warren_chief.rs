//! Rulik Mons, Warren Chief as rules revision 8 holds it: The chosen land
//! entered untapped. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RULIK_MONS_WARREN_CHIEF,
    oracle_id = "741dc9c3-1998-4f4c-9c07-6f34fea2bae4",
    scryfall_id = "3fa49711-473d-4774-99b8-2bfbabc6b735",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Rulik Mons, Warren Chief",
        mana_cost = mana!("{1}{R}{G}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GOBLIN],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::CaptureAffected {
            first: &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(1),
                reveal_all: false,
                reveal_chosen: false,
                filter: &Filter::LAND,
                min_pick: 0,
                max_pick: 1,
                picked: PeekPickDest::Battlefield { tapped: false },
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }],
            then: &[Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::CountOf {
                        filter: &Filter::IsRemembered,
                        zone: ZoneSel::Battlefield
                    },
                    op: AmountCmp::Equal,
                    right: &Amount::Fixed(0)
                },
                then: &[Effect::CreateToken {
                    token: &generated_tokens::GOBLIN_1_1_RED
                }],
                otherwise: &[]
            }]
        }]
    ),],
);
