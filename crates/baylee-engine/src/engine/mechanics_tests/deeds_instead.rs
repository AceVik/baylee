//! What is done another way (`Modifier::DoesInstead`; CR 614.1a), and the
//! turns and upkeeps that do not begin (CR 614.10).

use super::*;
use crate::event::GameEvent;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, DeedInstead, Filter, Modifier, PlayerRel, TargetSpec, Trigger,
    spell, static_ability, triggered,
};

const TOOL: u32 = 99_700;
const DEED: u32 = 99_701;
const BOLT: u32 = 99_702;
const STORM: u32 = 99_703;
const BEAR: u32 = 99_704;
const BELL: u32 = 99_705;

const OPPONENTS: TargetSpec = TargetSpec::Player(PlayerRel::EachOpponent);
const YOU: TargetSpec = TargetSpec::Player(PlayerRel::You);
const ONE_SPELL: Option<TargetReq> = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)));

const HURT: u32 = 0;
const DRAIN: u32 = 1;
const PROLIFERATE: u32 = 2;
const SCRY: u32 = 3;
const EXPLORE: u32 = 4;
const COPY: u32 = 5;
const COPY_TWICE: u32 = 6;
const TURNS: u32 = 7;
const PAY: u32 = 8;
const HURT_ME: u32 = 9;
static TOOLS: &[AbilityDef] = &[
    free(
        &[Effect::DealDamage {
            amount: Amount::Fixed(3),
            target: OPPONENTS,
        }],
        None,
    ),
    free(
        &[Effect::LoseLife {
            amount: Amount::Fixed(2),
            target: PlayerRel::EachOpponent,
        }],
        None,
    ),
    free(&[Effect::Proliferate], None),
    free(
        &[Effect::Scry {
            amount: Amount::Fixed(2),
        }],
        None,
    ),
    free(
        &[Effect::Explore {
            target: TargetSpec::Object(&Filter::CREATURE),
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(&[Effect::CopyTargetSpell { mods: &[] }], ONE_SPELL),
    free(
        &[Effect::CopySpellOrAbility {
            target: TargetSpec::Spell(&Filter::Any),
            controller: PlayerRel::You,
            amount: Amount::Fixed(2),
            mods: &[],
            may_choose_new_targets: false,
        }],
        ONE_SPELL,
    ),
    free(&[Effect::TakeExtraTurn, Effect::TakeExtraTurn], None),
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::PayLife(2)],
        },
        &[],
        None,
    ),
    free(
        &[Effect::DealDamage {
            amount: Amount::Fixed(3),
            target: YOU,
        }],
        None,
    ),
];
static BOLTS: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
static BELLS: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: baylee_cards_dsl::StepKind::Upkeep,
        whose: PlayerRel::EachPlayer,
    },
    &[Effect::gain_life(1)]
)];

/// One card that says `deed`, and everything the tests above need.
fn board(
    revision: u16,
    deed: &'static [AbilityDef],
    mine: &[u32],
    theirs: &[u32],
    hand: &[u32],
) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        artifact(TOOL, "Tool", TOOLS),
        artifact(DEED, "Deed", deed),
        artifact(BELL, "Bell", BELLS),
        card(
            BOLT,
            face("Bolt", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            BOLTS,
        ),
        card(
            STORM,
            face("Storm", "{0}", TypeSet::INSTANT),
            KeywordSet::STORM,
            BOLTS,
        ),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench_at(
        revision,
        700,
        cards,
        [
            Seat::with(mine).holding(hand),
            Seat::with(theirs).holding(&[BOLT]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn now(deed: &'static [AbilityDef], mine: &[u32], theirs: &[u32], hand: &[u32]) -> Bench {
    board(
        baylee_core::preset::RULES_REVISION,
        deed,
        mine,
        theirs,
        hand,
    )
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, index)[0]
}

#[track_caller]
fn aim(engine: &mut Bench, at: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![at],
                players: vec![],
            },
        )
        .expect("a legal target");
}

const TWICE_ON_MY_TURN: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::DoesInstead(DeedInstead::LoseTwiceTheLife {
        who: PlayerRel::EachOpponent,
    }),
    condition = Some(Condition::YourTurn)
)];

