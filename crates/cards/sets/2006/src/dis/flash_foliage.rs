//! Flash Foliage — {2}{G} — Instant
//! Oracle: Cast this spell only during combat after blockers are declared.
//! Oracle: Create a 1/1 green Saproling creature token that's blocking target creature attacking you.
//! Oracle: Draw a card.
//! Set: DIS #85 — Dissension | Scryfall ID: b71c63da-dfe3-475f-88d9-20008c01163a | Oracle ID: ee79b00d-9b2a-454d-a20c-edb073ef69cf
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static ATTACKER: Filter = Filter::And(&[Filter::CREATURE, Filter::AttackingYou]);

card!(
    index = index::FLASH_FOLIAGE,
    oracle_id = "ee79b00d-9b2a-454d-a20c-edb073ef69cf",
    scryfall_id = "b71c63da-dfe3-475f-88d9-20008c01163a",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Flash Foliage",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::CreateToken {
                token: &generated_tokens::SAPROLING_1_1_GREEN
            },
            Effect::JoinBlock {
                creatures: DefinedObjects::Found,
                attacker: TargetSpec::Object(&ATTACKER)
            },
            Effect::draw(1)
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&ATTACKER))),
        condition = Some(Condition::InCombatAfterBlockers)
    ),],
);
