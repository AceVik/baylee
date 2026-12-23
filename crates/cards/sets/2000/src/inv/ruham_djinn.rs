//! Ruham Djinn — {5}{W} — Creature — Djinn
//! Oracle: First strike
//! Oracle: This creature gets -2/-2 as long as white is the most common color among all permanents or is tied for most common.
//! Set: INV #35 — Invasion | Scryfall ID: a46c7718-1ecc-418c-b213-13be9de5cb7f | Oracle ID: 16ad3b64-a87f-47e8-8e7b-b97bf084a3d2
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
static WHITE_LEADS_OR_TIES: Condition = Condition::All(&[
    Condition::AmountCompare {
        left: &WHITE,
        op: AmountCmp::AtLeast,
        right: &Amount::Fixed(1),
    },
    Condition::AmountCompare {
        left: &WHITE,
        op: AmountCmp::AtLeast,
        right: &BLUE,
    },
    Condition::AmountCompare {
        left: &WHITE,
        op: AmountCmp::AtLeast,
        right: &BLACK,
    },
    Condition::AmountCompare {
        left: &WHITE,
        op: AmountCmp::AtLeast,
        right: &RED,
    },
    Condition::AmountCompare {
        left: &WHITE,
        op: AmountCmp::AtLeast,
        right: &GREEN,
    },
]);

card!(
    index = index::RUHAM_DJINN,
    oracle_id = "16ad3b64-a87f-47e8-8e7b-b97bf084a3d2",
    scryfall_id = "a46c7718-1ecc-418c-b213-13be9de5cb7f",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ruham Djinn",
        mana_cost = mana!("{5}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::ModifyPT(-2, -2),
        condition = Some(WHITE_LEADS_OR_TIES)
    ),],
);
