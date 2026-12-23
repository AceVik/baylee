//! Sorin the Mirthless — {2}{B}{B} — Legendary Planeswalker — Sorin
//! Oracle: +1: Look at the top card of your library. You may reveal that card and put it into your hand. If you do, you lose life equal to its mana value.
//! Oracle: −2: Create a 2/3 black Vampire creature token with flying and lifelink.
//! Oracle: −7: Sorin deals 13 damage to any target. You gain 13 life.
//! Set: VOW #131 — Innistrad: Crimson Vow | Scryfall ID: cc7ff5f4-a7cc-41a1-a22b-8cf67ad18707 | Oracle ID: fbffaf9f-40e7-4113-a037-533b733cebce
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SORIN_THE_MIRTHLESS,
    oracle_id = "fbffaf9f-40e7-4113-a037-533b733cebce",
    scryfall_id = "cc7ff5f4-a7cc-41a1-a22b-8cf67ad18707",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sorin the Mirthless",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::SORIN],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(1),
                reveal_all: false,
                reveal_chosen: true,
                filter: &Filter::Any,
                min_pick: 0,
                max_pick: 1,
                picked: PeekPickDest::Hand,
                rest: PeekRestDest::StayInOrder,
                if_picked: &[Effect::LoseLife {
                    amount: Amount::EventManaValue,
                    target: PlayerRel::You
                }]
            }]
        ),
        loyalty!(
            -2,
            &[Effect::CreateToken {
                token: &generated_tokens::VAMPIRE_2_3_BLACK_FLYING_LIFELINK
            }]
        ),
        loyalty!(
            -7,
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(13),
                    target: TargetSpec::AnyTarget
                },
                Effect::gain_life(13),
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
    ],
);
