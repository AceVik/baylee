//! "Whenever you tap an untapped creature an opponent controls" (*Solitary
//! Sanctuary*, *Hylda of the Icy Crown*): an effect has to tell you to tap
//! it. An opponent told to tap a creature of their own does it themselves,
//! and an attack or a cost is nobody's effect (rulings of 01.09.2023).

use super::*;
use baylee_cards_dsl::{Filter, PlayerRel, TargetSpec, Trigger, triggered};

const HALL: u32 = 7662;
const FOLK: u32 = 7663;

const TARGET: u32 = 0;
const EVERYBODYS: u32 = 1;

static HALL_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::TapTarget],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(
        &[Effect::TapAllOf {
            who: PlayerRel::EachPlayer,
            filter: &Filter::CREATURE,
        }],
        None,
    ),
    triggered!(
        Trigger::Taps {
            who: PlayerRel::You,
            filter: &Filter::OPPONENT_CREATURE,
        },
        &[Effect::gain_life(1)]
    ),
];

fn table() -> Bench {
    let mut engine = bench_now(
        7_662,
        vec![
            card(
                HALL,
                face("Hall", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                HALL_ABILITIES,
            ),
            card(
                FOLK,
                creature_face("Folk", "{1}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[HALL, FOLK]).at(20),
            Seat::with(&[HALL, FOLK, FOLK]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn belongs(engine: &Bench, index: u32, seat: PlayerId) -> Vec<ObjectId> {
    objects(engine, ZoneLocation::Battlefield, index)
        .into_iter()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == seat)
        })
        .collect()
}

/// `seat` uses its Hall, at `at` where that is asked, and everything resolves.
fn use_hall(engine: &mut Bench, seat: PlayerId, ability: u32, at: Option<ObjectId>) {
    let hall = belongs(engine, HALL, seat)[0];
    activate(engine, seat, hall, ability);
    if let Some(at) = at {
        engine
            .apply(
                seat,
                PlayerAction::ChooseTargets {
                    objects: vec![at],
                    players: vec![],
                },
            )
            .expect("a creature");
    }
    settle(engine, seat);
}

fn lives(engine: &Bench) -> [i32; 2] {
    [life(engine, me()), life(engine, them())]
}

#[test]
fn only_what_you_tap_and_only_what_was_untapped() {
    let mut engine = table();
    let theirs = belongs(&engine, FOLK, them())[0];
    let mine = belongs(&engine, FOLK, me())[0];
    use_hall(&mut engine, me(), TARGET, Some(mine));
    assert_eq!(lives(&engine), [20, 20], "your own is no opponent's");
    use_hall(&mut engine, me(), TARGET, Some(theirs));
    assert_eq!(lives(&engine), [21, 20]);
    use_hall(&mut engine, me(), TARGET, Some(theirs));
    assert_eq!(lives(&engine), [21, 20], "it was tapped already");
}

#[test]
fn once_for_each_and_not_for_the_other_player() {
    let mut engine = table();
    use_hall(&mut engine, me(), EVERYBODYS, None);
    assert_eq!(lives(&engine), [22, 20], "two of theirs, and it was you");
}

#[test]
fn a_creature_that_attacks_is_tapped_by_nobodys_effect() {
    let mut engine = table();
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == them()),
    );
    let theirs = belongs(&engine, FOLK, them())[0];
    engine
        .apply(
            them(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(theirs, baylee_core::ids::Defender::Player(me()))],
            },
        )
        .expect("it may attack");
    let tapped = engine
        .state()
        .object(theirs)
        .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED));
    assert!(tapped);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20, "no life for it");
}

#[test]
fn a_player_told_to_tap_their_own_does_it_themselves() {
    let mut engine = table();
    let theirs = belongs(&engine, FOLK, them())[0];
    assert!(engine.state.set_tapped(theirs, true));
    engine
        .state
        .record_tap_by(theirs, true, Cause::Effect, Some(them()));
    engine.refresh_offer();
    settle(&mut engine, me());
    assert_eq!(lives(&engine), [20, 20]);
    let other = belongs(&engine, FOLK, them())[1];
    assert!(engine.state.set_tapped(other, true));
    engine
        .state
        .record_tap_by(other, true, Cause::Effect, Some(me()));
    engine.refresh_offer();
    settle(&mut engine, me());
    assert_eq!(lives(&engine), [21, 20], "the same, had it been you");
}
