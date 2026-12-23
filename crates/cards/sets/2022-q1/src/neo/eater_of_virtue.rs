//! Eater of Virtue — {1} — Legendary Artifact — Equipment
//! Oracle: Whenever equipped creature dies, exile it.
//! Oracle: Equipped creature gets +2/+0.
//! Oracle: As long as a card exiled with Eater of Virtue has flying, equipped creature has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance.
//! Oracle: Equip {1}
//! Set: NEO #245 — Kamigawa: Neon Dynasty | Scryfall ID: 34d92077-d7b2-4996-848f-fd4917e2fb42 | Oracle ID: b6f8cc3b-b8f1-4b1a-8768-eddcb0631d80
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EATEN_FLYING: Filter = Filter::HasKeyword(KeywordSet::FLYING);
static EATEN_FIRST_STRIKE: Filter = Filter::HasKeyword(KeywordSet::FIRST_STRIKE);
static EATEN_DOUBLE_STRIKE: Filter = Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE);
static EATEN_DEATHTOUCH: Filter = Filter::HasKeyword(KeywordSet::DEATHTOUCH);
static EATEN_HASTE: Filter = Filter::HasKeyword(KeywordSet::HASTE);
static EATEN_HEXPROOF: Filter = Filter::HasKeyword(KeywordSet::HEXPROOF);
static EATEN_INDESTRUCTIBLE: Filter = Filter::HasKeyword(KeywordSet::INDESTRUCTIBLE);
static EATEN_LIFELINK: Filter = Filter::HasKeyword(KeywordSet::LIFELINK);
static EATEN_MENACE: Filter = Filter::HasKeyword(KeywordSet::MENACE);
static EATEN_REACH: Filter = Filter::HasKeyword(KeywordSet::REACH);
static EATEN_TRAMPLE: Filter = Filter::HasKeyword(KeywordSet::TRAMPLE);
static EATEN_VIGILANCE: Filter = Filter::HasKeyword(KeywordSet::VIGILANCE);

card!(
    index = index::EATER_OF_VIRTUE,
    oracle_id = "b6f8cc3b-b8f1-4b1a-8768-eddcb0631d80",
    scryfall_id = "34d92077-d7b2-4996-848f-fd4917e2fb42",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Eater of Virtue",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::exile_linked(TargetSpec::EventObject)]
        ),
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(2, 0)),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_FLYING,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_FIRST_STRIKE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::DOUBLE_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_DOUBLE_STRIKE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_DEATHTOUCH,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::HASTE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_HASTE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::HEXPROOF),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_HEXPROOF,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_INDESTRUCTIBLE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::LIFELINK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_LIFELINK,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::MENACE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_MENACE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::REACH),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_REACH,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::TRAMPLE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_TRAMPLE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::AddKeyword(KeywordSet::VIGILANCE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &EATEN_VIGILANCE,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::ProtectionBy(ProtectionBy::Of(Donors::ExiledWithSource(&Filter::Any)))
        ),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::HexproofFromOf(Donors::ExiledWithSource(&Filter::Any))
        ),
        equip!("{1}"),
    ],
);
