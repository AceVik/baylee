//! Death-Mask Duplicant — {7} — Artifact Creature — Shapeshifter
//! Oracle: Imprint — {1}: Exile target creature card from your graveyard.
//! Oracle: As long as a card exiled with this creature has flying, this creature has flying. The same is true for fear, first strike, double strike, haste, landwalk, protection, and trample.
//! Set: DST #115 — Darksteel | Scryfall ID: 01e8d67d-3b49-4158-b2bf-8dd0607de51f | Oracle ID: 8bdaa661-861b-4f91-83ea-467e34e11cc3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static MASK_FLYING: Filter = Filter::HasKeyword(KeywordSet::FLYING);
static MASK_FEAR: Filter = Filter::HasKeyword(KeywordSet::FEAR);
static MASK_FIRST_STRIKE: Filter = Filter::HasKeyword(KeywordSet::FIRST_STRIKE);
static MASK_DOUBLE_STRIKE: Filter = Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE);
static MASK_HASTE: Filter = Filter::HasKeyword(KeywordSet::HASTE);
static MASK_PLAINSWALK: Filter = Filter::HasKeyword(KeywordSet::PLAINSWALK);
static MASK_ISLANDWALK: Filter = Filter::HasKeyword(KeywordSet::ISLANDWALK);
static MASK_SWAMPWALK: Filter = Filter::HasKeyword(KeywordSet::SWAMPWALK);
static MASK_MOUNTAINWALK: Filter = Filter::HasKeyword(KeywordSet::MOUNTAINWALK);
static MASK_FORESTWALK: Filter = Filter::HasKeyword(KeywordSet::FORESTWALK);
static MASK_TRAMPLE: Filter = Filter::HasKeyword(KeywordSet::TRAMPLE);

card!(
    index = index::DEATH_MASK_DUPLICANT,
    oracle_id = "8bdaa661-861b-4f91-83ea-467e34e11cc3",
    scryfall_id = "01e8d67d-3b49-4158-b2bf-8dd0607de51f",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Death-Mask Duplicant",
        mana_cost = mana!("{7}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            cost!("{1}"),
            &[Effect::ExileTargetsWithSource],
            target = Some(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &MASK_FLYING,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FEAR),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &MASK_FEAR,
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
                    filter: &MASK_FIRST_STRIKE,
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
                    filter: &MASK_DOUBLE_STRIKE,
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
                    filter: &MASK_HASTE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::PLAINSWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &MASK_PLAINSWALK,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::ISLANDWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &MASK_ISLANDWALK,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::SWAMPWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &MASK_SWAMPWALK,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::MOUNTAINWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &MASK_MOUNTAINWALK,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FORESTWALK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &MASK_FORESTWALK,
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
                    filter: &MASK_TRAMPLE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::LandwalkOf(Donors::ExiledWithSource(&Filter::Any))
        ),
        static_ability!(
            Filter::This,
            Modifier::ProtectionBy(ProtectionBy::Of(Donors::ExiledWithSource(&Filter::Any)))
        ),
    ],
);
