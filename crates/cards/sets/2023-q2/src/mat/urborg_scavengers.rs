//! Urborg Scavengers — {2}{B} — Creature — Spirit
//! Oracle: Whenever this creature enters or attacks, exile target card from a graveyard. Put a +1/+1 counter on this creature.
//! Oracle: This creature has flying as long as a card exiled with it has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.
//! Set: MAT #15 — March of the Machine: The Aftermath | Scryfall ID: 4dbb4d8f-8ae3-4052-9c6a-e56e96cec832 | Oracle ID: d27f3338-4900-49eb-9d8b-994afd524abe
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const ANY_GRAVEYARD_CARD: TargetSpec =
    TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::EachPlayer);

/// "Whenever this creature enters or attacks": one instruction, two events.
const SCAVENGE: &[Effect] = &[
    Effect::ExileTargetsWithSource,
    Effect::AddCounterFilter {
        filter: &Filter::This,
        kind: CounterKind::P1P1,
        amount: Amount::Fixed(1),
    },
];

/// "As long as a card exiled with it has" the ability the filter names.
const fn exiled_with_it(has: &'static Filter) -> Option<Condition> {
    Some(Condition::AmountAtLeast(
        Amount::CountOf {
            filter: has,
            zone: ZoneSel::LinkedExile,
        },
        1,
    ))
}

static FLYING: Filter = Filter::HasKeyword(KeywordSet::FLYING);
static FIRST_STRIKE: Filter = Filter::HasKeyword(KeywordSet::FIRST_STRIKE);
static DOUBLE_STRIKE: Filter = Filter::HasKeyword(KeywordSet::DOUBLE_STRIKE);
static DEATHTOUCH: Filter = Filter::HasKeyword(KeywordSet::DEATHTOUCH);
static HASTE: Filter = Filter::HasKeyword(KeywordSet::HASTE);
static HEXPROOF: Filter = Filter::HasKeyword(KeywordSet::HEXPROOF);
static INDESTRUCTIBLE: Filter = Filter::HasKeyword(KeywordSet::INDESTRUCTIBLE);
static LIFELINK: Filter = Filter::HasKeyword(KeywordSet::LIFELINK);
static MENACE: Filter = Filter::HasKeyword(KeywordSet::MENACE);
static REACH: Filter = Filter::HasKeyword(KeywordSet::REACH);
static TRAMPLE: Filter = Filter::HasKeyword(KeywordSet::TRAMPLE);
static VIGILANCE: Filter = Filter::HasKeyword(KeywordSet::VIGILANCE);

card!(
    index = index::URBORG_SCAVENGERS,
    oracle_id = "d27f3338-4900-49eb-9d8b-994afd524abe",
    scryfall_id = "4dbb4d8f-8ae3-4052-9c6a-e56e96cec832",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Urborg Scavengers",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            SCAVENGE,
            targets = Some(TargetReq::one(ANY_GRAVEYARD_CARD))
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            SCAVENGE,
            targets = Some(TargetReq::one(ANY_GRAVEYARD_CARD))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FLYING),
            condition = exiled_with_it(&FLYING)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE),
            condition = exiled_with_it(&FIRST_STRIKE)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DOUBLE_STRIKE),
            condition = exiled_with_it(&DOUBLE_STRIKE)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH),
            condition = exiled_with_it(&DEATHTOUCH)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HASTE),
            condition = exiled_with_it(&HASTE)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::HEXPROOF),
            condition = exiled_with_it(&HEXPROOF)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE),
            condition = exiled_with_it(&INDESTRUCTIBLE)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::LIFELINK),
            condition = exiled_with_it(&LIFELINK)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::MENACE),
            condition = exiled_with_it(&MENACE)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::REACH),
            condition = exiled_with_it(&REACH)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::TRAMPLE),
            condition = exiled_with_it(&TRAMPLE)
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeyword(KeywordSet::VIGILANCE),
            condition = exiled_with_it(&VIGILANCE)
        ),
    ],
);
