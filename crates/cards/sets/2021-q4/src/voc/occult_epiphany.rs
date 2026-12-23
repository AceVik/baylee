//! Occult Epiphany — {X}{U} — Instant
//! Oracle: Draw X cards, then discard X cards. Create a 1/1 white Spirit creature token with flying for each card type among cards discarded this way.
//! Set: FRC #43 — Reality Fracture Commander | Scryfall ID: e5fcfaff-2fd0-46d8-b863-ad25558c9e95 | Oracle ID: 6df1c314-b97b-4bbc-8b7e-a07785347a49
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static A_ARTIFACT: Filter = Filter::HasType(TypeSet::ARTIFACT);
static N_ARTIFACT: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(
        Amount::ThisWay(ThisWay::DiscardedMatching(&A_ARTIFACT)),
        1,
    ),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static A_BATTLE: Filter = Filter::HasType(TypeSet::BATTLE);
static N_BATTLE: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(Amount::ThisWay(ThisWay::DiscardedMatching(&A_BATTLE)), 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static A_CREATURE: Filter = Filter::HasType(TypeSet::CREATURE);
static N_CREATURE: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(
        Amount::ThisWay(ThisWay::DiscardedMatching(&A_CREATURE)),
        1,
    ),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static A_ENCHANTMENT: Filter = Filter::HasType(TypeSet::ENCHANTMENT);
static N_ENCHANTMENT: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(
        Amount::ThisWay(ThisWay::DiscardedMatching(&A_ENCHANTMENT)),
        1,
    ),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static A_INSTANT: Filter = Filter::HasType(TypeSet::INSTANT);
static N_INSTANT: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(
        Amount::ThisWay(ThisWay::DiscardedMatching(&A_INSTANT)),
        1,
    ),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static A_KINDRED: Filter = Filter::HasType(TypeSet::KINDRED);
static N_KINDRED: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(
        Amount::ThisWay(ThisWay::DiscardedMatching(&A_KINDRED)),
        1,
    ),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static A_LAND: Filter = Filter::HasType(TypeSet::LAND);
static N_LAND: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(Amount::ThisWay(ThisWay::DiscardedMatching(&A_LAND)), 1),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static A_PLANESWALKER: Filter = Filter::HasType(TypeSet::PLANESWALKER);
static N_PLANESWALKER: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(
        Amount::ThisWay(ThisWay::DiscardedMatching(&A_PLANESWALKER)),
        1,
    ),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static A_SORCERY: Filter = Filter::HasType(TypeSet::SORCERY);
static N_SORCERY: Amount = Amount::IfCondition {
    condition: &Condition::AmountAtLeast(
        Amount::ThisWay(ThisWay::DiscardedMatching(&A_SORCERY)),
        1,
    ),
    then: &Amount::Fixed(1),
    otherwise: &Amount::Fixed(0),
};
static CARD_TYPES: Amount = Amount::Sum {
    left: &N_ARTIFACT,
    right: &Amount::Sum {
        left: &N_BATTLE,
        right: &Amount::Sum {
            left: &N_CREATURE,
            right: &Amount::Sum {
                left: &N_ENCHANTMENT,
                right: &Amount::Sum {
                    left: &N_INSTANT,
                    right: &Amount::Sum {
                        left: &N_KINDRED,
                        right: &Amount::Sum {
                            left: &N_LAND,
                            right: &Amount::Sum {
                                left: &N_PLANESWALKER,
                                right: &N_SORCERY,
                            },
                        },
                    },
                },
            },
        },
    },
};

card!(
    index = index::OCCULT_EPIPHANY,
    oracle_id = "6df1c314-b97b-4bbc-8b7e-a07785347a49",
    scryfall_id = "e5fcfaff-2fd0-46d8-b863-ad25558c9e95",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Occult Epiphany",
        mana_cost = mana!("{X}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::DrawCards { amount: Amount::X },
        Effect::DiscardCount {
            who: PlayerRel::You,
            count: Amount::X
        },
        Effect::CreateTokenN {
            token: &generated_tokens::SPIRIT_1_1_WHITE_FLYING,
            amount: CARD_TYPES
        },
    ]),],
);
