//! How many creatures attack one defender (`StaticRule::AttackedByAtMost`,
//! `StaticRule::YouAreAttackedByAtMost`, CR 508.1c, 508.1d) and how often a
//! power-up ability is activated (`StaticRule::PowerUpOnceMore`), played by
//! permanents nobody printed.

use super::*;
use crate::choice::AnswerFault;
use baylee_cards_dsl::prelude::{activated, cost, static_ability};
use baylee_cards_dsl::{CostReduction, Filter, Modifier, PlayerRel, StaticRule};
use baylee_core::ids::Defender;

const LANE: u32 = 9761;
const GUARD: u32 = 9762;
const WALKER: u32 = 9763;
const BEAR: u32 = 9764;
const RAGER: u32 = 9765;
const HUNTER: u32 = 9766;
const HERO: u32 = 9767;
const STAR: u32 = 9768;

static YOUR_WALKERS: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);

static LANE_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::YouAreAttackedByAtMost(1))
)];
/// Said by the planeswalkers themselves: the permanent only grants it.
static GUARD_AB: &[AbilityDef] = &[static_ability!(
    YOUR_WALKERS,
    Modifier::GrantStatic {
        filter: &Filter::This,
        modifier: &Modifier::Rule(StaticRule::AttackedByAtMost(1)),
    }
)];
static RAGER_AB: &[AbilityDef] = &[static_ability!(Filter::This, Modifier::AttacksEachCombat)];
static HUNTER_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::MustAttackPlayer(PlayerRel::EachOpponent)
)];
static HERO_AB: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::gain_life(1)],
    once_per_permanent = true,
    cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)
)];
static STAR_AB: &[AbilityDef] = &[static_ability!(
    Filter::ControlledByYou,
    Modifier::Rule(StaticRule::PowerUpOnceMore)
)];

fn cards() -> Vec<&'static CardDef> {
    let creature = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{1}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let enchantment = |index, name, abilities| {
        card(
            index,
            face(name, "{1}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let walker = FaceDef {
        loyalty: Some(3),
        ..face("Walker", "{3}", TypeSet::PLANESWALKER)
    };
    vec![
        enchantment(LANE, "Lane", LANE_AB),
        enchantment(GUARD, "Guard", GUARD_AB),
        card(WALKER, walker, KeywordSet::EMPTY, &[]),
        creature(BEAR, "Bear", &[]),
        creature(RAGER, "Rager", RAGER_AB),
        creature(HUNTER, "Hunter", HUNTER_AB),
        creature(HERO, "Hero", HERO_AB),
        enchantment(STAR, "Star", STAR_AB),
    ]
}

/// The other player at the question what attacks, `mine` opposite it.
fn attacked(mine: &[u32], theirs: &[u32]) -> Bench {
    let mut engine = bench(1, cards(), [Seat::with(mine), Seat::with(theirs)]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == them()),
    );
    engine
}

fn declare(engine: &mut Bench, attackers: Vec<(ObjectId, Defender)>) -> Result<(), String> {
    engine
        .apply(them(), PlayerAction::DeclareAttackers { attackers })
        .map(|_| ())
        .map_err(|fault| fault.to_string())
}

#[test]
fn a_cap_on_one_defender_leaves_the_others_open() {
    let me = Defender::Player(me());
    // Lane: one at the player. Guard: one at the planeswalker.
    for (rule, capped_is_the_player) in [(LANE, true), (GUARD, false)] {
        let board = || {
            let engine = attacked(&[rule, WALKER], &[BEAR, BEAR, BEAR]);
            let walker = Defender::Planeswalker(the(&engine, ZoneLocation::Battlefield, WALKER));
            let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
            let (capped, open) = if capped_is_the_player {
                (me, walker)
            } else {
                (walker, me)
            };
            (engine, bears, capped, open)
        };
        let (mut engine, bears, capped, open) = board();
        let refused = declare(&mut engine, vec![(bears[0], capped), (bears[1], capped)]);
        assert!(refused.unwrap_err().contains("too many creatures"));
        declare(
            &mut engine,
            vec![(bears[0], capped), (bears[1], open), (bears[2], open)],
        )
        .expect("one there and any number elsewhere");
    }
}

/// As many as can attack must (CR 508.1d): one at the player, the others at
/// the planeswalker, and only one there where that is capped too.
#[test]
fn what_must_attack_attacks_where_there_is_room() {
    for (mine, least) in [
        (&[LANE][..], 1),
        (&[LANE, WALKER][..], 3),
        (&[LANE, GUARD, WALKER][..], 2),
    ] {
        let mut engine = attacked(mine, &[RAGER, RAGER, RAGER]);
        let Pending::ChooseAttackers {
            minimum_required,
            required,
            ..
        } = engine.pending().clone()
        else {
            unreachable!("walked to it");
        };
        assert_eq!(
            (minimum_required, required.len()),
            (Some(least), 3),
            "{mine:?}"
        );
        let fewer: Vec<_> = required[..least as usize - 1]
            .iter()
            .map(|&id| (id, Defender::Player(me())))
            .take(1)
            .collect();
        if fewer.len() + 1 == least as usize {
            let refused = declare(&mut engine, fewer).unwrap_err();
            assert!(
                refused.contains(AnswerFault::MustAttack.reason()),
                "{refused}"
            );
        }
        let answer = crate::choice::timeout_answer(engine.pending()).expect("an attack");
        engine.apply(them(), answer).expect("a legal declaration");
        assert_eq!(engine.state().combat.attackers().len(), least as usize);
    }
}

/// Two are bound to attack the player and one can: the other is held to nothing
/// and may attack the planeswalker (CR 508.1d).
#[test]
fn who_finds_the_place_taken_is_free() {
    for second_goes_too in [false, true] {
        let mut engine = attacked(&[LANE, WALKER], &[HUNTER, HUNTER]);
        let walker = Defender::Planeswalker(the(&engine, ZoneLocation::Battlefield, WALKER));
        let hunters = objects(&engine, ZoneLocation::Battlefield, HUNTER);
        assert!(declare(&mut engine, vec![(hunters[0], walker)]).is_err());
        let mut attackers = vec![(hunters[1], Defender::Player(me()))];
        if second_goes_too {
            attackers.push((hunters[0], walker));
        }
        declare(&mut engine, attackers).expect("one of them obeys");
    }
}

/// Once each, once more with the helper, and never a third time, in a later
/// turn either.
#[test]
fn a_power_up_ability_is_activated_once_more() {
    for (helpers, uses) in [
        (&[HERO][..], 1),
        (&[HERO, STAR][..], 2),
        (&[HERO, STAR, STAR][..], 3),
    ] {
        let mut engine = bench(2, cards(), [Seat::with(helpers), Seat::default()]);
        to_main(&mut engine, me());
        let hero = the(&engine, ZoneLocation::Battlefield, HERO);
        let start = life(&engine, me());
        let offered = |engine: &Bench| offer(engine).1.abilities.contains(&(hero, 0));
        for _ in 0..uses {
            assert!(offered(&engine));
            activate(&mut engine, me(), hero, 0);
            settle(&mut engine, me());
        }
        assert!(!offered(&engine), "{uses} and no more");
        to_main(&mut engine, them());
        to_main(&mut engine, me());
        assert!(!offered(&engine), "nor in a later turn");
        assert_eq!(life(&engine, me()), start + uses);
    }
}
