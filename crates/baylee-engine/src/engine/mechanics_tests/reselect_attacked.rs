//! "You may reselect which player or permanent that creature is attacking"
//! (CR 508.7), played by cards nobody printed.
//!
//! - The ability's controller chooses, for anybody's attacker, among the
//!   opponents of the attacker's controller and their planeswalkers
//!   (508.7c); the attacker deals its damage there.
//! - It is still considered to have attacked what it was declared against
//!   (508.7a), which is what melee counts.
//! - With several creatures the player says which one is meant first.
//! - "Which player" offers no planeswalker.
//! - A duel without a planeswalker has one answer, and no question.

use super::*;
use baylee_cards_dsl::{Amount, Filter, ReselectedAttackers, TargetSpec};
use baylee_core::ids::Defender;

const TOOL: u32 = 7530;
const RAIDER: u32 = 7531;
const SAGE: u32 = 7532;
const SCOUT: u32 = 7533;

const ONE: u32 = 0;
const EACH: u32 = 1;
const PLAYER_ONLY: u32 = 2;
/// Of the Raider: one life for each opponent it attacked this combat.
const COUNT: u32 = 0;

static ATTACKING: Filter = Filter::And(&[Filter::CREATURE, Filter::Attacking]);

static TOOL_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::ReselectAttacked {
            creatures: ReselectedAttackers::Targets,
            players_only: false,
        }],
        Some(TargetReq::one(TargetSpec::Object(&ATTACKING))),
    ),
    free(
        &[Effect::ReselectAttacked {
            creatures: ReselectedAttackers::All(&ATTACKING),
            players_only: false,
        }],
        None,
    ),
    free(
        &[Effect::ReselectAttacked {
            creatures: ReselectedAttackers::Targets,
            players_only: true,
        }],
        Some(TargetReq::one(TargetSpec::Object(&ATTACKING))),
    ),
];
static RAIDER_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::GainLife {
        amount: Amount::OpponentsYouAttackedThisCombat,
    }],
    None,
)];

fn seat(index: u8) -> PlayerId {
    PlayerId::new(index)
}

/// Seat 0 attacks seat 1 with a Raider (3) and a Scout (1); seat 1 has the
/// Tool, and priority in the declare attackers step. The last seat has a
/// planeswalker.
fn attacked<const N: usize>() -> (Bench, ObjectId, ObjectId) {
    let creature = |index, name, power, abilities| {
        card(
            index,
            creature_face(name, "{0}", power, 5),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let boards: [Seat; N] = std::array::from_fn(|seat| {
        let board: &[u32] = [&[RAIDER, SCOUT] as &[u32], &[TOOL], &[SAGE], &[]][seat];
        Seat::with(board).at(20)
    });
    let mut engine = bench_now(
        7_530,
        vec![
            card(
                TOOL,
                face("Tool", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                TOOL_ABILITIES,
            ),
            card(
                SAGE,
                FaceDef {
                    loyalty: Some(4),
                    ..face("Sage", "{0}", TypeSet::PLANESWALKER)
                },
                KeywordSet::EMPTY,
                &[],
            ),
            creature(RAIDER, "Raider", 3, RAIDER_ABILITIES),
            creature(SCOUT, "Scout", 1, &[]),
        ],
        boards,
    );
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let raider = the(&engine, ZoneLocation::Battlefield, RAIDER);
    let scout = the(&engine, ZoneLocation::Battlefield, SCOUT);
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (raider, Defender::Player(them())),
                    (scout, Defender::Player(them())),
                ],
            },
        )
        .expect("the attack is legal");
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    (engine, raider, scout)
}

fn use_tool(engine: &mut Bench, index: u32, target: Option<ObjectId>) {
    let tool = the(engine, ZoneLocation::Battlefield, TOOL);
    activate(engine, them(), tool, index);
    if let Some(target) = target {
        engine
            .apply(
                them(),
                PlayerAction::ChooseTargets {
                    objects: vec![target],
                    players: vec![],
                },
            )
            .expect("an attacking creature");
    }
    let step = engine.state().turn.step;
    walk_until(engine, |e| {
        e.state().zones.stack_is_empty() || !matches!(e.pending(), Pending::Priority { .. })
    });
    assert_eq!(engine.state().turn.step, step);
}

