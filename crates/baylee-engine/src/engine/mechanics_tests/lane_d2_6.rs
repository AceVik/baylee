//! The static rules of the build package d2-6 that no card of the package
//! itself says: one creature and one defender (CR 508.1c, 702.3b, 702.10b),
//! damage prevented by what its source is to the permanent it hits (CR 615.1a),
//! and a planeswalker that keeps its last loyalty (CR 120.3c).
//!
//! The rules the package's own cards say are played in those cards' tests.

use super::*;
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{CounterKind, DefenderIs, Filter, Modifier, PlayerRel, StaticRule};
use baylee_core::ids::Defender;

const WALKER: u32 = 9851;
const LASTING_WALKER: u32 = 9852;
const SHUNS_THE_PLAYER: u32 = 9853;
const STANDING_GUARD: u32 = 9854;
const EAGER: u32 = 9855;
const GREEN_WARDED: u32 = 9856;
const GREEN: u32 = 9857;
const RED: u32 = 9858;
const GIANT: u32 = 9859;

static LASTING_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::DamageLeavesOneLoyalty)
)];
static SHUNS_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::CantAttackDefender(DefenderIs::Player(
        PlayerRel::Opponent
    )))
)];
static GUARD_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::AttacksDespiteDefenderAgainst(
        DefenderIs::PlaneswalkerOf(PlayerRel::Opponent)
    ))
)];
static EAGER_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::AttacksAsThoughHasteAgainst(DefenderIs::Player(
        PlayerRel::Opponent
    )))
)];
static WARDED_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::PreventDamageAsSeenByIt(
        &Filter::SharesColorWithSource
    ))
)];

fn walker(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    let face = FaceDef {
        loyalty: Some(3),
        ..face("Walker", "{0}", TypeSet::PLANESWALKER)
    };
    card(index, face, KeywordSet::EMPTY, abilities)
}

fn creature(
    index: u32,
    cost: &'static str,
    (power, toughness): (i16, i16),
    keywords: KeywordSet,
    abilities: &'static [AbilityDef],
) -> &'static CardDef {
    let face = creature_face("Creature", cost, power, toughness);
    card(index, face, keywords, abilities)
}

fn cards() -> Vec<&'static CardDef> {
    let no = KeywordSet::EMPTY;
    vec![
        walker(WALKER, &[]),
        walker(LASTING_WALKER, LASTING_AB),
        creature(SHUNS_THE_PLAYER, "{0}", (2, 2), no, SHUNS_AB),
        creature(
            STANDING_GUARD,
            "{0}",
            (2, 2),
            KeywordSet::DEFENDER,
            GUARD_AB,
        ),
        creature(EAGER, "{0}", (2, 2), no, EAGER_AB),
        creature(GREEN_WARDED, "{G}", (2, 2), no, WARDED_AB),
        creature(GREEN, "{G}", (3, 3), no, &[]),
        creature(RED, "{R}", (3, 3), no, &[]),
        creature(GIANT, "{0}", (7, 7), no, &[]),
    ]
}

