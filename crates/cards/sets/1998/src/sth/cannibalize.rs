//! Cannibalize — {1}{B} — Sorcery
//! Oracle: Choose two target creatures controlled by the same player. Exile one of those creatures and put two +1/+1 counters on the other.
//! Set: TPR #83 — Tempest Remastered | Scryfall ID: 9cdf1311-1660-4ad0-a383-f3ff508ff574 | Oracle ID: bf044267-92b9-4983-964f-2bc4ecf76bce
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CANNIBALIZE,
    oracle_id = "bf044267-92b9-4983-964f-2bc4ecf76bce",
    scryfall_id = "9cdf1311-1660-4ad0-a383-f3ff508ff574",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cannibalize",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        // The one that is exiled is no longer the remembered creature, so the counters
        // find the other alone.
        spell!(
            &[Effect::RememberTargetsThen {
                then: &[
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::Any,
                        min: 1,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::None,
                        then: &[Effect::exile(TargetSpec::EventObject)],
                        for_unchosen: &[]
                    },
                    Effect::AddCounterFilter {
                        filter: &Filter::IsRemembered,
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(2)
                    }
                ]
            }],
            targets = Some(
                TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2)
                    .with_constraint(TargetConstraint::SameController)
            )
        ),
    ],
);
