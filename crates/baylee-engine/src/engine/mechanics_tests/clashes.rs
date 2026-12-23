//! A clash with a player the card names, and what goes on about that player
//! (CR 701.30), played by cards nobody printed.
//!
//! - "Clash with an opponent. If you win …, that player …": an opponent is
//!   chosen first, and both branches are about that one (*Captivating
//!   Glance*, *Pollen Lullaby*); "clash with defending player" asks nobody
//!   (*Marvo, Deep Operative*).
//! - "If you win, repeat this process" ends with the first clash that was not
//!   won (*Hoarder's Greed*).
//! - "If you win, you may put that creature on top of its owner's library
//!   instead" returns it to the hand otherwise (*Whirlpool Whelm*).
//! - "… don't untap during their next untap step" is about whatever that
//!   player controls by then (CR 611.2c, *Exhaustion*).

use super::*;
use crate::choice::YesNoPrompt;
use baylee_cards_dsl::{
    Amount, Condition, Filter, PlayerRel, TargetSpec, ThisWay, Trigger, triggered,
};
use baylee_core::ids::Defender;

const GONG: u32 = 7654;
const DUELIST: u32 = 7655;
const TWO: u32 = 7656;
const FIVE: u32 = 7657;
const FIELD: u32 = 7658;

const WITH_ONE: u32 = 0;
const AGAIN: u32 = 1;
const ON_TOP: u32 = 2;
const STAY_TAPPED: u32 = 3;

static CREATURES_AND_LANDS: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Or(&[Filter::CREATURE, Filter::LAND]),
]);

static GONG_ABILITIES: &[AbilityDef] = &[
    free(
        &[
            Effect::ChoosePlayerFrom {
                among: PlayerRel::EachOpponent,
            },
            Effect::ClashWith {
                who: PlayerRel::Chosen,
                on_win: &[Effect::LoseLife {
                    amount: Amount::Fixed(3),
                    target: PlayerRel::Chosen,
                }],
                on_loss: &[Effect::GainLifeFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::Chosen,
                }],
            },
        ],
        None,
    ),
    free(
        &[Effect::RepeatProcess {
            effects: &[
                Effect::gain_life(1),
                Effect::draw(1),
                Effect::Clash {
                    on_win: &[],
                    on_loss: &[],
                },
            ],
            max_times: None,
            pre_condition: None,
            post_condition: Some(Condition::AmountAtLeast(
                Amount::ThisWay(ThisWay::ClashesWon),
                1,
            )),
            optional: false,
            optional_before_first: false,
            per_pass_this_way: true,
        }],
        None,
    ),
    free(
        &[
            Effect::Clash {
                on_win: &[Effect::MayDo {
                    effects: &[Effect::PutTargetOnTopOfLibrary],
                }],
                on_loss: &[],
            },
            Effect::bounce(TargetSpec::Object(&Filter::CREATURE)),
        ],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(
        &[Effect::DontUntapNextUntap {
            who: PlayerRel::Chosen,
            filter: &CREATURES_AND_LANDS,
        }],
        Some(TargetReq::one(TargetSpec::AnyPlayer)),
    ),
];
static DUELIST_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::Attacks,
    &[Effect::ClashWith {
        who: PlayerRel::DefendingPlayer,
        on_win: &[Effect::gain_life(3)],
        on_loss: &[Effect::gain_life(1)],
    }]
)];

