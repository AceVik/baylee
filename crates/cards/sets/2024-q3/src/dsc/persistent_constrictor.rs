//! Persistent Constrictor — {4}{B} — Creature — Zombie Snake
//! Oracle: At the beginning of each opponent's upkeep, they lose 1 life and you put a -1/-1 counter on up to one target creature they control.
//! Oracle: Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
//! Set: DSC #22 — Duskmourn: House of Horror Commander | Scryfall ID: 0a25d478-84fd-4e4b-abb7-f5f6becf6eb0 | Oracle ID: bf0ee9da-6071-440c-9149-d441f730fcfb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CREATURE_THEY_CONTROL: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledByActivePlayer]);

card!(
    index = index::PERSISTENT_CONSTRICTOR,
    oracle_id = "bf0ee9da-6071-440c-9149-d441f730fcfb",
    scryfall_id = "0a25d478-84fd-4e4b-abb7-f5f6becf6eb0",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::PERSIST,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Persistent Constrictor",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::SNAKE],
        power = Some(5),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::Opponent
        },
        &[
            Effect::LoseLife {
                amount: Amount::Fixed(1),
                target: PlayerRel::ActivePlayer
            },
            Effect::AddCounter {
                kind: CounterKind::M1M1,
                amount: Amount::Fixed(1)
            }
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(
            &CREATURE_THEY_CONTROL
        )))
    ),],
);
