//! Soulflayer — {4}{B}{B} — Creature — Demon
//! Oracle: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Oracle: If a creature card with flying was exiled with this creature's delve ability, this creature has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, reach, trample, and vigilance.
//! Set: C20 #138 — Commander 2020 | Scryfall ID: e249a406-6783-4502-952a-27ec744a38b3 | Oracle ID: d45cf9b1-d916-48bf-8b99-60cd09230a4b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static FLAYED_FLYING: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FLYING)]);
static FLAYED_FIRST_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::FIRST_STRIKE),
]);
static FLAYED_DOUBLE_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE),
]);
static FLAYED_DEATHTOUCH: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::DEATHTOUCH)]);
static FLAYED_HASTE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::HASTE)]);
static FLAYED_HEXPROOF: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::HEXPROOF)]);
static FLAYED_INDESTRUCTIBLE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::INDESTRUCTIBLE),
]);
static FLAYED_LIFELINK: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::LIFELINK)]);
static FLAYED_REACH: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::REACH)]);
static FLAYED_TRAMPLE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::TRAMPLE)]);
static FLAYED_VIGILANCE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::VIGILANCE)]);

card!(
    index = index::SOULFLAYER,
    oracle_id = "d45cf9b1-d916-48bf-8b99-60cd09230a4b",
    scryfall_id = "e249a406-6783-4502-952a-27ec744a38b3",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Soulflayer",
        mana_cost = mana!("{4}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DEMON],
        power = Some(4),
        toughness = Some(4),
        delve = true,
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_FLYING,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_FIRST_STRIKE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DOUBLE_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_DOUBLE_STRIKE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_DEATHTOUCH,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HASTE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_HASTE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HEXPROOF),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_HEXPROOF,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_INDESTRUCTIBLE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::LIFELINK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_LIFELINK,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::REACH),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_REACH,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::TRAMPLE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_TRAMPLE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::VIGILANCE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FLAYED_VIGILANCE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::HexproofFromOf(Donors::ExiledWithSource(&Filter::CREATURE))
        ),
    ],
);
