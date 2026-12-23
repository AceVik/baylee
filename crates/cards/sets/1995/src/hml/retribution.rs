//! Retribution — {2}{R}{R} — Sorcery
//! Oracle: Choose two target creatures controlled by the same opponent. That player chooses and sacrifices one of those creatures. Put a -1/-1 counter on the other.
//! Set: ME2 #148 — Masters Edition II | Scryfall ID: 55bacf5b-70d4-45bc-a7e2-44492fa182bc | Oracle ID: 2c7b0034-7eb5-4950-b6dc-8e1d07d26899
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RETRIBUTION,
    oracle_id = "2c7b0034-7eb5-4950-b6dc-8e1d07d26899",
    scryfall_id = "55bacf5b-70d4-45bc-a7e2-44492fa182bc",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Retribution",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        // The one that is sacrificed is no longer the remembered creature, so the
        // counter finds the other alone.
        spell!(
            &[Effect::RememberTargetsThen {
                then: &[
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::ControllerOfTarget,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::Any,
                        min: 1,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::None,
                        then: &[Effect::SacrificeEvent],
                        for_unchosen: &[]
                    },
                    Effect::AddCounterFilter {
                        filter: &Filter::IsRemembered,
                        kind: CounterKind::M1M1,
                        amount: Amount::Fixed(1)
                    }
                ]
            }],
            targets = Some(
                TargetReq::exactly(TargetSpec::Object(&Filter::OPPONENT_CREATURE), 2)
                    .with_constraint(TargetConstraint::SameController)
            )
        ),
    ],
);
