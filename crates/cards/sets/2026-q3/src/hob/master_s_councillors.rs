//! Master's Councillors — {1}{U} — Creature — Human Advisor
//! Oracle: Vigilance
//! Oracle: This creature gets +2/+0 for each graveyard with seven or more cards in it.
//! Oracle: Whenever you draw your second card each turn, target player mills three cards. (They put the top three cards of their library into their graveyard.)
//! Set: HOB #47 — The Hobbit | Scryfall ID: addcefdd-e012-4adf-9052-e60376a8d2d3 | Oracle ID: b9079564-5c86-4765-988a-f2334e016fa6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MASTER_S_COUNCILLORS,
    oracle_id = "b9079564-5c86-4765-988a-f2334e016fa6",
    scryfall_id = "addcefdd-e012-4adf-9052-e60376a8d2d3",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Master's Councillors",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ADVISOR],
        power = Some(1),
        toughness = Some(3)
    )],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ModifyPTByAmount {
                power: Amount::Times {
                    base: &Amount::PlayersWho(
                        PlayerRel::EachPlayer,
                        DefenderIs::PlayerWithGraveyardOf(7)
                    ),
                    factor: 2
                },
                toughness: Amount::Fixed(0)
            }
        ),
        triggered!(
            Trigger::NthCardDrawnInTurn {
                who: PlayerRel::You,
                n: 2
            },
            &[Effect::Mill {
                amount: Amount::Fixed(3),
                target: PlayerRel::Chosen
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        )
    ],
);