/// Damage, an effect and a price all have an opponent lose twice as much,
/// each such card doubling again, and nothing else does.
#[test]
fn an_opponent_loses_twice_the_life() {
    for (mine, ability, left) in [
        (&[TOOL][..], HURT, 17),
        (&[TOOL, DEED], HURT, 14),
        (&[TOOL, DEED, DEED], HURT, 8),
        (&[TOOL, DEED], DRAIN, 16),
    ] {
        let mut engine = now(TWICE_ON_MY_TURN, mine, &[], &[]);
        let tool = on_board(&engine, TOOL);
        activate(&mut engine, me(), tool, ability);
        settle(&mut engine, me());
        assert_eq!(life(&engine, them()), left, "{mine:?} {ability}");
    }
    // The controller of the effect loses what they would.
    let mut engine = now(TWICE_ON_MY_TURN, &[TOOL, DEED], &[TOOL], &[]);
    let tool = on_board(&engine, TOOL);
    activate(&mut engine, me(), tool, HURT_ME);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 17);
    // An opponent pays life on my turn, and on their own.
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("they have priority");
    let theirs = objects(&engine, ZoneLocation::Battlefield, TOOL)
        .into_iter()
        .find(|id| *id != tool)
        .expect("their Tool");
    activate(&mut engine, them(), theirs, PAY);
    assert_eq!(life(&engine, them()), 16, "on my turn");
    walk_until(&mut engine, |engine| engine.state().turn.active == them());
    to_main(&mut engine, them());
    activate(&mut engine, them(), theirs, PAY);
    assert_eq!(life(&engine, them()), 14, "on theirs");
}

/// What is lost twice is still kept above a floor.
#[test]
fn twice_the_life_stops_at_a_floor() {
    const FLOORED: &[AbilityDef] = &[
        static_ability!(
            Filter::Any,
            Modifier::DoesInstead(DeedInstead::LoseTwiceTheLife {
                who: PlayerRel::EachPlayer,
            })
        ),
        static_ability!(
            Filter::Any,
            Modifier::DamageLifeLossFloor {
                players: PlayerRel::EachPlayer,
                minimum: 1,
            }
        ),
    ];
    let mut engine = now(FLOORED, &[TOOL, DEED], &[], &[]);
    engine.state.players[1].life = 5;
    let tool = on_board(&engine, TOOL);
    activate(&mut engine, me(), tool, HURT);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 1);
}

#[test]
fn damage_that_costs_no_life_is_still_dealt() {
    const UNHURT: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::DoesInstead(DeedInstead::DamageCostsNoLife {
            who: PlayerRel::EachOpponent,
        })
    )];
    let mut engine = now(UNHURT, &[TOOL, DEED], &[], &[]);
    let tool = on_board(&engine, TOOL);
    activate(&mut engine, me(), tool, HURT);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 20);
    let dealt = engine
        .journal()
        .entries()
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::DamageDealt { amount: 3, .. }));
    assert!(dealt, "the damage was dealt");
    activate(&mut engine, me(), tool, DRAIN);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 18, "that was no damage");
}

#[test]
fn proliferating_twice_instead() {
    const TWICE: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::DoesInstead(DeedInstead::ProliferateTwice)
    )];
    for (mine, counters) in [
        (&[TOOL, BEAR][..], 2),
        (&[TOOL, BEAR, DEED], 3),
        (&[TOOL, BEAR, DEED, DEED], 5),
    ] {
        let mut engine = now(TWICE, mine, &[], &[]);
        let (tool, bear) = (on_board(&engine, TOOL), on_board(&engine, BEAR));
        let object = engine.state.object_mut(bear).expect("in play");
        object.counters.add(CounterKind::P1P1, 1);
        activate(&mut engine, me(), tool, PROLIFERATE);
        for _ in 0..12 {
            let action = match engine.pending().clone() {
                Pending::ChooseCards { options, .. } => {
                    PlayerAction::ChooseObjects { objects: options }
                }
                Pending::Priority { .. } => PlayerAction::PassPriority,
                other => panic!("unexpected question: {other:?}"),
            };
            if engine.state().zones.stack_is_empty() && action == PlayerAction::PassPriority {
                break;
            }
            let player = engine.pending().asked().expect("somebody's question");
            engine.apply(player, action).expect("a legal answer");
        }
        let object = engine.state().object(bear).expect("in play");
        assert_eq!(object.counters.get(CounterKind::P1P1), counters, "{mine:?}");
    }
}

