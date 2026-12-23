//! What a loyalty ability cost its permanent (CR 606.4), and how many players
//! had a part in what an instruction did.

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, Modifier, PlayerRel, ThisWay, Trigger, static_ability, triggered,
};

const WALKER: u32 = 99_720;
const WAY: u32 = 99_721;
const DEARER: u32 = 99_722;
const TOOL: u32 = 99_723;
const TRINKET: u32 = 99_724;

static WALKERS: &[AbilityDef] = &[loyalty(1), loyalty(0), loyalty(-1), loyalty(-2)];

const fn loyalty(cost: i8) -> AbilityDef {
    AbilityDef::Loyalty {
        cost,
        effects: &[],
        targets: None,
        second_targets: None,
        third_targets: None,
    }
}

/// "Whenever you activate a loyalty ability, if you removed two or more
/// loyalty counters to activate it, you gain 1 life."
static WAYS: &[AbilityDef] = &[triggered!(
    Trigger::LoyaltyAbilityActivatedFor {
        filter: &Filter::Any,
        who: PlayerRel::You,
        removed: 2,
    },
    &[Effect::GainLife {
        amount: Amount::Fixed(1),
    }]
)];
static DEARERS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::AdjustLoyaltyCost {
        who: PlayerRel::You,
        filter: &Filter::Any,
        delta: -1,
    }
)];
/// "Destroy all artifacts. You gain 1 life for each player who controlled a
/// permanent destroyed this way."
static TOOLS: &[AbilityDef] = &[free(
    &[
        Effect::destroy_all(&Filter::ARTIFACT),
        Effect::GainLife {
            amount: Amount::PlayersThisWay(ThisWay::Destroyed(&Filter::Any)),
        },
    ],
    None,
)];

fn board(mine: &[u32], theirs: &[u32], hand: &[u32]) -> Bench {
    let mut walker = face("Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(3);
    let none = KeywordSet::EMPTY;
    let thing =
        |index, name, types, abilities| card(index, face(name, "{0}", types), none, abilities);
    let cards = vec![
        card(WALKER, walker, none, WALKERS),
        thing(WAY, "Way", TypeSet::ENCHANTMENT, WAYS),
        thing(DEARER, "Dearer", TypeSet::ENCHANTMENT, DEARERS),
        thing(TOOL, "Tool", TypeSet::ENCHANTMENT, TOOLS),
        thing(TRINKET, "Trinket", TypeSet::ARTIFACT, &[]),
    ];
    let mut engine = bench(
        720,
        cards,
        [Seat::with(mine).holding(hand), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

/// My life after I activate the Walker's ability number `index`.
fn after(index: u32, others: &[u32], first: Option<i32>) -> i32 {
    let mut engine = board(others, &[], &[WALKER]);
    let walker = the(&engine, ZoneLocation::Hand(me()), WALKER);
    engine
        .apply(me(), PlayerAction::CastSpell { card: walker })
        .expect("a planeswalker for nothing");
    settle(&mut engine, me());
    let walker = the(&engine, ZoneLocation::Battlefield, WALKER);
    if let Some(taken) = first {
        // Something else took counters off it just before.
        crate::replacement::remove_counters(
            &mut engine.state,
            walker,
            CounterKind::Loyalty,
            u16::try_from(taken).expect("a few"),
        );
        engine.refresh_offer();
    }
    activate(&mut engine, me(), walker, index);
    settle(&mut engine, me());
    life(&engine, me())
}

#[test]
fn a_loyalty_ability_counts_what_was_removed_to_activate_it() {
    assert_eq!(after(3, &[WAY], None), 21, "[-2] took two");
    assert_eq!(after(2, &[WAY], None), 20, "[-1] took one");
    assert_eq!(after(0, &[WAY], None), 20, "[+1] took none");
    assert_eq!(
        after(2, &[WAY, DEARER], None),
        21,
        "[-1] that costs one more"
    );
    assert_eq!(
        after(1, &[WAY], Some(2)),
        20,
        "[0] took none of the two gone"
    );
    assert_eq!(after(3, &[], None), 20);
}

#[test]
fn players_are_counted_by_what_they_lost() {
    for (mine, theirs, players) in [
        (&[TOOL, TRINKET, TRINKET][..], &[TRINKET][..], 2),
        (&[TOOL], &[TRINKET, TRINKET, TRINKET], 1),
        (&[TOOL], &[], 0),
    ] {
        let mut engine = board(mine, theirs, &[]);
        let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
        activate(&mut engine, me(), tool, 0);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + players, "{mine:?} {theirs:?}");
    }
}
