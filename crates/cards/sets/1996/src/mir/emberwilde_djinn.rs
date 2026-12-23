//! Emberwilde Djinn — {2}{R}{R} — Creature — Djinn
//! Oracle: Flying
//! Oracle: At the beginning of each player's upkeep, that player may pay {R}{R} or 2 life. If the player does, they gain control of this creature.
//! Set: MIR #172 — Mirage | Scryfall ID: c9e8c9f5-61dd-4dcc-bd40-8f366374ea18 | Oracle ID: 3e1a7146-75d5-499f-8718-303bc6ea139b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const ACTIVE_PLAYER_TAKES_IT: Effect = Effect::GainControlEx {
    target: TargetSpec::ThisObject,
    to: PlayerRel::ActivePlayer,
    duration: Duration::Indefinitely,
    untap: false,
    haste_until_eot: false,
};

card!(
    index = index::EMBERWILDE_DJINN,
    oracle_id = "3e1a7146-75d5-499f-8718-303bc6ea139b",
    scryfall_id = "c9e8c9f5-61dd-4dcc-bd40-8f366374ea18",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Emberwilde Djinn",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::EachPlayer
        },
        &[Effect::PlayerMayPayManaEachThenElse {
            player: PlayerRel::ActivePlayer,
            each: mana!("{R}{R}"),
            times: Amount::Fixed(1),
            paid: &[ACTIVE_PLAYER_TAKES_IT],
            unpaid: &[Effect::PlayerMayPayLifeThen {
                player: PlayerRel::ActivePlayer,
                life: Amount::Fixed(2),
                effects: &[ACTIVE_PLAYER_TAKES_IT]
            }]
        }]
    ),],
);