#[test]
fn scrying_one_card_more_or_drawing_them_instead() {
    const MORE: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::DoesInstead(DeedInstead::ScryMore(1))
    )];
    const DRAWN: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::DoesInstead(DeedInstead::DrawInsteadOfScry)
    )];
    for (mine, looked) in [
        (&[TOOL][..], 2),
        (&[TOOL, DEED], 3),
        (&[TOOL, DEED, DEED], 4),
    ] {
        let mut engine = now(MORE, mine, &[], &[]);
        let tool = on_board(&engine, TOOL);
        activate(&mut engine, me(), tool, SCRY);
        walk_until(&mut engine, |engine| {
            matches!(engine.pending(), Pending::Arrange { .. })
        });
        let Pending::Arrange { cards, .. } = engine.pending() else {
            unreachable!()
        };
        assert_eq!(cards.len(), looked, "{mine:?}");
    }
    let mut engine = now(DRAWN, &[TOOL, DEED], &[], &[]);
    let tool = on_board(&engine, TOOL);
    let hand = ZoneLocation::Hand(me());
    let before = engine.state().zones.list(hand).len();
    activate(&mut engine, me(), tool, SCRY);
    settle(&mut engine, me());
    assert_eq!(engine.state().zones.list(hand).len(), before + 2);
    let scried =
        |entry: &crate::event::JournalEntry| matches!(entry.event, GameEvent::PlayerScried { .. });
    assert!(!engine.journal().entries().iter().any(scried));
}

#[test]
fn a_creature_explores_again() {
    const AGAIN: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::DoesInstead(DeedInstead::ExploreTwice)
    )];
    // The top card is no land and stays, so every time it explores the
    // creature gets a counter.
    for (mine, theirs, counters) in [
        (&[TOOL, BEAR][..], &[][..], 1),
        (&[TOOL, BEAR, DEED], &[], 2),
        (&[TOOL, BEAR, DEED, DEED], &[], 4),
        (&[TOOL, DEED], &[BEAR], 1),
    ] {
        let mut engine = now(AGAIN, mine, theirs, &[BOLT]);
        let (tool, bear) = (on_board(&engine, TOOL), on_board(&engine, BEAR));
        let seat = engine.state().object(bear).expect("in play").controller;
        let top = the(&engine, ZoneLocation::Hand(seat), BOLT);
        engine
            .state
            .move_object(
                top,
                ZoneLocation::Library(seat),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("a card on top");
        activate(&mut engine, me(), tool, EXPLORE);
        aim(&mut engine, bear);
        for _ in 0..40 {
            let pending = engine.pending().clone();
            let action = match &pending {
                Pending::Priority { .. } if engine.state().zones.stack_is_empty() => break,
                Pending::Priority { .. } => PlayerAction::PassPriority,
                Pending::Arrange { cards, .. } => PlayerAction::Arrange {
                    piles: vec![cards.clone(), vec![]],
                },
                other => panic!("unexpected question: {other:?}"),
            };
            let player = pending.asked().expect("somebody's question");
            engine.apply(player, action).expect("a legal answer");
        }
        let object = engine.state().object(bear).expect("in play");
        assert_eq!(object.counters.get(CounterKind::P1P1), counters, "{mine:?}");
    }
}

