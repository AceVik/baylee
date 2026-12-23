//! Beastie Beatdown — {R}{G} — Sorcery
//! Oracle: Choose target creature you control and target creature an opponent controls.
//! Oracle: Delirium — If there are four or more card types among cards in your graveyard, put two +1/+1 counters on the creature you control.
//! Oracle: The creature you control deals damage equal to its power to the creature an opponent controls.
//! Set: DSK #210 — Duskmourn: House of Horror | Scryfall ID: 5f889c95-46af-4fd9-aff2-573d5384fd58 | Oracle ID: 3da5fbe2-e47b-4a1d-9e73-393f37314fa3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::BEASTIE_BEATDOWN,
    oracle_id = "3da5fbe2-e47b-4a1d-9e73-393f37314fa3",
    scryfall_id = "5f889c95-46af-4fd9-aff2-573d5384fd58",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Beastie Beatdown",
        mana_cost = mana!("{R}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::IfCondition {
                condition: Condition::GraveyardTypesAtLeast(4),
                then: &[Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(2)
                }],
                otherwise: &[]
            },
            Effect::DamageEqualToPower {
                dealer: TargetSlot::First,
                to: TargetSlot::Second
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::OPPONENT_CREATURE
        )))
    ),],
);
