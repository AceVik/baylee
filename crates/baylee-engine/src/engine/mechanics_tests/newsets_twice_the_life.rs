//! "If enchanted player would lose life, they lose twice that much life
//! instead" (`DeedInstead::LoseTwiceTheLife`, CR 614.1a, 119.3, 119.4).
use super::*;
use baylee_cards_dsl::static_ability::Modifier;
use baylee_cards_dsl::{Amount, DeedInstead, Filter, PlayerRel, TargetReq, TargetSpec};
use baylee_cards_dsl::{activated, cost, spell, static_ability};
use baylee_core::generated::subtypes::enchantment;

const TOOL: u32 = 8180;
const CURSE: u32 = 8181;

const HURT: u32 = 0;
const DRAIN: u32 = 1;
const PAY: u32 = 2;
const HEAL: u32 = 3;

const fn hurts(who: PlayerRel) -> Effect {
    Effect::DealDamage {
        amount: Amount::Fixed(3),
        target: TargetSpec::Player(who),
    }
}

static TOOLS: &[AbilityDef] = &[
    activated!(cost!(""), &[hurts(PlayerRel::EachPlayer)]),
    activated!(
        cost!(""),
        &[Effect::LoseLife {
            amount: Amount::Fixed(2),
            target: PlayerRel::EachPlayer,
        }]
    ),
    activated!(cost!(PayLife(2)), &[Effect::gain_life(0)]),
    activated!(cost!(""), &[Effect::gain_life(1)]),
];
static CURSES: &[AbilityDef] = &[
    spell!(
        &[Effect::AttachSelf {
            target: TargetSpec::AnyPlayer,
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),
    static_ability!(
        Filter::Any,
        Modifier::DoesInstead(DeedInstead::LoseTwiceTheLife {
            who: PlayerRel::EnchantedPlayer,
        })
    ),
];
static FLOORED: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::DamageLifeLossFloor {
        players: PlayerRel::EachPlayer,
        minimum: 1,
    }
)];
static UNTOUCHED: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::LifeTotalCantChange {
        who: PlayerRel::EachPlayer,
    }
)];
const FLOOR: u32 = 8182;
const LOCK: u32 = 8183;

/// `curses` of them on the opponent, and what else is on my side.
fn board(curses: usize, mine: &[u32]) -> Bench {
    let permanent = |index, abilities| {
        card(
            index,
            face("Test Tool", "{1}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let curse = FaceDef {
        subtypes: &[enchantment::AURA, enchantment::CURSE],
        ..face("Test Curse", "{0}", TypeSet::ENCHANTMENT)
    };
    let hand = vec![CURSE; curses];
    let mut engine = bench_now(
        8180,
        vec![
            permanent(TOOL, TOOLS),
            permanent(FLOOR, FLOORED),
            permanent(LOCK, UNTOUCHED),
            card(CURSE, curse, KeywordSet::EMPTY, CURSES),
        ],
        [Seat::with(mine).holding(&hand), Seat::with(&[TOOL])],
    );
    to_main(&mut engine, me());
    for card in objects(&engine, ZoneLocation::Hand(me()), CURSE) {
        engine
            .apply(me(), PlayerAction::CastSpell { card })
            .expect("free");
        engine
            .apply(me(), PlayerAction::ChoosePlayer(them()))
            .expect("a player");
        settle(&mut engine, me());
    }
    engine
}

fn tool(engine: &Bench, seat: PlayerId) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, TOOL)
        .into_iter()
        .find(|id| engine.state().object(*id).expect("in play").controller == seat)
        .expect("a Tool")
}

/// Uses my Tool and says how much each of us has lost.
fn lost(engine: &mut Bench, ability: u32) -> [i32; 2] {
    let before = [life(engine, me()), life(engine, them())];
    let source = tool(engine, me());
    activate(engine, me(), source, ability);
    settle(engine, me());
    [
        before[0] - life(engine, me()),
        before[1] - life(engine, them()),
    ]
}

#[test]
fn damage_and_an_effect_cost_the_enchanted_player_twice_the_life() {
    for (curses, times) in [(0, 1), (1, 2), (2, 4)] {
        let mut engine = board(curses, &[TOOL]);
        assert_eq!(lost(&mut engine, HURT), [3, 3 * times], "{curses} damage");
        let mut engine = board(curses, &[TOOL]);
        assert_eq!(lost(&mut engine, DRAIN), [2, 2 * times], "{curses} effect");
    }
    let mut engine = board(1, &[TOOL]);
    let _ = lost(&mut engine, HURT);
    let dealt =
        engine.journal().entries().iter().all(
            |entry| !matches!(entry.event, GameEvent::DamageDealt { amount, .. } if amount != 3),
        );
    assert!(dealt, "the damage itself is not doubled");
}

/// A payment is a loss as well (CR 119.4); a gain is none.
#[test]
fn a_payment_costs_twice_the_life_and_a_gain_stays_as_it_is() {
    let mut engine = board(1, &[TOOL]);
    assert_eq!(lost(&mut engine, PAY), [2, 0], "mine is my own");
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    let theirs = tool(&engine, them());
    let before = life(&engine, them());
    activate(&mut engine, them(), theirs, PAY);
    assert_eq!(before - life(&engine, them()), 4);
    settle(&mut engine, them());
    activate(&mut engine, them(), theirs, HEAL);
    settle(&mut engine, them());
    assert_eq!(before - life(&engine, them()), 3);
}

/// A floor holds back what is lost twice, and a life total that can't change
/// does not change by damage either.
#[test]
fn twice_the_life_keeps_to_a_floor_and_to_a_total_that_cant_change() {
    let mut engine = board(1, &[TOOL, FLOOR]);
    engine.state.players[1].life = 5;
    assert_eq!(lost(&mut engine, HURT), [3, 4]);
    let mut engine = board(1, &[TOOL, LOCK]);
    assert_eq!(lost(&mut engine, HURT), [0, 0]);
    assert_eq!(lost(&mut engine, DRAIN), [0, 0]);
}
