//! Cairn Wanderer — {4}{B} — Creature — Shapeshifter
//! Oracle: Changeling (This card is every creature type.)
//! Oracle: As long as a creature card with flying is in a graveyard, this creature has flying. The same is true for fear, first strike, double strike, deathtouch, haste, landwalk, lifelink, protection, reach, trample, shroud, and vigilance.
//! Set: C20 #130 — Commander 2020 | Scryfall ID: f84b53c7-10db-40f6-a1d4-0baab88355e5 | Oracle ID: a549d54f-2640-455c-8a93-bef4df2f9e8b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BURIED_FLYING: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FLYING)]);
static BURIED_FEAR: Filter = Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FEAR)]);
static BURIED_FIRST_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::FIRST_STRIKE),
]);
static BURIED_DOUBLE_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE),
]);
static BURIED_DEATHTOUCH: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::DEATHTOUCH)]);
static BURIED_HASTE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::HASTE)]);
static BURIED_PLAINSWALK: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::PLAINSWALK)]);
static BURIED_ISLANDWALK: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::ISLANDWALK)]);
static BURIED_SWAMPWALK: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::SWAMPWALK)]);
static BURIED_MOUNTAINWALK: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasKeyword(KeywordSet::MOUNTAINWALK),
]);
static BURIED_FORESTWALK: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::FORESTWALK)]);
static BURIED_LIFELINK: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::LIFELINK)]);
static BURIED_REACH: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::REACH)]);
static BURIED_TRAMPLE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::TRAMPLE)]);
static BURIED_SHROUD: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::SHROUD)]);
static BURIED_VIGILANCE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::VIGILANCE)]);

card!(
    index = index::CAIRN_WANDERER,
    oracle_id = "a549d54f-2640-455c-8a93-bef4df2f9e8b",
    scryfall_id = "f84b53c7-10db-40f6-a1d4-0baab88355e5",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::CHANGELING,
    faces = &[face!(
        name = "Cairn Wanderer",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_FLYING,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FEAR),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_FEAR,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_FIRST_STRIKE,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DOUBLE_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_DOUBLE_STRIKE,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_DEATHTOUCH,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HASTE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_HASTE,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::PLAINSWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_PLAINSWALK,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::ISLANDWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_ISLANDWALK,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::SWAMPWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_SWAMPWALK,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::MOUNTAINWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_MOUNTAINWALK,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FORESTWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_FORESTWALK,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::LIFELINK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_LIFELINK,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::REACH),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_REACH,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::TRAMPLE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_TRAMPLE,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::SHROUD),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_SHROUD,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::VIGILANCE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &BURIED_VIGILANCE,
                    zone: ZoneSel::GraveyardAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::LandwalkOf(Donors::InGraveyards(&Filter::CREATURE))
        ),
        static_ability!(
            Filter::This,
            Modifier::ProtectionBy(ProtectionBy::Of(Donors::InGraveyards(&Filter::CREATURE)))
        ),
    ],
);
