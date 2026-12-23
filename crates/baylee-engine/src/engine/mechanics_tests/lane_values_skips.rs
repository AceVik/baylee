//! Parts of turns a player skips once (`Effect::SkipNext`, CR 614.10).

use super::*;
use baylee_cards_dsl::{
    Filter, Modifier, PlayerRel, SkippedPart, TargetSpec, activated, static_ability,
};

const WARD: u32 = 99_840;
const STASIS: u32 = 99_841;
const FILLER: u32 = 99_842;

const UNTAP: u32 = 0;
const DRAW: u32 = 1;
const NEXT_TURN: u32 = 2;
const THIS_TURN: u32 = 3;
const TAP_ALL: u32 = 4;

macro_rules! skip {
    ($part:expr) => {
        activated!(
            Cost::FREE,
            &[Effect::SkipNext {
                player: PlayerRel::Chosen,
                part: $part,
            }],
            target = Some(TargetSpec::AnyPlayer)
        )
    };
}

static WARDS: &[AbilityDef] = &[
    skip!(SkippedPart::UntapStep),
    skip!(SkippedPart::DrawStep),
    skip!(SkippedPart::CombatPhasesOfNextTurn),
    skip!(SkippedPart::CombatPhaseThisTurn),
    activated!(
        Cost::FREE,
        &[Effect::TapAll {
            filter: &Filter::HasType(TypeSet::ARTIFACT),
        }]
    ),
];

static STASES: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::SkipUntapStep {
        who: PlayerRel::EachPlayer,
    }
)];

fn board(seed: u64, mine: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let thing =
        |index, name, abilities| card(index, face(name, "{0}", TypeSet::ARTIFACT), none, abilities);
    let cards = vec![
        thing(WARD, "Ward", WARDS),
        thing(STASIS, "Stasis", STASES),
        thing(FILLER, "Filler", &[]),
    ];
    let mut engine = bench(seed, cards, [Seat::with(mine), Seat::with(&[FILLER])]);
    to_main(&mut engine, me());
    engine
}

fn use_on(engine: &mut Bench, ability: u32, player: PlayerId) {
    let ward = the(engine, ZoneLocation::Battlefield, WARD);
    activate(engine, me(), ward, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![player],
            },
        )
        .expect("a legal target");
    settle(engine, me());
}

fn tap_all(engine: &mut Bench) {
    let ward = the(engine, ZoneLocation::Battlefield, WARD);
    activate(engine, me(), ward, TAP_ALL);
    settle(engine, me());
}

fn next_upkeep(engine: &mut Bench, seat: PlayerId) {
    let turn = engine.state().turn.number;
    walk_until(engine, |e| {
        e.state().turn.number > turn && holds_priority_in(e, seat, crate::turn::Step::Upkeep)
    });
}

fn tapped(engine: &Bench, index: u32) -> bool {
    let id = the(engine, ZoneLocation::Battlefield, index);
    let object = engine.state().object(id).expect("on the battlefield");
    object.status.contains(crate::object::Status::TAPPED)
}

/// Whether `seat`'s next combat phase comes this turn, or in its next one.
fn has_combat(engine: &mut Bench, seat: PlayerId) -> bool {
    use crate::turn::Phase;
    walk_until(engine, |e| {
        e.state().turn.active == seat
            && matches!(e.state().turn.phase, Phase::Combat | Phase::SecondMain)
    });
    engine.state().turn.phase == Phase::Combat
}

/// Each time is one untap step (CR 614.10a), and only that player's.
#[test]
fn an_untap_step_is_skipped_as_often_as_it_was_said() {
    let mut engine = board(841, &[WARD]);
    tap_all(&mut engine);
    use_on(&mut engine, UNTAP, them());
    use_on(&mut engine, UNTAP, them());
    for left in [1, 0] {
        next_upkeep(&mut engine, them());
        assert!(tapped(&engine, FILLER), "{left} left");
        assert_eq!(engine.state().pending_skips.len(), left);
        next_upkeep(&mut engine, me());
        assert!(!tapped(&engine, WARD), "mine untap");
    }
    next_upkeep(&mut engine, them());
    assert!(!tapped(&engine, FILLER));
}

/// What another effect skips anyway uses nothing up (CR 614.10a).
#[test]
fn a_step_that_is_skipped_anyway_leaves_the_skip_waiting() {
    let mut engine = board(842, &[WARD, STASIS]);
    use_on(&mut engine, UNTAP, them());
    next_upkeep(&mut engine, them());
    assert_eq!(engine.state().pending_skips.len(), 1);
}

#[test]
fn a_draw_step_is_skipped_once() {
    let mut engine = board(843, &[WARD]);
    let hand = |engine: &Bench| engine.state().zones.list(ZoneLocation::Hand(them())).len();
    let before = hand(&engine);
    use_on(&mut engine, DRAW, them());
    to_main(&mut engine, them());
    assert_eq!(hand(&engine), before, "no draw step");
    to_main(&mut engine, me());
    to_main(&mut engine, them());
    assert_eq!(hand(&engine), before + 1);
}

/// "All combat phases of their next turn", said twice, is the same turn.
#[test]
fn a_turn_without_combat() {
    let mut engine = board(844, &[WARD]);
    use_on(&mut engine, NEXT_TURN, them());
    use_on(&mut engine, NEXT_TURN, them());
    assert!(has_combat(&mut engine, me()), "not mine");
    assert!(!has_combat(&mut engine, them()), "none in their next turn");
    next_upkeep(&mut engine, me());
    assert!(has_combat(&mut engine, them()), "the turn after has one");
}

/// "Their next combat phase this turn" is this turn's or none.
#[test]
fn a_combat_phase_of_this_turn_only() {
    let mut engine = board(845, &[WARD]);
    use_on(&mut engine, THIS_TURN, them());
    use_on(&mut engine, THIS_TURN, me());
    assert!(!has_combat(&mut engine, me()));
    assert!(has_combat(&mut engine, them()), "it was not their turn");
    next_upkeep(&mut engine, me());
    assert!(has_combat(&mut engine, me()), "once");
}
