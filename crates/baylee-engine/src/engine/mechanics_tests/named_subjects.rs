//! Instructions to another player, and to a permanent the instruction names
//! itself, played by cards nobody printed.
//!
//! - **"Its controller amasses Goblins X"**: the other player makes the
//!   choices and gets the Army, X is the destroyed creature's power, and
//!   what follows is the ability's controller's again, also when the other
//!   player was asked something in between.
//! - **"It connives"** of the creature that entered (CR 701.50b): its last
//!   controller draws and discards though it has gone.
//! - **"It becomes unprepared"** (CR 723.3b): the copy in exile goes too.
//! - **"Mana value of the chosen quality"**: zero is even.
//! - **"Each player gains control of all … they own"**.
//! - **"If you've scried or surveilled this turn"**: by this player, this
//!   turn.
//! - **"If you put a … card into your graveyard this way, put that card into
//!   your hand"**: that card and no other in the graveyard.

use super::*;
use crate::object::Rider;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Filter, PlayerRel, TargetSpec, TokenDef, Trigger, TurnDeed,
    spell, triggered,
};
use baylee_core::generated::subtypes::creature;

const TOOL: u32 = 7520;
const BEAR: u32 = 7521;
const GREETER: u32 = 7522;
const RECRUIT: u32 = 7523;
const KILL: u32 = 7524;
const SCHOLAR: u32 = 7525;
const LESSON: u32 = 7526;
const ONE: u32 = 7527;
const TWO: u32 = 7528;

const AMASS: u32 = 0;
const SCRY_THEM: u32 = 1;
const UNPREPARE: u32 = 2;
const PARITY: u32 = 3;
const HOME: u32 = 4;
const ASK: u32 = 5;
const SCRY: u32 = 6;
const SURVEIL: u32 = 7;
const SURVEIL_TAKE: u32 = 8;

static ARMY: TokenDef = TokenDef {
    name: "Army",
    types: TypeSet::CREATURE,
    subtypes: &[creature::ARMY],
    power: Some(0),
    toughness: Some(0),
    ..TokenDef::DEFAULT
};
static ODD: Filter = Filter::And(&[Filter::CREATURE, Filter::ManaValueParity { odd: true }]);
static EVEN: Filter = Filter::And(&[Filter::CREATURE, Filter::ManaValueParity { odd: false }]);
static NONTOKEN: Filter = Filter::Not(&Filter::IsToken);
static TAKEN: Filter = Filter::And(&[Filter::IsRemembered, Filter::CmcAtMost(0)]);
static A_CREATURE: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::CREATURE));

static TOOL_ABILITIES: &[AbilityDef] = &[
    free(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
            Effect::AsPlayer {
                who: PlayerRel::ControllerOfTarget,
                effects: &[Effect::Amass {
                    token: &ARMY,
                    subtype: creature::GOBLIN,
                    amount: Amount::TargetPower,
                }],
            },
            Effect::gain_life(1),
        ],
        Some(A_CREATURE),
    ),
    free(
        &[
            Effect::AsPlayer {
                who: PlayerRel::ControllerOfTarget,
                effects: &[Effect::scry(1), Effect::gain_life(2)],
            },
            Effect::gain_life(1),
        ],
        Some(A_CREATURE),
    ),
    free(
        &[Effect::BecomeUnprepared {
            target: TargetSpec::Object(&Filter::CREATURE),
        }],
        Some(A_CREATURE),
    ),
    free(
        &[Effect::ChooseOne {
            choices: &[
                Effect::DestroyAll {
                    filter: &ODD,
                    no_regen: false,
                },
                Effect::DestroyAll {
                    filter: &EVEN,
                    no_regen: false,
                },
            ],
        }],
        None,
    ),
    free(&[Effect::PermanentsToOwners { filter: &NONTOKEN }], None),
    free(
        &[Effect::IfCondition {
            condition: Condition::AmountAtLeast(
                Amount::TimesDoneThisTurn(PlayerRel::You, &[TurnDeed::Scry, TurnDeed::Surveil]),
                1,
            ),
            then: &[Effect::gain_life(10)],
            otherwise: &[Effect::gain_life(1)],
        }],
        None,
    ),
    free(&[Effect::scry(1)], None),
    free(&[Effect::surveil(1)], None),
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::surveil(1)],
            then: &[Effect::GraveyardAllToHand { filter: &TAKEN }],
        }],
        None,
    ),
];
static GREETER_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&Filter::YOUR_CREATURE),
    &[Effect::ConniveObject {
        target: TargetSpec::EventObject,
        amount: Amount::Fixed(1),
    }]
)];
static KILL_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
    targets = Some(A_CREATURE)
)];
static SCHOLAR_ABILITIES: &[AbilityDef] = &[
    AbilityDef::Prepared {
        card: CardIndex::new(LESSON),
        face: 0,
    },
    free(&[Effect::BecomePrepared], None),
];

