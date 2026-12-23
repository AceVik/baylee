//! Korvold, Gleeful Glutton — {5}{B}{R}{G} — Legendary Creature — Dragon Noble
//! Oracle: This spell costs {1} less to cast for each card type among permanents you've sacrificed this turn.
//! Oracle: Flying, trample, haste
//! Oracle: Whenever Korvold deals combat damage to a player, put X +1/+1 counters on Korvold and draw X cards, where X is the number of permanent types among cards in your graveyard.
//! Set: WOC #26 — Wilds of Eldraine Commander | Scryfall ID: f766370c-0b20-4999-8232-3f13534c2f7e | Oracle ID: 99e89098-bc55-4297-9407-ab9256b609da
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// One when a card of this type lies in your graveyard.
const fn has(condition: &'static Condition) -> Amount {
    Amount::IfCondition {
        condition,
        then: &Amount::Fixed(1),
        otherwise: &Amount::Fixed(0),
    }
}

static ARTIFACTS: Condition = Condition::GraveyardTypesAmongAtLeast {
    types: TypeSet::ARTIFACT,
    minimum: 1,
};
static BATTLES: Condition = Condition::GraveyardTypesAmongAtLeast {
    types: TypeSet::BATTLE,
    minimum: 1,
};
static CREATURES: Condition = Condition::GraveyardTypesAmongAtLeast {
    types: TypeSet::CREATURE,
    minimum: 1,
};
static ENCHANTMENTS: Condition = Condition::GraveyardTypesAmongAtLeast {
    types: TypeSet::ENCHANTMENT,
    minimum: 1,
};
static LANDS: Condition = Condition::GraveyardTypesAmongAtLeast {
    types: TypeSet::LAND,
    minimum: 1,
};
static PLANESWALKERS: Condition = Condition::GraveyardTypesAmongAtLeast {
    types: TypeSet::PLANESWALKER,
    minimum: 1,
};

/// The permanent types among cards in your graveyard (CR 110.4).
const PERMANENT_TYPES: Amount = Amount::Sum {
    left: &Amount::Sum {
        left: &Amount::Sum {
            left: &has(&ARTIFACTS),
            right: &has(&BATTLES),
        },
        right: &Amount::Sum {
            left: &has(&CREATURES),
            right: &has(&ENCHANTMENTS),
        },
    },
    right: &Amount::Sum {
        left: &has(&LANDS),
        right: &has(&PLANESWALKERS),
    },
};

card!(
    index = index::KORVOLD_GLEEFUL_GLUTTON,
    oracle_id = "99e89098-bc55-4297-9407-ab9256b609da",
    scryfall_id = "f766370c-0b20-4999-8232-3f13534c2f7e",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING
        .union(KeywordSet::TRAMPLE)
        .union(KeywordSet::HASTE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Korvold, Gleeful Glutton",
        mana_cost = mana!("{5}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DRAGON, subtypes::creature::NOBLE],
        power = Some(4),
        toughness = Some(4),
        cost_reduction = Some(CostReduction::PerCount {
            amount: Amount::DistinctSacrificedCardTypesThisTurn(PlayerRel::You),
            each: 1
        }),
    ),],
    abilities = &[triggered!(
        Trigger::DealsCombatDamageToPlayer(&Filter::This),
        &[
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: PERMANENT_TYPES
            },
            Effect::DrawCards {
                amount: PERMANENT_TYPES
            }
        ]
    ),],
);
