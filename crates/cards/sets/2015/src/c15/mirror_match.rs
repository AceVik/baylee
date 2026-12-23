//! Mirror Match — {4}{U}{U} — Instant
//! Oracle: Cast this spell only during the declare blockers step.
//! Oracle: For each creature attacking you or a planeswalker you control, create a token that's a copy of that creature and that's blocking that creature. Exile those tokens at end of combat.
//! Set: C15 #13 — Commander 2015 | Scryfall ID: 0e0b8b4c-75ce-4b1d-8943-c54555e9f015 | Oracle ID: 1f0883f8-89c9-4620-9837-72a2909e0599
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MIRROR_MATCH,
    oracle_id = "1f0883f8-89c9-4620-9837-72a2909e0599",
    scryfall_id = "0e0b8b4c-75ce-4b1d-8943-c54555e9f015",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mirror Match",
        mana_cost = mana!("{4}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[
        // The tokens come one after another; each blocks only the creature it copies.
        spell!(
            &[Effect::ForEachMatching {
                filter: &Filter::And(&[Filter::CREATURE, Filter::AttackingYouOrYourPlaneswalker]),
                effects: &[
                    Effect::CreateTokenCopy {
                        target: TargetSpec::EventObject,
                        controller: PlayerRel::You,
                        amount: Amount::Fixed(1),
                        mods: &[],
                        tapped: false,
                        attacking: false,
                        haste_until_eot: false,
                        cleanup: CopyCleanup::ExileAtEndOfCombat
                    },
                    Effect::JoinBlock {
                        creatures: DefinedObjects::Found,
                        attacker: TargetSpec::EventObject
                    }
                ]
            }],
            condition = Some(Condition::DuringStep(StepKind::DeclareBlockers))
        ),
    ],
);
