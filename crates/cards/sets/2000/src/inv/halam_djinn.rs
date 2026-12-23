//! Halam Djinn — {5}{R} — Creature — Djinn
//! Oracle: Haste
//! Oracle: This creature gets -2/-2 as long as red is the most common color among all permanents or is tied for most common.
//! Set: INV #146 — Invasion | Scryfall ID: 369ade1f-e909-47ae-bb01-19588269ad8f | Oracle ID: fb85d8d1-6938-48bf-9a6d-d4616b05b4f6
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
static RED_LEADS_OR_TIES: Condition = Condition::All(&[
    Condition::AmountCompare {
        left: &RED,
        op: AmountCmp::AtLeast,
        right: &Amount::Fixed(1),
    },
    Condition::AmountCompare {
        left: &RED,
        op: AmountCmp::AtLeast,
        right: &WHITE,
    },
    Condition::AmountCompare {
        left: &RED,
        op: AmountCmp::AtLeast,
        right: &BLUE,
    },
    Condition::AmountCompare {
        left: &RED,
        op: AmountCmp::AtLeast,
        right: &BLACK,
    },
    Condition::AmountCompare {
        left: &RED,
        op: AmountCmp::AtLeast,
        right: &GREEN,
    },
]);

card!(
    index = index::HALAM_DJINN,
    oracle_id = "fb85d8d1-6938-48bf-9a6d-d4616b05b4f6",
    scryfall_id = "369ade1f-e909-47ae-bb01-19588269ad8f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Halam Djinn",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(6),
        toughness = Some(5),
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::ModifyPT(-2, -2),
        condition = Some(RED_LEADS_OR_TIES)
    ),],
);
