//! Rayami, First of the Fallen — {1}{B}{G}{U} — Legendary Creature — Vampire
//! Oracle: If a nontoken creature would die, exile that card with a blood counter on it instead.
//! Oracle: As long as an exiled creature card with a blood counter on it has flying, Rayami has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance.
//! Set: C19 #48 — Commander 2019 | Scryfall ID: 6997ad62-f34c-4490-aee4-6d5c08e14709 | Oracle ID: f196ae91-be5c-461b-a69f-aecb538923b4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::counters;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static FALLEN: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
]);
static FALLEN_FLYING: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::FLYING),
]);
static FALLEN_FIRST_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::FIRST_STRIKE),
]);
static FALLEN_DOUBLE_STRIKE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE),
]);
static FALLEN_DEATHTOUCH: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::DEATHTOUCH),
]);
static FALLEN_HASTE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::HASTE),
]);
static FALLEN_HEXPROOF: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::HEXPROOF),
]);
static FALLEN_INDESTRUCTIBLE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::INDESTRUCTIBLE),
]);
static FALLEN_LIFELINK: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::LIFELINK),
]);
static FALLEN_MENACE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::MENACE),
]);
static FALLEN_REACH: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::REACH),
]);
static FALLEN_TRAMPLE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::TRAMPLE),
]);
static FALLEN_VIGILANCE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CountersAtLeast(counters::BLOOD, 1),
    Filter::HasKeyword(KeywordSet::VIGILANCE),
]);

card!(
    index = index::RAYAMI_FIRST_OF_THE_FALLEN,
    oracle_id = "f196ae91-be5c-461b-a69f-aecb538923b4",
    scryfall_id = "6997ad62-f34c-4490-aee4-6d5c08e14709",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rayami, First of the Fallen",
        mana_cost = mana!("{1}{B}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[
        AbilityDef::Replacement(ReplacementRule::ExileInsteadOfGraveyard {
            filter: &Filter::NONTOKEN_CREATURE,
            origin: Some(ZoneRef::Battlefield),
            owner: None,
            controller_lki: None,
            damaged_by: DamagedByScope::Any,
            link_to_source: false,
            counter: Some(counters::BLOOD)
        }),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_FLYING,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_FIRST_STRIKE,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DOUBLE_STRIKE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_DOUBLE_STRIKE,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_DEATHTOUCH,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HASTE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_HASTE,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HEXPROOF),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_HEXPROOF,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_INDESTRUCTIBLE,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::LIFELINK),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_LIFELINK,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::MENACE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_MENACE,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::REACH),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_REACH,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::TRAMPLE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_TRAMPLE,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::VIGILANCE),
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &FALLEN_VIGILANCE,
                    zone: ZoneSel::ExileAll
                },
                1
            ))
        ),
        static_ability!(
            Filter::This,
            Modifier::ProtectionBy(ProtectionBy::Of(Donors::InExile(&FALLEN)))
        ),
        static_ability!(
            Filter::This,
            Modifier::HexproofFromOf(Donors::InExile(&FALLEN))
        ),
    ],
);