/// The additional copy of each instruction that copies a spell; an ability
/// is copied as often as it says.
#[test]
fn a_spell_is_copied_once_more() {
    const ONCE_MORE: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::DoesInstead(DeedInstead::CopySpellOnceMore)
    )];
    for (mine, ability, spells) in [
        (&[TOOL][..], COPY, 2),
        (&[TOOL, DEED], COPY, 3),
        (&[TOOL, DEED, DEED], COPY, 4),
        (&[TOOL], COPY_TWICE, 3),
        (&[TOOL, DEED], COPY_TWICE, 4),
        (&[TOOL, DEED, DEED], COPY_TWICE, 5),
    ] {
        let mut engine = now(ONCE_MORE, mine, &[], &[BOLT]);
        let tool = on_board(&engine, TOOL);
        let bolt = the(&engine, ZoneLocation::Hand(me()), BOLT);
        engine
            .apply(me(), PlayerAction::CastSpell { card: bolt })
            .expect("a spell for nothing");
        let bolt = the(&engine, ZoneLocation::Stack, BOLT);
        activate(&mut engine, me(), tool, ability);
        aim(&mut engine, bolt);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + spells, "{mine:?} {ability}");
    }
    // A storm of two, and one of none: nothing is copied once more where
    // nothing would be copied.
    for (before, mine, spells) in [
        (2, &[TOOL][..], 5),
        (2, &[TOOL, DEED], 6),
        (0, &[TOOL, DEED], 1),
    ] {
        let mut engine = now(ONCE_MORE, mine, &[], &[BOLT, BOLT, STORM]);
        let mut cast = objects(&engine, ZoneLocation::Hand(me()), BOLT);
        cast.truncate(before);
        cast.extend(objects(&engine, ZoneLocation::Hand(me()), STORM));
        for card in cast {
            engine
                .apply(me(), PlayerAction::CastSpell { card })
                .expect("a spell for nothing");
            settle(&mut engine, me());
        }
        assert_eq!(life(&engine, me()), 20 + spells, "{before} before {mine:?}");
    }
}

/// Whose turns follow one in which I was given two more.
fn turns(deed: &'static [AbilityDef]) -> Vec<PlayerId> {
    let mut engine = now(deed, &[TOOL], &[DEED], &[]);
    let tool = on_board(&engine, TOOL);
    activate(&mut engine, me(), tool, TURNS);
    let mut turns = Vec::new();
    for _ in 0..4 {
        let number = engine.state().turn.number;
        walk_until(&mut engine, |engine| engine.state().turn.number > number);
        turns.push(engine.state().turn.active);
    }
    turns
}

#[test]
fn an_extra_turn_is_skipped() {
    const MINE: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::SkipExtraTurns {
            who: PlayerRel::You,
        }
    )];
    const OPPONENTS_SKIP: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::SkipExtraTurns {
            who: PlayerRel::EachOpponent,
        }
    )];
    let (me, them) = (me(), them());
    assert_eq!(
        turns(MINE),
        [me, me, them, me],
        "it is about its controller"
    );
    assert_eq!(turns(OPPONENTS_SKIP), [them, me, them, me]);
}

/// Nothing triggers at an upkeep that does not begin, and the turn goes on
/// with its draw.
#[test]
fn an_upkeep_is_skipped() {
    const NONE: &[AbilityDef] = &[];
    const ALL: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::SkipUpkeepStep {
            who: PlayerRel::EachPlayer,
        }
    )];
    const MINE: &[AbilityDef] = &[static_ability!(
        Filter::Any,
        Modifier::SkipUpkeepStep {
            who: PlayerRel::You,
        }
    )];
    for (deed, rung) in [(NONE, 2), (ALL, 0), (MINE, 1)] {
        let mut engine = now(deed, &[BELL, DEED], &[], &[]);
        let bell = on_board(&engine, BELL);
        let before = triggered(&engine, bell);
        let hand = |engine: &Bench| engine.state().zones.list(ZoneLocation::Hand(me())).len();
        let held = hand(&engine);
        to_main(&mut engine, them());
        to_main(&mut engine, me());
        assert_eq!(triggered(&engine, bell) - before, rung);
        assert_eq!(hand(&engine), held + 1, "the draw step is another step");
    }
}

/// "Equipped creature has 'You can't lose the game and your opponents can't
/// win the game'": the "you" is whoever controls the creature.
#[test]
fn a_granted_ability_keeps_its_controller_in_the_game() {
    const GRANTS: &[AbilityDef] = &[static_ability!(
        Filter::CREATURE,
        Modifier::GrantStatic {
            filter: &Filter::Any,
            modifier: &Modifier::NamedPlayersCantLose(PlayerRel::You),
        }
    )];
    for (mine, theirs, lost) in [
        (&[DEED, BEAR][..], &[][..], false),
        (&[DEED], &[BEAR], true),
        (&[DEED], &[], true),
        (&[BEAR], &[DEED], false),
    ] {
        let mut engine = now(GRANTS, mine, theirs, &[]);
        engine.state.players[0].life = 0;
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("the check follows");
        assert_eq!(
            matches!(engine.pending(), Pending::GameOver(_)),
            lost,
            "{mine:?} against {theirs:?}: {:?}",
            engine.pending()
        );
    }
}