fn board(mine: &[u32], hand: &[u32], theirs: &[u32]) -> Bench {
    let creature = |index, name, cost, power, abilities| {
        card(
            index,
            creature_face(name, cost, power, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_520,
        vec![
            card(
                TOOL,
                face("Tool", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                TOOL_ABILITIES,
            ),
            card(
                GREETER,
                face("Greeter", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                GREETER_ABILITIES,
            ),
            card(
                KILL,
                face("Kill", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                KILL_ABILITIES,
            ),
            card(
                LESSON,
                face("Lesson", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                KILL_ABILITIES,
            ),
            creature(BEAR, "Bear", "{0}", 3, &[]),
            creature(RECRUIT, "Recruit", "{0}", 1, &[]),
            creature(ONE, "One", "{1}", 1, &[]),
            creature(TWO, "Two", "{2}", 1, &[]),
            creature(SCHOLAR, "Scholar", "{0}", 1, SCHOLAR_ABILITIES),
        ],
        [
            Seat::with(mine).holding(hand).at(20),
            Seat::with(theirs).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Activates the Tool's ability `index`, at `target` where it takes one.
fn use_tool(engine: &mut Bench, index: u32, target: Option<ObjectId>) {
    let tool = the(engine, ZoneLocation::Battlefield, TOOL);
    activate(engine, me(), tool, index);
    if let Some(target) = target {
        aim(engine, target);
    }
}

fn aim(engine: &mut Bench, target: ObjectId) {
    assert!(matches!(engine.pending(), Pending::ChooseTargets { .. }));
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a legal target");
}

/// Passes until somebody looks at cards of their library; who, and the cards.
fn looked_at(engine: &mut Bench) -> (PlayerId, Vec<ObjectId>) {
    walk_until(engine, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { player, cards, .. } = engine.pending().clone() else {
        unreachable!("just checked")
    };
    (player, cards)
}

/// Puts what was looked at into the first pile (the top), or the second.
fn arrange(engine: &mut Bench, away: bool) {
    let (player, cards) = looked_at(engine);
    let piles = if away {
        vec![vec![], cards]
    } else {
        vec![cards, vec![]]
    };
    engine
        .apply(player, PlayerAction::Arrange { piles })
        .expect("a legal arrangement");
}

fn armies(engine: &Bench) -> Vec<(PlayerId, u16)> {
    engine
        .state()
        .battlefield_seen()
        .filter_map(|id| engine.state().object(id))
        .filter(|o| !o.is_card())
        .map(|o| (o.controller, o.counters.get(CounterKind::P1P1)))
        .collect()
}

#[test]
fn the_destroyed_creatures_controller_amasses_its_power() {
    let mut engine = board(&[TOOL], &[], &[BEAR]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    use_tool(&mut engine, AMASS, Some(bear));
    settle(&mut engine, me());
    assert_eq!(armies(&engine), vec![(them(), 3)]);
    assert_eq!(life(&engine, me()), 21, "the rest is mine again");
    assert_eq!(life(&engine, them()), 20);
}

#[test]
fn a_question_to_the_other_player_does_not_lose_whose_ability_it_is() {
    let mut engine = board(&[TOOL], &[], &[BEAR]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    use_tool(&mut engine, SCRY_THEM, Some(bear));
    let (player, cards) = looked_at(&mut engine);
    assert_eq!(player, them(), "they look at their own library");
    assert_eq!(engine.state().object(cards[0]).unwrap().owner, them());
    arrange(&mut engine, false);
    settle(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (21, 22));
}

/// Casts the Recruit under the Greeter and leaves the trigger on the stack.
fn greeted() -> (Bench, ObjectId) {
    let mut engine = board(&[GREETER], &[RECRUIT, KILL], &[]);
    let recruit = the(&engine, ZoneLocation::Hand(me()), RECRUIT);
    engine
        .apply(me(), PlayerAction::CastSpell { card: recruit })
        .expect("the creature is cast");
    walk_until(&mut engine, |e| {
        !objects(e, ZoneLocation::Battlefield, RECRUIT).is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    let recruit = the(&engine, ZoneLocation::Battlefield, RECRUIT);
    (engine, recruit)
}

/// Answers the discard of the connive with a land drawn by it.
fn discard_a_spell(engine: &mut Bench, index: u32) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![card],
            },
        )
        .expect("a card of my hand");
}

#[test]
fn the_creature_that_entered_connives() {
    let (mut engine, recruit) = greeted();
    discard_a_spell(&mut engine, KILL);
    settle(&mut engine, me());
    let recruit = engine.state().object(recruit).expect("the creature");
    assert_eq!(recruit.counters.get(CounterKind::P1P1), 1);
}

#[test]
fn a_creature_that_has_gone_still_has_its_controller_connive() {
    let (mut engine, recruit) = greeted();
    let kill = the(&engine, ZoneLocation::Hand(me()), KILL);
    engine
        .apply(me(), PlayerAction::CastSpell { card: kill })
        .expect("the answer is cast");
    aim(&mut engine, recruit);
    let library = |e: &Bench| e.state().zones.list(ZoneLocation::Library(me())).len();
    let before = library(&engine);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    assert_eq!(library(&engine), before - 1, "a card is drawn");
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!("just checked")
    };
    assert_eq!(player, me());
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .expect("and one is discarded");
    settle(&mut engine, me());
}

#[test]
fn an_unprepared_creature_loses_its_copy() {
    let mut engine = board(&[TOOL, SCHOLAR], &[], &[]);
    let scholar = the(&engine, ZoneLocation::Battlefield, SCHOLAR);
    activate(&mut engine, me(), scholar, 1);
    settle(&mut engine, me());
    assert!(engine.state().prepared_copy(scholar).is_some());
    use_tool(&mut engine, UNPREPARE, Some(scholar));
    settle(&mut engine, me());
    assert!(engine.state().prepared_copy(scholar).is_none());
    assert!(objects(&engine, ZoneLocation::Exile(me()), LESSON).is_empty());
    let scholar = engine.state().object(scholar).expect("the creature");
    assert!(!scholar.riders.contains(&Rider::Prepared));
}

#[test]
fn zero_is_even() {
    for (mode, left) in [(0, vec![BEAR, TWO]), (1, vec![ONE])] {
        let mut engine = board(&[TOOL, BEAR, ONE, TWO], &[], &[]);
        use_tool(&mut engine, PARITY, None);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        engine
            .apply(me(), PlayerAction::ChooseMode(mode))
            .expect("odd or even");
        settle(&mut engine, me());
        let standing: Vec<u32> = [BEAR, ONE, TWO]
            .into_iter()
            .filter(|&index| !objects(&engine, ZoneLocation::Battlefield, index).is_empty())
            .collect();
        assert_eq!(standing, left, "mode {mode}");
    }
}

#[test]
fn everybody_gets_their_permanents_back() {
    let mut engine = board(&[TOOL, ONE], &[], &[BEAR]);
    let (mine, theirs) = (
        the(&engine, ZoneLocation::Battlefield, ONE),
        the(&engine, ZoneLocation::Battlefield, BEAR),
    );
    let state = engine.dev_state_mut(me()).expect("the harness may");
    crate::resolve::gain_control(state, &[(mine, them()), (theirs, me())]);
    let whose = |e: &Bench, id| e.state().object(id).map(|o| o.controller);
    assert_eq!(whose(&engine, mine), Some(them()));
    use_tool(&mut engine, HOME, None);
    settle(&mut engine, me());
    assert_eq!(whose(&engine, mine), Some(me()));
    assert_eq!(whose(&engine, theirs), Some(them()));
}

/// What the Tool's question about this turn is worth: 10 for yes, 1 for no.
fn asked(engine: &mut Bench) -> i32 {
    let before = life(engine, me());
    use_tool(engine, ASK, None);
    settle(engine, me());
    life(engine, me()) - before
}

#[test]
fn a_scry_or_a_surveil_of_mine_this_turn() {
    for look in [SCRY, SURVEIL] {
        let mut engine = board(&[TOOL], &[], &[BEAR]);
        assert_eq!(asked(&mut engine), 1);
        use_tool(&mut engine, look, None);
        arrange(&mut engine, false);
        settle(&mut engine, me());
        assert_eq!(asked(&mut engine), 10);
        to_main(&mut engine, them());
        to_main(&mut engine, me());
        assert_eq!(asked(&mut engine), 1, "that was another turn");
    }
    let mut engine = board(&[TOOL], &[], &[BEAR]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    use_tool(&mut engine, SCRY_THEM, Some(bear));
    arrange(&mut engine, false);
    settle(&mut engine, me());
    assert_eq!(asked(&mut engine), 1, "somebody else scried");
}

#[test]
fn only_the_surveilled_card_comes_to_the_hand() {
    let hand = |e: &Bench| e.state().zones.list(ZoneLocation::Hand(me())).len();
    let graveyard = |e: &Bench| e.state().zones.list(ZoneLocation::Graveyard(me())).len();
    for away in [true, false] {
        let mut engine = board(&[TOOL], &[], &[]);
        let bottom = engine.state().zones.list(ZoneLocation::Library(me()))[0];
        engine
            .dev_state_mut(me())
            .expect("the harness may")
            .move_object(
                bottom,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("a card already in the graveyard");
        let before = hand(&engine);
        use_tool(&mut engine, SURVEIL_TAKE, None);
        arrange(&mut engine, away);
        settle(&mut engine, me());
        assert_eq!(hand(&engine) - before, usize::from(away));
        assert_eq!(graveyard(&engine), 1, "the older card stays");
    }
}
