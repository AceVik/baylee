//! Moira Brown, Guide Author — {1}{R}{W} — Legendary Creature — Human Citizen
//! Oracle: When Moira Brown enters, create a colorless Book Equipment artifact token named Wasteland Survival Guide with "Equipped creature gets +1/+1 for each quest counter among permanents you control" and equip {1}.
//! Oracle: Whenever you attack, put a quest counter on target nonland permanent you control.
//! Set: PIP #110 — Fallout | Scryfall ID: 418ce6f6-b483-4695-aaf5-e4f7eeb9eb16 | Oracle ID: db02644b-820f-4102-b1f6-ed8fac40baf8
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_NONLAND: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]);

card!(
    index = index::MOIRA_BROWN_GUIDE_AUTHOR,
    oracle_id = "db02644b-820f-4102-b1f6-ed8fac40baf8",
    scryfall_id = "418ce6f6-b483-4695-aaf5-e4f7eeb9eb16",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Moira Brown, Guide Author",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CITIZEN],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::WASTELAND_SURVIVAL_GUIDE
            }]
        ),
        triggered!(
            Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
            &[Effect::AddCounter {
                kind: counters::QUEST,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&YOUR_NONLAND)))
        ),
    ],
);
