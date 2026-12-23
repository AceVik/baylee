//! Entangling Trap — {1}{W} — Enchantment
//! Oracle: Whenever you clash, tap target creature an opponent controls. If you won, that creature doesn't untap during its controller's next untap step. (This ability triggers after the clash ends.)
//! Set: LRW #13 — Lorwyn | Scryfall ID: 0d1cec6f-5308-4bff-b19a-df9e3325bb06 | Oracle ID: 229b1e23-8e91-46e8-b0c3-1c5b2c9411da
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ENTANGLING_TRAP,
    oracle_id = "229b1e23-8e91-46e8-b0c3-1c5b2c9411da",
    scryfall_id = "0d1cec6f-5308-4bff-b19a-df9e3325bb06",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Entangling Trap",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::Clashed {
            who: PlayerRel::You,
            won_only: false
        },
        &[
            Effect::TapTarget,
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::EventAmount, 1),
                then: &[Effect::SuppressUntap {
                    target: TargetSpec::Object(&Filter::OPPONENT_CREATURE),
                    steps: 1
                }],
                otherwise: &[]
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::OPPONENT_CREATURE
        )))
    )],
);
