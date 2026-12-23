//! Xira, the Golden Sting — {1}{B}{R}{G} — Legendary Creature — Insect Assassin
//! Oracle: Flying, haste
//! Oracle: Whenever Xira attacks, put an egg counter on another target creature without an egg counter on it. When that creature dies, if it has an egg counter on it, draw a card and create a 1/1 black Insect creature token with flying.
//! Set: DMC #48 — Dominaria United Commander | Scryfall ID: 48e60dff-8ac0-4e70-a7a8-a177e9e6847b | Oracle ID: 18d0e6e1-3824-465d-9245-21e0174f551f
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EGGLESS: Filter = Filter::And(&[
    Filter::ANOTHER_CREATURE,
    Filter::Not(&Filter::HasCounter(counters::EGG)),
]);

static IT_WITH_AN_EGG: Filter = Filter::And(&[Filter::This, Filter::HasCounter(counters::EGG)]);

card!(
    index = index::XIRA_THE_GOLDEN_STING,
    oracle_id = "18d0e6e1-3824-465d-9245-21e0174f551f",
    scryfall_id = "48e60dff-8ac0-4e70-a7a8-a177e9e6847b",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::HASTE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Xira, the Golden Sting",
        mana_cost = mana!("{1}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::INSECT, subtypes::creature::ASSASSIN],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::AddCounter {
                kind: counters::EGG,
                amount: Amount::Fixed(1)
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::Dies(&IT_WITH_AN_EGG),
                    watch: TriggerRemember::FirstTarget,
                    duration: DelayedDuration::OneShot
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[
                    Effect::draw(1),
                    Effect::CreateToken {
                        token: &generated_tokens::INSECT_1_1_BLACK_FLYING
                    }
                ]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&EGGLESS)))
    ),],
);