#[track_caller]
fn on(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Whether the attack is taken; a refused one leaves the question standing.
fn attacks(engine: &mut Bench, attackers: &[(ObjectId, Defender)]) -> bool {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let attackers = attackers.to_vec();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .is_ok()
}

fn loyalty(engine: &Bench, walker: ObjectId) -> Option<u16> {
    let object = engine.state().object(walker)?;
    (object.zone == crate::zone::Zone::Battlefield)
        .then(|| object.counters.get(CounterKind::Loyalty))
}

/// "Can't attack [that player]": the planeswalker beside them is fair game.
#[test]
fn a_creature_is_kept_from_one_defender_only() {
    let mut engine = bench(
        1,
        cards(),
        [Seat::with(&[SHUNS_THE_PLAYER]), Seat::with(&[WALKER])],
    );
    let (creature, walker) = (on(&engine, SHUNS_THE_PLAYER), on(&engine, WALKER));
    assert!(!attacks(
        &mut engine,
        &[(creature, Defender::Player(them()))]
    ));
    assert!(attacks(
        &mut engine,
        &[(creature, Defender::Planeswalker(walker))]
    ));
}

/// A creature kept from the only defender there is may not attack at all, and
/// nobody makes it.
#[test]
fn a_creature_with_nobody_to_attack_is_not_offered() {
    let mut engine = bench(
        1,
        cards(),
        [Seat::with(&[SHUNS_THE_PLAYER, GIANT]), Seat::default()],
    );
    let creature = on(&engine, SHUNS_THE_PLAYER);
    assert!(!attacks(
        &mut engine,
        &[(creature, Defender::Player(them()))]
    ));
    assert!(attacks(&mut engine, &[]));
}

/// "As though it didn't have defender" for planeswalkers alone (CR 702.3b).
#[test]
fn a_defender_attacks_only_whom_the_rule_names() {
    let mut engine = bench(
        2,
        cards(),
        [Seat::with(&[STANDING_GUARD]), Seat::with(&[WALKER])],
    );
    let (guard, walker) = (on(&engine, STANDING_GUARD), on(&engine, WALKER));
    assert!(!attacks(&mut engine, &[(guard, Defender::Player(them()))]));
    assert!(attacks(
        &mut engine,
        &[(guard, Defender::Planeswalker(walker))]
    ));
}

/// "As though it had haste" against the player alone (CR 702.10b), on the turn
/// it was cast; the next turn it attacks anybody.
#[test]
fn a_new_creature_attacks_only_whom_the_rule_names() {
    let mut engine = bench(
        3,
        cards(),
        [
            Seat::with(&[]).holding(&[EAGER, GIANT]),
            Seat::with(&[WALKER]),
        ],
    );
    to_main(&mut engine, me());
    for index in [EAGER, GIANT] {
        let spell = the(&engine, ZoneLocation::Hand(me()), index);
        engine
            .apply(me(), PlayerAction::CastSpell { card: spell })
            .expect("it costs nothing");
        settle(&mut engine, me());
    }
    let (eager, giant) = (on(&engine, EAGER), on(&engine, GIANT));
    let walker = on(&engine, WALKER);
    let player = Defender::Player(them());
    assert!(!attacks(
        &mut engine,
        &[(eager, Defender::Planeswalker(walker))]
    ));
    assert!(!attacks(&mut engine, &[(giant, player)]));
    assert!(attacks(&mut engine, &[(eager, player)]));
    walk_until(&mut engine, |e| e.state().turn.active == them());
    to_main(&mut engine, me());
    assert!(attacks(
        &mut engine,
        &[(eager, Defender::Planeswalker(walker)), (giant, player)]
    ));
}

/// The filter compares source and permanent: the green creature takes nothing
/// from another green one and everything from a red one.
#[test]
fn damage_is_prevented_by_what_the_source_shares_with_its_target() {
    for (blocker, lives) in [(GREEN, true), (RED, false), (GIANT, false)] {
        let mut engine = bench(
            4,
            cards(),
            [Seat::with(&[GREEN_WARDED]), Seat::with(&[blocker])],
        );
        let (warded, other) = (on(&engine, GREEN_WARDED), on(&engine, blocker));
        assert!(attacks(&mut engine, &[(warded, Defender::Player(them()))]));
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
        });
        let blockers = vec![(other, warded)];
        engine
            .apply(them(), PlayerAction::DeclareBlockers { blockers })
            .expect("a legal block");
        walk_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
        assert_eq!(
            !objects(&engine, ZoneLocation::Battlefield, GREEN_WARDED).is_empty(),
            lives,
            "blocked by {blocker}"
        );
        // Only what it is dealt is prevented, never what it deals.
        assert_eq!(engine.state().object(other).map(|o| o.damage), Some(2));
    }
}

/// "Instead all but one of those counters are removed": of three counters two
/// go, of the last one none, and what takes fewer than all is as printed.
#[test]
fn a_planeswalker_keeps_its_last_loyalty() {
    let mut engine = bench(
        5,
        cards(),
        [Seat::with(&[GIANT]), Seat::with(&[LASTING_WALKER])],
    );
    let (giant, walker) = (on(&engine, GIANT), on(&engine, LASTING_WALKER));
    for _ in 0..2 {
        assert!(attacks(
            &mut engine,
            &[(giant, Defender::Planeswalker(walker))]
        ));
        walk_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
        assert_eq!(loyalty(&engine, walker), Some(1));
        walk_until(&mut engine, |e| e.state().turn.active == them());
    }

    let mut engine = bench(
        5,
        cards(),
        [Seat::with(&[STANDING_GUARD]), Seat::with(&[LASTING_WALKER])],
    );
    let (guard, walker) = (on(&engine, STANDING_GUARD), on(&engine, LASTING_WALKER));
    assert!(attacks(
        &mut engine,
        &[(guard, Defender::Planeswalker(walker))]
    ));
    walk_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(loyalty(&engine, walker), Some(1), "two of three");
}
