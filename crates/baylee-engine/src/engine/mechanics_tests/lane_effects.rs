//! Sentences of effects, modes and choices, played by cards nobody printed.
//!
//! - **"Only if you've been attacked this step"** (CR 508.6): true for the
//!   player a declared creature attacks, and it stays true once that
//!   creature is gone; a planeswalker of theirs under attack, and another
//!   player under attack, are neither.
//! - **"Choose up to one —" on a trigger**: declining puts nothing on the
//!   stack (CR 603.3c), and a game of an older rules revision still does.

use super::*;
use baylee_cards_dsl::{Condition, Filter, StepKind, TargetSpec, Trigger};
use baylee_core::ids::Defender;

const RAIDER: u32 = 7500;
const STAND: u32 = 7501;
const REMOVAL: u32 = 7502;
const WALKER: u32 = 7503;
const CHOOSER: u32 = 7504;

static UNDER_ATTACK: Condition = Condition::All(&[
    Condition::DuringStep(StepKind::DeclareAttackers),
    Condition::YouWereAttackedThisCombat,
]);
static STAND_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::gain_life(3)],
    condition = Some(UNDER_ATTACK)
)];
static REMOVAL_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::bounce(TargetSpec::Object(
        &Filter::ATTACKING_CREATURE
    ))],
    targets = Some(TargetReq::one(TargetSpec::Object(
        &Filter::ATTACKING_CREATURE
    ))),
    condition = Some(UNDER_ATTACK)
)];

static CHOOSER_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::modal_triggered!(
    Trigger::ETB,
    &[
        baylee_cards_dsl::mode!(&[Effect::gain_life(3)]),
        baylee_cards_dsl::mode!(&[]),
    ]
)];

fn seat2() -> PlayerId {
    PlayerId::new(2)
}

/// Three seats: mine has the raider, each other one the two instants, and
/// the second a planeswalker.
fn combat_board() -> Bench {
    let instant = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    bench_now(
        7_501,
        vec![
            card(
                RAIDER,
                creature_face("Raider", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            instant(STAND, "Stand", STAND_ABILITIES),
            instant(REMOVAL, "Removal", REMOVAL_ABILITIES),
            card(
                WALKER,
                FaceDef {
                    loyalty: Some(4),
                    ..face("Walker", "{0}", TypeSet::PLANESWALKER)
                },
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[RAIDER]),
            Seat::with(&[WALKER]).holding(&[STAND, REMOVAL]),
            Seat::default().holding(&[STAND, REMOVAL]),
        ],
    )
}

/// Whether `seat` holds priority in the declare attackers step of my turn
/// with nothing on the stack.
fn answers_the_attack(engine: &Bench, seat: PlayerId) -> bool {
    engine.state().turn.step == crate::turn::Step::DeclareAttackers
        && engine.state().zones.stack_is_empty()
        && matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat)
}

/// Attacks with the raider and gives `seat` priority in the declare
/// attackers step.
fn attack(engine: &mut Bench, defender: Defender, seat: PlayerId) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let raider = the(engine, ZoneLocation::Battlefield, RAIDER);
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(raider, defender)],
            },
        )
        .expect("the raider attacks");
    walk_until(engine, |e| answers_the_attack(e, seat));
}

fn castable(engine: &Bench, seat: PlayerId, index: u32) -> bool {
    let (player, legal) = offer(engine);
    assert_eq!(player, seat, "the seat asked holds priority");
    legal
        .castable
        .contains(&the(engine, ZoneLocation::Hand(seat), index))
}

#[test]
fn a_player_under_attack_may_answer_even_once_the_attacker_is_gone() {
    let mut engine = combat_board();
    attack(&mut engine, Defender::Player(them()), them());
    assert!(castable(&engine, them(), STAND));

    let removal = the(&engine, ZoneLocation::Hand(them()), REMOVAL);
    engine
        .apply(them(), PlayerAction::CastSpell { card: removal })
        .expect("the removal is cast");
    if let Pending::ChooseTargets { player, .. } = engine.pending().clone() {
        let raider = the(&engine, ZoneLocation::Battlefield, RAIDER);
        engine
            .apply(
                player,
                PlayerAction::ChooseTargets {
                    objects: vec![raider],
                    players: vec![],
                },
            )
            .expect("the raider is the target");
    }
    walk_until(&mut engine, |e| answers_the_attack(e, them()));
    assert_eq!(
        objects(&engine, ZoneLocation::Hand(me()), RAIDER).len(),
        1,
        "the raider is out of combat"
    );
    assert!(
        castable(&engine, them(), STAND),
        "you were attacked this step, whoever is left of the attack"
    );
}

#[test]
fn somebody_else_or_a_planeswalker_under_attack_is_not_you() {
    let mut engine = combat_board();
    attack(&mut engine, Defender::Player(them()), seat2());
    assert!(
        !castable(&engine, seat2(), STAND),
        "another player is attacked"
    );

    let mut engine = combat_board();
    let walker = the(&engine, ZoneLocation::Battlefield, WALKER);
    attack(&mut engine, Defender::Planeswalker(walker), them());
    assert!(
        !castable(&engine, them(), STAND),
        "a planeswalker you control is attacked, not you"
    );
}

/// Casts the creature that says "choose up to one —" and answers with the
/// mode numbered `mode`; how many abilities stand on the stack after that.
fn after_choosing(rules_revision: u16, mode: usize) -> (Bench, usize) {
    let mut engine = bench_at(
        rules_revision,
        7_504,
        vec![card(
            CHOOSER,
            creature_face("Chooser", "{0}", 2, 2),
            KeywordSet::EMPTY,
            CHOOSER_ABILITIES,
        )],
        [Seat::default().at(20).holding(&[CHOOSER]), Seat::default()],
    );
    to_main(&mut engine, me());
    let chooser = the(&engine, ZoneLocation::Hand(me()), CHOOSER);
    engine
        .apply(me(), PlayerAction::CastSpell { card: chooser })
        .expect("the creature is cast");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    engine
        .apply(me(), PlayerAction::ChooseMode(mode))
        .expect("a mode of the trigger");
    let stacked = engine.state().zones.list(ZoneLocation::Stack).len();
    (engine, stacked)
}

#[test]
fn declining_every_mode_of_a_trigger_leaves_nothing_on_the_stack() {
    let (mut engine, stacked) = after_choosing(6, 1);
    assert_eq!(stacked, 0, "no mode, no ability on the stack");
    assert!(matches!(engine.pending(), Pending::Priority { player, .. } if *player == me()));
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20);

    let (mut engine, stacked) = after_choosing(6, 0);
    assert_eq!(stacked, 1, "a chosen mode goes on the stack");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 23);

    // COMPAT(rules_revision 6)
    let (_, stacked) = after_choosing(5, 1);
    assert_eq!(stacked, 1, "an older game plays as it was recorded");
}
