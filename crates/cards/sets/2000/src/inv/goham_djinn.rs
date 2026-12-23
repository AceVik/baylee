//! Goham Djinn — {5}{B} — Creature — Djinn
//! Oracle: {1}{B}: Regenerate this creature.
//! Oracle: This creature gets -2/-2 as long as black is the most common color among all permanents or is tied for most common.
//! Set: INV #107 — Invasion | Scryfall ID: d67796c7-4d93-4c50-8839-bb69e075bc42 | Oracle ID: e9db02fb-78e2-44b3-9e1b-ef0148234337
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
static BLACK_LEADS_OR_TIES: Condition = Condition::All(&[
    Condition::AmountCompare {
        left: &BLACK,
        op: AmountCmp::AtLeast,
        right: &Amount::Fixed(1),
    },
    Condition::AmountCompare {
        left: &BLACK,
        op: AmountCmp::AtLeast,
        right: &WHITE,
    },
    Condition::AmountCompare {
        left: &BLACK,
        op: AmountCmp::AtLeast,
        right: &BLUE,
    },
    Condition::AmountCompare {
        left: &BLACK,
        op: AmountCmp::AtLeast,
        right: &RED,
    },
    Condition::AmountCompare {
        left: &BLACK,
        op: AmountCmp::AtLeast,
        right: &GREEN,
    },
]);

card!(
    index = index::GOHAM_DJINN,
    oracle_id = "e9db02fb-78e2-44b3-9e1b-ef0148234337",
    scryfall_id = "d67796c7-4d93-4c50-8839-bb69e075bc42",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Goham Djinn",
        mana_cost = mana!("{5}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{B}"),
            &[Effect::regenerate(TargetSpec::ThisObject)]
        ),
        static_ability!(
            Filter::This,
            Modifier::ModifyPT(-2, -2),
            condition = Some(BLACK_LEADS_OR_TIES)
        ),
    ],
);
