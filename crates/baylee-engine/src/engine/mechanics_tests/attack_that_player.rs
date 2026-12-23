//! "Until the end of your next turn, target creature attacks that player each
//! combat if able": the player is known to the resolution alone.

use super::*;
use baylee_cards_dsl::{Duration, Filter, Modifier, PlayerRel, TargetReq, TargetSpec};
use baylee_core::ids::Defender;

const DRIVER: u32 = 99_795;
const OX: u32 = 99_796;

static DRIVE: &[AbilityDef] = &[AbilityDef::Activated {
    cost: Cost::FREE,
    effects: &[Effect::AddTempModifier {
        target: TargetSpec::Object(&Filter::CREATURE),
        modifier: Modifier::MustAttackPlayer(PlayerRel::SecondTargetPlayerOrController),
        duration: Duration::UntilEndOfYourNextTurn,
    }],
    targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    second_targets: Some(TargetReq::one(TargetSpec::AnyOpponent)),
    third_targets: None,
    timing: ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: baylee_cards_dsl::ActivationZone::Battlefield,
    limit: ActivationLimit::Unlimited,
    x_value: baylee_cards_dsl::ActivationX::Any,
    cost_reduction: None,
}];

fn to_my_attack(engine: &mut Bench, after: u32) {
    walk_until(engine, |e| {
        e.state().turn.number > after
            && matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me())
    });
}

fn attack(engine: &mut Bench, ox: ObjectId, at: Option<PlayerId>) -> bool {
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: at
                    .map(|player| (ox, Defender::Player(player)))
                    .into_iter()
                    .collect(),
            },
        )
        .is_ok()
}

/// The ox has to attack the third player, where the rules know that player.
fn aimed(revision: u16, seed: u64) -> (Bench, ObjectId) {
    let third = PlayerId::new(2);
    let mut engine = bench_at(
        revision,
        seed,
        vec![
            card(
                DRIVER,
                face("Driver", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                DRIVE,
            ),
            card(OX, creature_face("Ox", "{0}", 1, 4), KeywordSet::EMPTY, &[]),
        ],
        [Seat::with(&[DRIVER, OX]), Seat::default(), Seat::default()],
    );
    to_main(&mut engine, me());
    let ox = the(&engine, ZoneLocation::Battlefield, OX);
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, 0);
    for (objects, players) in [(vec![ox], vec![]), (vec![], vec![third])] {
        engine
            .apply(me(), PlayerAction::ChooseTargets { objects, players })
            .expect("a legal target");
    }
    settle(&mut engine, me());
    (engine, ox)
}

/// Before rules revision 6 the player was lost, and nobody had to be attacked.
#[test]
fn older_games_ask_for_no_attack() {
    let (mut engine, ox) = aimed(5, 852);
    let turn = engine.state().turn.number;
    to_my_attack(&mut engine, turn - 1);
    assert!(attack(&mut engine, ox, None));
}

#[test]
fn a_creature_attacks_that_player_until_the_end_of_the_next_turn() {
    let third = PlayerId::new(2);
    let (mut engine, ox) = aimed(baylee_core::preset::RULES_REVISION, 851);
    for _ in 0..2 {
        let turn = engine.state().turn.number;
        to_my_attack(&mut engine, turn - 1);
        assert!(!attack(&mut engine, ox, None), "it has to attack");
        assert!(!attack(&mut engine, ox, Some(them())), "and that player");
        assert!(attack(&mut engine, ox, Some(third)));
        let turn = engine.state().turn.number;
        walk_until(&mut engine, |e| e.state().turn.number > turn);
    }
    let turn = engine.state().turn.number;
    to_my_attack(&mut engine, turn - 1);
    assert!(attack(&mut engine, ox, None), "the next turn is over");
}
