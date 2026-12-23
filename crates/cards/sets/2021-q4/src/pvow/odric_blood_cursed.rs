//! Odric, Blood-Cursed — {1}{R}{W} — Legendary Creature — Vampire Soldier
//! Oracle: When Odric enters, create X Blood tokens, where X is the number of abilities from among flying, first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance found among creatures you control. (Count each ability only once.)
//! Set: VOW #243 — Innistrad: Crimson Vow | Scryfall ID: 81a79f5f-a65a-4b43-b58c-cdfa09cc7855 | Oracle ID: 690f79f3-e6a5-4542-8401-61a9bf645d55
// IMPLEMENTED — written by hand from the Oracle text.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WITH_FLYING: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FLYING)]);
static N_FLYING: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_FLYING, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_FIRST_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::FIRST_STRIKE),
]);
static N_FIRST_STRIKE: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_FIRST_STRIKE, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_DOUBLE_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE),
]);
static N_DOUBLE_STRIKE: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_DOUBLE_STRIKE, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_DEATHTOUCH: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::DEATHTOUCH)]);
static N_DEATHTOUCH: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_DEATHTOUCH, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_HASTE: Filter = Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::HASTE)]);
static N_HASTE: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_HASTE, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_HEXPROOF: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::HEXPROOF)]);
static N_HEXPROOF: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_HEXPROOF, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_INDESTRUCTIBLE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::INDESTRUCTIBLE),
]);
static N_INDESTRUCTIBLE: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_INDESTRUCTIBLE, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_LIFELINK: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::LIFELINK)]);
static N_LIFELINK: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_LIFELINK, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_MENACE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::MENACE)]);
static N_MENACE: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_MENACE, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_REACH: Filter = Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::REACH)]);
static N_REACH: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_REACH, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_TRAMPLE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::TRAMPLE)]);
static N_TRAMPLE: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_TRAMPLE, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static WITH_VIGILANCE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::VIGILANCE)]);
static N_VIGILANCE: Amount = Amount::IfCondition {
    condition: &Condition::ControlCount(&WITH_VIGILANCE, 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static ABILITIES: Amount = Amount::Sum {
    left: &N_FLYING,
    right: &Amount::Sum {
        left: &N_FIRST_STRIKE,
        right: &Amount::Sum {
            left: &N_DOUBLE_STRIKE,
            right: &Amount::Sum {
                left: &N_DEATHTOUCH,
                right: &Amount::Sum {
                    left: &N_HASTE,
                    right: &Amount::Sum {
                        left: &N_HEXPROOF,
                        right: &Amount::Sum {
                            left: &N_INDESTRUCTIBLE,
                            right: &Amount::Sum {
                                left: &N_LIFELINK,
                                right: &Amount::Sum {
                                    left: &N_MENACE,
                                    right: &Amount::Sum {
                                        left: &N_REACH,
                                        right: &Amount::Sum {
                                            left: &N_TRAMPLE,
                                            right: &N_VIGILANCE,
                                        },
                                    },
                                },
                            },
                        },
                    },
                },
            },
        },
    },
};

card!(
    index = index::ODRIC_BLOOD_CURSED,
    oracle_id = "690f79f3-e6a5-4542-8401-61a9bf645d55",
    scryfall_id = "81a79f5f-a65a-4b43-b58c-cdfa09cc7855",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Odric, Blood-Cursed",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CreateTokenN {
            token: &tokens::BLOOD,
            amount: ABILITIES
        }]
    ),],
);
