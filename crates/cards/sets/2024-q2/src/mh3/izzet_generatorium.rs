//! Izzet Generatorium — {U}{R} — Artifact
//! Oracle: If you would get one or more {E} (energy counters), you get that many plus one {E} instead.
//! Oracle: {T}: Draw a card. Activate only if you've paid or lost four or more {E} this turn.
//! Set: MH3 #191 — Modern Horizons 3 | Scryfall ID: c6d9537d-c6b9-46ef-834b-87750d79f1ae | Oracle ID: 6a618c4a-e604-4dce-a078-755fd35ac5d9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::IZZET_GENERATORIUM,
    oracle_id = "6a618c4a-e604-4dce-a078-755fd35ac5d9",
    scryfall_id = "c6d9537d-c6b9-46ef-834b-87750d79f1ae",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Izzet Generatorium",
        mana_cost = mana!("{U}{R}"),
        types = TypeSet::ARTIFACT
    )],
    abilities = &[
        AbilityDef::Replacement(ReplacementRule::ModifyPlayerCounterPlacement {
            recipient: PlayerRel::You,
            kind: Some(CounterKind::Energy),
            placer: None,
            op: CounterReplaceOp::Add(1)
        }),
        activated!(
            Cost::TAP,
            &[Effect::draw(1)],
            condition = Some(Condition::AmountAtLeast(
                Amount::EnergyRemovedThisTurn(PlayerRel::You),
                4
            ))
        )
    ],
);
