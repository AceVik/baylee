//! `TargetSpec::PlayerWho`: a target player a further test is true of, as the
//! target is chosen and again as the ability resolves (CR 115.1, 608.2b).

use super::*;
use baylee_cards_dsl::{
    Filter, PlayerRel, PlayerTest, TargetSpec, Trigger, activated, cost, triggered,
};

const PROBER: u32 = 9795;
const CHARM: u32 = 9796;

const fn who(test: PlayerTest) -> TargetSpec {
    TargetSpec::PlayerWho(test)
}

const fn loses(n: u32) -> Effect {
    Effect::LoseLife {
        amount: baylee_cards_dsl::Amount::Fixed(n),
        target: PlayerRel::Chosen,
    }
}

static PROBES: &[AbilityDef] = &[
    activated!(
        cost!("{0}"),
        &[Effect::DealDamage {
            amount: baylee_cards_dsl::Amount::Fixed(1),
            target: TargetSpec::AnyPlayer,
        }],
        target = Some(TargetSpec::AnyPlayer)
    ),
    activated!(
        cost!("{0}"),
        &[loses(1)],
        target = Some(who(PlayerTest::DealtDamageBySource { combat: true }))
    ),
    activated!(
        cost!("{0}"),
        &[loses(1)],
        target = Some(who(PlayerTest::LostLifeThisTurn))
    ),
    activated!(
        cost!("{0}"),
        &[loses(1)],
        target = Some(who(PlayerTest::OtherThan(PlayerRel::You)))
    ),
    activated!(
        cost!(SacrificeSelf),
        &[loses(5)],
        target = Some(who(PlayerTest::DealtDamageBySource { combat: false }))
    ),
    triggered!(
        Trigger::SpellCast(&Filter::Any),
        &[loses(3)],
        targets = Some(TargetReq::one(who(PlayerTest::OtherThan(
            PlayerRel::EventPlayer
        ))))
    ),
];

fn board() -> (Bench, ObjectId) {
    let mut engine = bench_now(
        3_533,
        vec![
            card(
                PROBER,
                creature_face("Prober", "{0}", 2, 2),
                KeywordSet::EMPTY,
                PROBES,
            ),
            card(
                CHARM,
                face("Charm", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[PROBER]).holding(&[CHARM]),
            Seat::default(),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let prober = the(&engine, ZoneLocation::Battlefield, PROBER);
    (engine, prober)
}

/// Whom the pending question offers.
#[track_caller]
fn offered(engine: &Bench) -> Vec<PlayerId> {
    let Pending::ChooseTargets { player_options, .. } = engine.pending() else {
        panic!("a player was expected, got {:?}", engine.pending());
    };
    player_options.clone()
}

#[track_caller]
fn aim_at(engine: &mut Bench, player: PlayerId) {
    let action = PlayerAction::ChooseTargets {
        objects: Vec::new(),
        players: vec![player],
    };
    engine.apply(me(), action).unwrap();
}

fn may_use(engine: &Bench, source: ObjectId, index: u32) -> bool {
    offer(engine).1.abilities.contains(&(source, index))
}

#[test]
fn a_target_player_was_dealt_damage_or_lost_life() {
    let (mut engine, prober) = board();
    for index in [1, 2, 4] {
        assert!(!may_use(&engine, prober, index), "{index}: nobody yet");
    }
    activate(&mut engine, me(), prober, 0);
    aim_at(&mut engine, them());
    settle(&mut engine, me());
    assert!(!may_use(&engine, prober, 1), "it was no combat damage");
    activate(&mut engine, me(), prober, 2);
    assert_eq!(offered(&engine), [them()]);
    aim_at(&mut engine, them());
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 18);
    // The source is gone as the target is looked at again.
    activate(&mut engine, me(), prober, 4);
    assert_eq!(offered(&engine), [them()]);
    aim_at(&mut engine, them());
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, PROBER).is_empty());
    assert_eq!(life(&engine, them()), 13);
}

#[test]
fn another_player_is_neither_you_nor_the_one_it_is_about() {
    let (mut engine, prober) = board();
    let others = [them(), PlayerId::new(2)];
    activate(&mut engine, me(), prober, 3);
    assert_eq!(offered(&engine), others);
    aim_at(&mut engine, them());
    settle(&mut engine, me());
    let card = the(&engine, ZoneLocation::Hand(me()), CHARM);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    assert_eq!(offered(&engine), others, "not the player who cast it");
    aim_at(&mut engine, others[1]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, others[1]), 17);
}
