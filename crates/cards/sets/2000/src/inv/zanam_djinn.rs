//! Zanam Djinn — {5}{U} — Creature — Djinn
//! Oracle: Flying
//! Oracle: This creature gets -2/-2 as long as blue is the most common color among all permanents or is tied for most common.
//! Set: INV #90 — Invasion | Scryfall ID: 57a3c1d5-0ca8-443b-ae7a-66e0363e377b | Oracle ID: 049fc248-4e46-43de-986d-fa023a3e8792
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WHITE: Amount = Amount::CountOf {
    filter: &Filter::HasColor(ColorSet::from_slice(&[Color::White])),
    zone: ZoneSel::Battlefield,
};
static BLUE: Amount = Amount::CountOf {
    filter: &Filter::HasColor(ColorSet::from_slice(&[Color::Blue])),
    zone: ZoneSel::Battlefield,
};
static BLACK: Amount = Amount::CountOf {
    filter: &Filter::HasColor(ColorSet::from_slice(&[Color::Black])),
    zone: ZoneSel::Battlefield,
};
static RED: Amount = Amount::CountOf {
    filter: &Filter::HasColor(ColorSet::from_slice(&[Color::Red])),
    zone: ZoneSel::Battlefield,
};
static GREEN: Amount = Amount::CountOf {
    filter: &Filter::HasColor(ColorSet::from_slice(&[Color::Green])),
    zone: ZoneSel::Battlefield,
};

/// "The most common color among all permanents or tied for most common": no color is where no
/// permanent has one, and a permanent of two colors counts for both.
static BLUE_LEADS_OR_TIES: Condition = Condition::All(&[
    Condition::AmountCompare {
        left: &BLUE,
        op: AmountCmp::AtLeast,
        right: &Amount::Fixed(1),
    },
    Condition::AmountCompare {
        left: &BLUE,
        op: AmountCmp::AtLeast,
        right: &WHITE,
    },
    Condition::AmountCompare {
        left: &BLUE,
        op: AmountCmp::AtLeast,
        right: &BLACK,
    },
    Condition::AmountCompare {
        left: &BLUE,
        op: AmountCmp::AtLeast,
        right: &RED,
    },
    Condition::AmountCompare {
        left: &BLUE,
        op: AmountCmp::AtLeast,
        right: &GREEN,
    },
]);

card!(
    index = index::ZANAM_DJINN,
    oracle_id = "049fc248-4e46-43de-986d-fa023a3e8792",
    scryfall_id = "57a3c1d5-0ca8-443b-ae7a-66e0363e377b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Zanam Djinn",
        mana_cost = mana!("{5}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(5),
        toughness = Some(6),
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::ModifyPT(-2, -2),
        condition = Some(BLUE_LEADS_OR_TIES)
    ),],
);
