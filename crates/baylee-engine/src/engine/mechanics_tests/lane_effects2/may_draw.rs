//! "Target opponent may draw four cards. If they do, look at that player's
//! hand and you may cast a spell from their hand without paying its mana
//! cost. If they don't, …" (`AskNeeds::Draw(n)`).

use super::*;
use baylee_cards_dsl::effect::{AskNeeds, PlayCount};
use baylee_cards_dsl::{AmountCmp, Condition, Modifier, PlayCostMode, PlaySource, ZoneRef};

const ROSE: u32 = 99_840;
const LIMIT: u32 = 99_841;

static THIEF: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::AskPlayers {
            players: PlayerRel::Chosen,
            needs: AskNeeds::Draw(4),
        }],
        then: &[
            Effect::DrawCardsFor {
                amount: Amount::Fixed(4),
                who: PlayerRel::RememberedPlayer,
            },
            Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::Players(PlayerRel::RememberedPlayer),
                    op: AmountCmp::AtLeast,
                    right: &Amount::Fixed(1),
                },
                then: &[
                    Effect::LookAtChosenHand,
                    Effect::Play {
                        source: PlaySource::Zone {
                            zone: ZoneRef::Hand,
                            owner: PlayerRel::Chosen,
                        },
                        filter: &Filter::Any,
                        controller: PlayerRel::You,
                        count: PlayCount::One,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: false,
                        exile_instead_of_graveyard: false,
                        optional: true,
                    },
                ],
                otherwise: &[Effect::AddCounterFilter {
                    filter: &Filter::This,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(2),
                }],
            },
        ],
    }],
    Some(TargetReq::one(TargetSpec::AnyOpponent)),
)];

/// "Players can't draw more than one card each turn", for the opponents.
static LIMITS: &[AbilityDef] = &[baylee_cards_dsl::static_ability!(
    Filter::This,
    Modifier::DrawLimitPerTurn {
        who: PlayerRel::EachOpponent,
        limit: 1,
    }
)];

/// My ability asks the opponent, who has a rose of {5}{R} in hand; it is the
/// opponent's question. With `limited` my opponents have a limit, and it is
/// that player's turn.
fn asked(limited: Option<PlayerId>) -> (Bench, ObjectId) {
    let mine: &[u32] = if limited.is_some() {
        &[SPELL, LIMIT]
    } else {
        &[SPELL]
    };
    let mut engine = bench_now(
        7720,
        vec![
            permanent("{0}", THIEF),
            card(
                ROSE,
                creature_face("Rose", "{5}{R}", 6, 6),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                LIMIT,
                face("Limit", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                LIMITS,
            ),
        ],
        [Seat::with(mine), Seat::default().holding(&[ROSE])],
    );
    to_main(&mut engine, me());
    if limited == Some(them()) {
        to_main(&mut engine, them());
    }
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    activate(&mut engine, me(), source, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .expect("an opponent");
    (engine, source)
}

fn answer(engine: &mut Bench, yes: bool) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == them()),
    );
    engine
        .apply(them(), PlayerAction::YesNo(yes))
        .expect("it is their choice");
}

fn hand(engine: &Bench) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(them())).len()
}

/// They draw four, I see their hand and cast one spell from it for nothing,
/// under my control.
#[test]
fn a_yes_draws_four_and_costs_them_a_spell() {
    let (mut engine, source) = asked(None);
    let before = hand(&engine);
    answer(&mut engine, true);
    assert_eq!(hand(&engine), before + 4);
    let rose = the(&engine, ZoneLocation::Hand(them()), ROSE);
    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::ChooseCards {
                player,
                options,
                prompt,
                ..
            } => {
                assert_eq!(player, me());
                if prompt != crate::choice::ChoicePrompt::PlayFromExile {
                    assert_eq!(options.len(), before + 4, "I see all of it");
                    engine
                        .apply(me(), PlayerAction::ChooseObjects { objects: vec![] })
                        .expect("I have seen it");
                    continue;
                }
                assert_eq!(options, [rose], "the only spell, and no land");
                engine
                    .apply(
                        me(),
                        PlayerAction::ChooseObjects {
                            objects: vec![rose],
                        },
                    )
                    .expect("I may cast it");
            }
            Pending::YesNo { player, .. } => {
                assert_eq!(player, me());
                engine
                    .apply(me(), PlayerAction::YesNo(true))
                    .expect("I may cast it");
            }
            _ => break,
        }
    }
    settle(&mut engine, me());
    let rose = the(&engine, ZoneLocation::Battlefield, ROSE);
    assert_eq!(engine.state().object(rose).unwrap().controller, me());
    let counters = &engine.state().object(source).unwrap().counters;
    assert_eq!(counters.get(CounterKind::P1P1), 0);
}

/// They decline: nobody sees or casts anything, and it grows.
#[test]
fn a_no_puts_two_counters_on_it() {
    let (mut engine, source) = asked(None);
    let before = hand(&engine);
    answer(&mut engine, false);
    settle(&mut engine, me());
    assert_eq!(hand(&engine), before);
    let counters = &engine.state().object(source).unwrap().counters;
    assert_eq!(counters.get(CounterKind::P1P1), 2);
}

/// Who can't draw all four now is not asked and draws none: in their own turn
/// they have drawn the one card they may (CR 121.3), and in mine there is one
/// left of the four (CR 121.2b).
#[test]
fn who_cant_draw_them_all_cant_say_yes() {
    for (turn, drawn) in [(them(), 1), (me(), 0)] {
        let (mut engine, source) = asked(Some(turn));
        let seat = usize::from(them().get());
        assert_eq!(engine.state().per_turn.draws[seat], drawn);
        let before = hand(&engine);
        walk_until(&mut engine, |e| {
            assert!(
                !matches!(e.pending(), Pending::YesNo { player, .. } if *player == them()),
                "nobody asks them"
            );
            e.state().zones.stack_is_empty()
        });
        assert_eq!(hand(&engine), before);
        let counters = &engine.state().object(source).unwrap().counters;
        assert_eq!(counters.get(CounterKind::P1P1), 2);
    }
}
