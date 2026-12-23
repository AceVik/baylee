//! Burning of Xinye — {4}{R}{R} — Sorcery
//! Oracle: You destroy four lands you control, then target opponent destroys four lands they control. Then Burning of Xinye deals 4 damage to each creature.
//! Set: VMA #151 — Vintage Masters | Scryfall ID: 9aae2b96-36f5-4492-a942-cc988408b1e4 | Oracle ID: 3a3cec13-4766-40d2-88e0-41bcdd5249e9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static THE_CHOOSERS_LAND: Filter = Filter::And(&[Filter::LAND, Filter::ControlledByChooser]);

const DESTROY_THE_CHOSEN: Effect = Effect::DestroyAll {
    filter: &Filter::IsRemembered,
    no_regen: false,
};

card!(
    index = index::BURNING_OF_XINYE,
    oracle_id = "3a3cec13-4766-40d2-88e0-41bcdd5249e9",
    scryfall_id = "9aae2b96-36f5-4492-a942-cc988408b1e4",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Burning of Xinye",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &THE_CHOOSERS_LAND,
                    min: 4,
                    max: Amount::Fixed(4),
                    movement: ChooseMove::None,
                    then: &[]
                }],
                then: &[DESTROY_THE_CHOSEN]
            },
            Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::Chosen,
                    zone: ChooseZone::Battlefield,
                    filter: &THE_CHOOSERS_LAND,
                    min: 4,
                    max: Amount::Fixed(4),
                    movement: ChooseMove::None,
                    then: &[]
                }],
                then: &[DESTROY_THE_CHOSEN]
            },
            Effect::DealDamageEach {
                amount: Amount::Fixed(4),
                filter: &Filter::CREATURE
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
