//! Trial of Agony — {R} — Sorcery
//! Oracle: Choose two target creatures controlled by the same opponent. That player chooses one of those creatures. Trial of Agony deals 5 damage to that creature, and the other can't block this turn.
//! Set: DSK #159 — Duskmourn: House of Horror | Scryfall ID: fa62f67a-d20f-4d99-b0a2-327634299c9f | Oracle ID: 4ef07e5a-3dc3-41dd-a3a9-e8812b4d40d3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TRIAL_OF_AGONY,
    oracle_id = "4ef07e5a-3dc3-41dd-a3a9-e8812b4d40d3",
    scryfall_id = "fa62f67a-d20f-4d99-b0a2-327634299c9f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Trial of Agony",
        mana_cost = mana!("{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::RememberTargetsThen {
            then: &[Effect::ChooseCardEx {
                chooser: PlayerRel::ControllerOfTarget,
                zone: ChooseZone::Remembered,
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::DealDamage {
                    amount: Amount::Fixed(5),
                    target: TargetSpec::EventObject
                }],
                for_unchosen: &[Effect::AddTempModifier {
                    target: TargetSpec::EventObject,
                    modifier: Modifier::CantBlock(&Filter::Any),
                    duration: Duration::UntilEndOfTurn
                }]
            }]
        }],
        targets = Some(
            TargetReq::exactly(TargetSpec::Object(&Filter::OPPONENT_CREATURE), 2)
                .with_constraint(TargetConstraint::SameController)
        )
    ),],
);
