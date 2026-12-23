//! Sulam Djinn — {5}{G} — Creature — Djinn
//! Oracle: Trample
//! Oracle: This creature gets -2/-2 as long as green is the most common color among all permanents or is tied for most common.
//! Set: INV #212 — Invasion | Scryfall ID: 7aeab16f-e104-47e7-81c7-b6e0123120d7 | Oracle ID: 01e311d2-8fe6-4e64-9575-3ef266985f0b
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
static GREEN_LEADS_OR_TIES: Condition = Condition::All(&[
    Condition::AmountCompare {
        left: &GREEN,
        op: AmountCmp::AtLeast,
        right: &Amount::Fixed(1),
    },
    Condition::AmountCompare {
        left: &GREEN,
        op: AmountCmp::AtLeast,
        right: &WHITE,
    },
    Condition::AmountCompare {
        left: &GREEN,
        op: AmountCmp::AtLeast,
        right: &BLUE,
    },
    Condition::AmountCompare {
        left: &GREEN,
        op: AmountCmp::AtLeast,
        right: &BLACK,
    },
    Condition::AmountCompare {
        left: &GREEN,
        op: AmountCmp::AtLeast,
        right: &RED,
    },
]);

card!(
    index = index::SULAM_DJINN,
    oracle_id = "01e311d2-8fe6-4e64-9575-3ef266985f0b",
    scryfall_id = "7aeab16f-e104-47e7-81c7-b6e0123120d7",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sulam Djinn",
        mana_cost = mana!("{5}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::ModifyPT(-2, -2),
        condition = Some(GREEN_LEADS_OR_TIES)
    ),],
);
