//! Aggressive Sabotage as rules revision 6 holds it: it targets an opponent,
//! not any player. Fixed in revision 7 (`COMPAT(rules_revision 7)`). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::AGGRESSIVE_SABOTAGE,
    oracle_id = "a47ff11e-dbcf-45b1-a13d-fff677ea42c9",
    scryfall_id = "ac809fca-664a-4e7d-a39f-2bc1dea0fbd8",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Aggressive Sabotage",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
        additional_costs = &[cost!("{R}")],
    ),],
    abilities = &[spell!(
        &[
            Effect::DiscardForPlayers {
                who: PlayerRel::Chosen,
                count: 2
            },
            Effect::IfKicked {
                then: &[Effect::DealDamage {
                    amount: Amount::Fixed(3),
                    target: TargetSpec::Player(PlayerRel::Chosen)
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
