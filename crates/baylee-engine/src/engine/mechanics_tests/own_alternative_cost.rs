//! "If its [prowl, spectacle, evoke] cost was paid" asks for the card's own
//! alternative cost, not for one another card offers (CR 118.9, 702.74a).

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{
    AltCastPrice, AltCastZones, AltCondition, AlternativeCost, Amount, Condition, Filter, Modifier,
    PlayerRel, Trigger, spell, static_ability, triggered,
};

const OMNISCIENCE: u32 = 99_800;
const SPELL: u32 = 99_801;
const ELEMENTAL: u32 = 99_802;

/// "You may cast spells from your hand without paying their mana costs."
static OMNISCIENT: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::MayCastWithAltCost {
        who: PlayerRel::You,
        zones: AltCastZones::AnyPermitted,
        grant_zone_permission: false,
        allow_lands: false,
        with_flash: false,
        max_mana_value: None,
        once_per_turn: false,
        price: AltCastPrice::Mana(ManaCost::ZERO),
    }
)];
static OWN_COST: &[AlternativeCost] = &[AlternativeCost {
    cost: Cost::FREE,
    condition: AltCondition::Always,
}];
static GAINS: &[AbilityDef] = &[spell!(&[Effect::IfCondition {
    condition: Condition::AltCostPaid,
    then: &[Effect::GainLife {
        amount: Amount::Fixed(5),
    }],
    otherwise: &[],
}])];
static EVOKED: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefieldEvoked,
    &[Effect::SacrificeSelf]
)];

/// Casts `card` at `revision` for its own cost or through Omniscience.
fn cast(revision: u16, card_index: u32, own: bool) -> Bench {
    let spell = card(
        SPELL,
        FaceDef {
            alternative_costs: OWN_COST,
            ..face("Spell", "{9}", TypeSet::SORCERY)
        },
        KeywordSet::EMPTY,
        GAINS,
    );
    let elemental = card(
        ELEMENTAL,
        FaceDef {
            alternative_costs: OWN_COST,
            ..creature_face("Elemental", "{9}", 3, 3)
        },
        KeywordSet::EMPTY,
        EVOKED,
    );
    let enchantment = card(
        OMNISCIENCE,
        face("Omniscience", "{9}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        OMNISCIENT,
    );
    let mut engine = bench_at(
        revision,
        800,
        vec![enchantment, spell, elemental],
        [
            Seat::with(&[OMNISCIENCE]).holding(&[SPELL, ELEMENTAL]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    let id = the(&engine, ZoneLocation::Hand(me()), card_index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: id })
        .expect("two ways to cast it");
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("the two ways are offered: {:?}", engine.pending())
    };
    let way = options
        .iter()
        .position(|option| matches!(option.kind, CastModeKind::Alternative(_)) == own)
        .expect("the way is on the list");
    engine
        .apply(me(), PlayerAction::ChooseMode(way))
        .expect("a way that was offered");
    settle(&mut engine, me());
    engine
}

#[test]
fn only_the_cards_own_cost_counts_as_paid() {
    let now = baylee_core::preset::RULES_REVISION;
    assert_eq!(life(&cast(now, SPELL, true), me()), 25);
    assert_eq!(life(&cast(now, SPELL, false), me()), 20);
    // COMPAT(rules_revision 6): below it any alternative cost counted.
    assert_eq!(life(&cast(5, SPELL, false), me()), 25);
}

#[test]
fn an_evoke_creature_cast_for_nothing_stays() {
    let on_board = |engine: &Bench| objects(engine, ZoneLocation::Battlefield, ELEMENTAL).len();
    let now = baylee_core::preset::RULES_REVISION;
    assert_eq!(on_board(&cast(now, ELEMENTAL, true)), 0);
    assert_eq!(on_board(&cast(now, ELEMENTAL, false)), 1);
    // COMPAT(rules_revision 6): below it the creature was sacrificed.
    assert_eq!(on_board(&cast(5, ELEMENTAL, false)), 0);
}
