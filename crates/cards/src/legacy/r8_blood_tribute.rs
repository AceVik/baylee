//! Blood Tribute before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
    Filter::ControlledByYou,
]);

card!(
    index = index::BLOOD_TRIBUTE,
    oracle_id = "aa2da79c-b36c-4120-8d7d-f5571e87e45e",
    scryfall_id = "361912f4-5205-44a5-b21e-17402526c1fd",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Blood Tribute",
        mana_cost = mana!("{4}{B}{B}"),
        types = TypeSet::SORCERY,
        additional_costs = &[cost!(TapN {
            filter: &COST1,
            count: 1
        })],
    ),],
    abilities = &[spell!(
        &[
            Effect::LoseLife {
                amount: Amount::Half {
                    base: &Amount::LifeTotal(PlayerRel::Chosen),
                    round_up: true
                },
                target: PlayerRel::Chosen
            },
            Effect::IfKicked {
                then: &[Effect::GainLife {
                    amount: Amount::Half {
                        base: &Amount::LifeTotal(PlayerRel::Chosen),
                        round_up: true
                    }
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