/// These permanents for me and for each opponent, and these cards on top of
/// each player's library, the first one uppermost.
fn table<const N: usize>(seats: [&[u32]; N], tops: [&[u32]; N]) -> Bench {
    let mut at = 0;
    let seats = seats.map(|there| {
        at += 1;
        Seat::with(there).holding(tops[at - 1]).at(20)
    });
    let creature = |index, name, cost, abilities| {
        card(
            index,
            creature_face(name, cost, 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_654,
        vec![
            card(
                GONG,
                face("Gong", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                GONG_ABILITIES,
            ),
            creature(DUELIST, "Duelist", "{0}", DUELIST_ABILITIES),
            creature(TWO, "Two", "{2}", &[]),
            creature(FIVE, "Five", "{5}", &[]),
            card(
                FIELD,
                face("Field", "{0}", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        seats,
    );
    to_main(&mut engine, me());
    for (seat, top) in tops.into_iter().enumerate() {
        let seat = PlayerId::new(u8::try_from(seat).expect("a few"));
        for &index in top.iter().rev() {
            let card = objects(&engine, ZoneLocation::Hand(seat), index)[0];
            engine
                .state
                .move_object(
                    card,
                    ZoneLocation::Library(seat),
                    ZonePosition::Top,
                    Cause::DevCommand,
                )
                .expect("onto the library");
        }
    }
    engine
}

/// Goes on until the stack is empty: every card a clash reveals stays on top,
/// `may` answers "you may", and `chosen` is the player taken where one is
/// asked for. Which players were offered.
fn play(engine: &mut Bench, may: bool, chosen: PlayerId) -> Vec<PlayerId> {
    let mut offered = Vec::new();
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::YesNo { player, prompt, .. } => {
                let yes = !matches!(prompt, YesNoPrompt::ClashBottom { .. }) && may;
                engine
                    .apply(player, PlayerAction::YesNo(yes))
                    .expect("answered");
            }
            Pending::ChoosePlayer { player, options } => {
                offered = options;
                engine
                    .apply(player, PlayerAction::ChoosePlayer(chosen))
                    .expect("one of them");
            }
            Pending::Priority { .. } if engine.state().zones.stack_is_empty() => return offered,
            pending => assert!(walk_past(engine, &pending), "{pending:?}"),
        }
    }
    panic!("it never ends: {:?}", engine.pending());
}

fn use_it(engine: &mut Bench, ability: u32) {
    let gong = the(engine, ZoneLocation::Battlefield, GONG);
    activate(engine, me(), gong, ability);
}

fn aim(engine: &mut Bench, objects: Vec<ObjectId>, players: Vec<PlayerId>) {
    engine
        .apply(me(), PlayerAction::ChooseTargets { objects, players })
        .expect("a legal target");
}

#[test]
fn the_opponent_chosen_is_the_one_it_goes_on_about() {
    let third = PlayerId::new(2);
    let mut engine = table(
        [&[GONG], &[], &[]],
        [&[FIVE, FIVE], &[TWO, TWO], &[FIVE, FIVE]],
    );
    let lives = |engine: &Bench| [me(), them(), third].map(|seat| life(engine, seat));
    use_it(&mut engine, WITH_ONE);
    assert_eq!(play(&mut engine, false, them()), vec![them(), third]);
    assert_eq!(lives(&engine), [20, 17, 20], "five against two");
    use_it(&mut engine, WITH_ONE);
    play(&mut engine, false, third);
    assert_eq!(lives(&engine), [20, 17, 21], "a tie is not won");
}

#[test]
fn a_clash_with_the_defending_player_asks_for_nobody() {
    let third = PlayerId::new(2);
    for (at, gained) in [(them(), 23), (third, 21)] {
        let mut engine = table([&[DUELIST], &[], &[]], [&[FIVE], &[TWO], &[FIVE]]);
        let duelist = the(&engine, ZoneLocation::Battlefield, DUELIST);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(duelist, Defender::Player(at))],
                },
            )
            .expect("it may attack");
        assert_eq!(play(&mut engine, false, them()), vec![]);
        assert_eq!(life(&engine, me()), gained);
    }
}

#[test]
fn it_is_repeated_until_a_clash_is_not_won() {
    // Each pass draws the card on top first, and the next one clashes.
    let mut engine = table(
        [&[GONG], &[]],
        [&[TWO, FIVE, FIVE, TWO, FIVE], &[TWO, TWO, TWO]],
    );
    let before = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    use_it(&mut engine, AGAIN);
    play(&mut engine, false, them());
    assert_eq!(life(&engine, me()), 23, "won, won, tied");
    let after = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    assert_eq!(after - before, 3);
}

#[test]
fn a_winner_may_choose_the_library_and_everybody_else_gets_the_hand() {
    let hand = ZoneLocation::Hand(them());
    let library = ZoneLocation::Library(them());
    for (mine, may, to) in [
        (FIVE, true, library),
        (FIVE, false, hand),
        (TWO, true, hand),
    ] {
        let mut engine = table([&[GONG], &[FIVE]], [&[mine], &[TWO]]);
        let five = the(&engine, ZoneLocation::Battlefield, FIVE);
        use_it(&mut engine, ON_TOP);
        aim(&mut engine, vec![five], vec![]);
        play(&mut engine, may, them());
        let top = engine.state().zones.list(to).last().copied();
        assert_eq!(top, Some(five), "{mine} {may}");
    }
}

#[test]
fn what_arrives_until_then_stays_tapped_too() {
    let mut engine = table([&[GONG], &[FIVE, FIELD, GONG]], [&[], &[TWO]]);
    let gong = objects(&engine, ZoneLocation::Battlefield, GONG)
        .into_iter()
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == me())
        })
        .expect("mine");
    activate(&mut engine, me(), gong, STAY_TAPPED);
    aim(&mut engine, vec![], vec![them()]);
    play(&mut engine, false, them());
    let two = the(&engine, ZoneLocation::Library(them()), TWO);
    engine
        .state
        .move_object(
            two,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::DevCommand,
        )
        .expect("it arrives");
    let theirs: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| engine.state().object(id).is_some_and(|o| o.owner == them()))
        .collect();
    assert_eq!(theirs.len(), 4);
    let tap = |engine: &mut Bench| {
        for &id in &theirs {
            let status = &mut engine.state.object_mut(id).expect("there").status;
            status.insert(crate::object::Status::TAPPED);
        }
    };
    let tapped = |engine: &Bench| {
        theirs
            .iter()
            .filter(|&&id| {
                engine
                    .state()
                    .object(id)
                    .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED))
            })
            .count()
    };
    tap(&mut engine);
    to_main(&mut engine, them());
    assert_eq!(tapped(&engine), 3, "the artifact alone untapped");
    to_main(&mut engine, me());
    to_main(&mut engine, them());
    assert_eq!(tapped(&engine), 0, "only their next untap step");
}