/// Answers a question of the Tool's controller and returns what was offered.
fn say_player(engine: &mut Bench, player: PlayerId) -> Vec<PlayerId> {
    let Pending::ChoosePlayer {
        player: asked,
        options,
    } = engine.pending().clone()
    else {
        panic!("no player question: {:?}", engine.pending());
    };
    assert_eq!(asked, them(), "the ability's controller chooses");
    engine
        .apply(asked, PlayerAction::ChoosePlayer(player))
        .expect("an offered player");
    options
}

fn say_objects(engine: &mut Bench, objects: Vec<ObjectId>) -> Vec<ObjectId> {
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("no object question: {:?}", engine.pending());
    };
    assert_eq!(player, them(), "the ability's controller chooses");
    engine
        .apply(player, PlayerAction::ChooseObjects { objects })
        .expect("an offered object");
    options
}

fn defender(engine: &Bench, creature: ObjectId) -> Option<Defender> {
    engine.state().combat.defender_of(creature)
}

fn to_second_main(engine: &mut Bench) {
    walk_until(engine, |e| e.state().turn.phase == Phase::SecondMain);
}

#[test]
fn an_attacker_is_sent_to_another_player() {
    let (mut engine, raider, scout) = attacked::<4>();
    use_tool(&mut engine, ONE, Some(raider));
    let offered = say_player(&mut engine, seat(3));
    assert_eq!(
        offered,
        vec![them(), seat(2), seat(3)],
        "never its own controller"
    );
    assert_eq!(defender(&engine, raider), Some(Defender::Player(seat(3))));
    assert_eq!(defender(&engine, scout), Some(Defender::Player(them())));
    to_second_main(&mut engine);
    assert_eq!(life(&engine, them()), 19, "only the Scout");
    assert_eq!(life(&engine, seat(3)), 17);
}

#[test]
fn an_attacker_is_sent_to_a_planeswalker_or_stays() {
    for walker in [true, false] {
        let (mut engine, raider, _) = attacked::<4>();
        let sage = the(&engine, ZoneLocation::Battlefield, SAGE);
        use_tool(&mut engine, ONE, Some(raider));
        say_player(&mut engine, seat(2));
        let picked = if walker { vec![sage] } else { vec![] };
        assert_eq!(say_objects(&mut engine, picked), vec![sage]);
        to_second_main(&mut engine);
        let loyalty = engine
            .state()
            .object(sage)
            .map(|o| o.counters.get(baylee_cards_dsl::CounterKind::Loyalty));
        assert_eq!(loyalty, Some(if walker { 1 } else { 4 }));
        assert_eq!(life(&engine, seat(2)), if walker { 20 } else { 17 });
    }
}

#[test]
fn it_still_attacked_the_player_it_was_declared_against() {
    let (mut engine, raider, _) = attacked::<4>();
    let before = engine.state().snapshot_hash();
    use_tool(&mut engine, ONE, Some(raider));
    say_player(&mut engine, seat(3));
    assert_ne!(engine.state().snapshot_hash(), before);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    activate(&mut engine, me(), raider, COUNT);
    walk_until(&mut engine, |e| e.state().zones.stack_is_empty());
    assert_eq!(life(&engine, me()), 21, "one opponent attacked, not two");
}

#[test]
fn of_several_creatures_the_player_says_which_until_none_is_left_to_say() {
    let (mut engine, raider, scout) = attacked::<4>();
    use_tool(&mut engine, EACH, None);
    assert_eq!(say_objects(&mut engine, vec![scout]), vec![raider, scout]);
    say_player(&mut engine, seat(3));
    assert_eq!(say_objects(&mut engine, vec![]), vec![raider]);
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    assert_eq!(defender(&engine, raider), Some(Defender::Player(them())));
    assert_eq!(defender(&engine, scout), Some(Defender::Player(seat(3))));
}

#[test]
fn which_player_offers_no_planeswalker() {
    let (mut engine, raider, _) = attacked::<4>();
    use_tool(&mut engine, PLAYER_ONLY, Some(raider));
    say_player(&mut engine, seat(2));
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
    assert_eq!(defender(&engine, raider), Some(Defender::Player(seat(2))));
}

#[test]
fn a_duel_without_planeswalkers_asks_nothing() {
    for ability in [ONE, EACH] {
        let (mut engine, raider, _) = attacked::<2>();
        use_tool(&mut engine, ability, (ability == ONE).then_some(raider));
        assert!(matches!(engine.pending(), Pending::Priority { .. }));
        assert_eq!(defender(&engine, raider), Some(Defender::Player(them())));
    }
}
