//! Concerted Effort — {2}{W}{W} — Enchantment
//! Oracle: At the beginning of each upkeep, creatures you control gain flying until end of turn if a creature you control has flying. The same is true for fear, first strike, double strike, landwalk, protection, trample, and vigilance.
//! Set: RAV #8 — Ravnica: City of Guilds | Scryfall ID: 4afa3367-eb7e-4c92-96a1-2b6865b24f52 | Oracle ID: fd4236e5-6a2c-45ec-afb3-cd4fc516fbf1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OWNED_FLYING: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::FLYING),
]);
static OWNED_FEAR: Filter =
    Filter::And(&[Filter::YOUR_CREATURE, Filter::HasKeyword(KeywordSet::FEAR)]);
static OWNED_FIRST_STRIKE: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::FIRST_STRIKE),
]);
static OWNED_DOUBLE_STRIKE: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE),
]);
static OWNED_PLAINSWALK: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::PLAINSWALK),
]);
static OWNED_ISLANDWALK: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::ISLANDWALK),
]);
static OWNED_SWAMPWALK: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::SWAMPWALK),
]);
static OWNED_MOUNTAINWALK: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::MOUNTAINWALK),
]);
static OWNED_FORESTWALK: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::FORESTWALK),
]);
static OWNED_TRAMPLE: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::TRAMPLE),
]);
static OWNED_VIGILANCE: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasKeyword(KeywordSet::VIGILANCE),
]);

card!(
    index = index::CONCERTED_EFFORT,
    oracle_id = "fd4236e5-6a2c-45ec-afb3-cd4fc516fbf1",
    scryfall_id = "4afa3367-eb7e-4c92-96a1-2b6865b24f52",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Concerted Effort",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::EachPlayer
        },
        &[
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_FLYING,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FLYING,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_FEAR,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FEAR,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_FIRST_STRIKE,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FIRST_STRIKE,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_DOUBLE_STRIKE,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::DOUBLE_STRIKE,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_PLAINSWALK,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::PLAINSWALK,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_ISLANDWALK,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::ISLANDWALK,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_SWAMPWALK,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::SWAMPWALK,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_MOUNTAINWALK,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::MOUNTAINWALK,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_FORESTWALK,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FORESTWALK,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_TRAMPLE,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::TRAMPLE,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::CountOf {
                        filter: &OWNED_VIGILANCE,
                        zone: ZoneSel::Battlefield
                    },
                    1
                ),
                then: &[Effect::PumpFilter {
                    filter: &Filter::YOUR_CREATURE,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::VIGILANCE,
                    duration: Duration::UntilEndOfTurn
                }],
                otherwise: &[]
            },
            Effect::continuous(
                &Filter::YOUR_CREATURE,
                Modifier::AsItBegins(AtTheStart::LandwalkOf(Donors::Permanents(
                    &Filter::YOUR_CREATURE
                ))),
                Duration::UntilEndOfTurn
            ),
            Effect::continuous(
                &Filter::YOUR_CREATURE,
                Modifier::AsItBegins(AtTheStart::ProtectionOf(Donors::Permanents(
                    &Filter::YOUR_CREATURE
                ))),
                Duration::UntilEndOfTurn
            ),
        ]
    ),],
);
