//! What unspent mana becomes instead of being lost, chosen by its player
//! where several effects say so (CR 616.1), and a mill among other costs.

use super::*;
use baylee_cards_dsl::{CostPart, CounterKind, Filter, Modifier, PlayerRel, static_ability};
use baylee_core::ids::{AbilityRef, CardIndex};
use baylee_core::mana::ManaColor;

const TOOL: u32 = 99_735;
const RED: u32 = 99_731;
const COLORLESS: u32 = 99_732;

const LOSE_MANA: u32 = 0;
const MILL_AND_UNCOUNT: u32 = 1;
static TOOLS: &[AbilityDef] = &[
    free(
        &[Effect::LoseUnspentMana {
            who: PlayerRel::EachPlayer,
        }],
        None,
    ),
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[
                CostPart::Do(baylee_cards_dsl::CostDeed::Mill(1)),
                CostPart::RemoveAnyCounter {
                    count: 1,
                    kind: None,
                    filter: &Filter::YOUR_ARTIFACT,
                },
            ],
        },
        &[Effect::GainLife {
            amount: baylee_cards_dsl::Amount::Fixed(1),
        }],
        None,
    ),
];
static TURNS_RED: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::UnspentManaBecomes(ManaColor::Red)
)];
static TURNS_COLORLESS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::UnspentManaBecomes(ManaColor::Colorless)
)];

fn board(revision: u16, mine: &[u32], theirs: &[u32]) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_at(
        revision,
        757,
        vec![
            artifact(TOOL, "Tool", TOOLS),
            artifact(RED, "Red", TURNS_RED),
            artifact(COLORLESS, "Colorless", TURNS_COLORLESS),
        ],
        [Seat::with(mine), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Whether somebody is asked what their unspent mana becomes.
fn asks(engine: &Bench) -> bool {
    matches!(
        engine.pending(),
        Pending::YesNo {
            source: Some(source),
            ..
        } if source.index == AbilityRef::UNSPENT_MANA
    )
}

/// The first question is about the color, by the card that makes it one; no
/// is the other card's.
fn choose_color(engine: &mut Bench, player: PlayerId, color: ManaColor) {
    let Pending::YesNo {
        player: asked,
        source: Some(source),
        ..
    } = engine.pending().clone()
    else {
        panic!("which mana, not {:?}", engine.pending());
    };
    assert_eq!(asked, player);
    assert_eq!(
        source,
        AbilityRef::new(CardIndex::new(RED), AbilityRef::UNSPENT_MANA)
    );
    engine
        .apply(player, PlayerAction::YesNo(color == ManaColor::Red))
        .expect("one of the two");
}

fn unspent(engine: &Bench, seat: usize) -> [u64; 3] {
    let pool = &engine.state().players[seat].mana_pool;
    [ManaColor::Red, ManaColor::Green, ManaColor::Colorless].map(|c| pool.unspent(Some(c)))
}

/// Asked at the end of every step and phase while there is mana, also of the
/// player whose turn it is not.
#[test]
fn mana_about_to_be_lost_turns_as_its_player_chooses() {
    let now = baylee_core::preset::RULES_REVISION;
    let both = [RED, COLORLESS];
    let mut engine = board(now, &both, &both);
    for seat in [0, 1] {
        engine.state.players[seat]
            .mana_pool
            .add(ManaColor::Green, 2);
    }
    let step = engine.state().turn.step;
    walk_until(&mut engine, asks);
    assert_eq!(engine.state().turn.step, step, "the step has not ended yet");
    choose_color(&mut engine, me(), ManaColor::Red);
    choose_color(&mut engine, them(), ManaColor::Colorless);
    assert_ne!(engine.state().turn.step, step);
    assert_eq!(
        (unspent(&engine, 0), unspent(&engine, 1)),
        ([2, 0, 0], [0, 0, 2])
    );
    walk_until(&mut engine, asks);
    choose_color(&mut engine, me(), ManaColor::Colorless);
    choose_color(&mut engine, them(), ManaColor::Colorless);
    assert_eq!(unspent(&engine, 0), [0, 0, 2]);
}

/// Nothing to lose, or both effects saying the same, is no question; mana
/// under two that differ is one, at the same moment.
#[test]
fn one_kind_of_mana_is_no_choice() {
    let now = baylee_core::preset::RULES_REVISION;
    for (mine, green, becomes) in [
        ([RED, COLORLESS], 0, None),
        ([RED, RED], 1, Some([1, 0, 0])),
        ([RED, COLORLESS], 1, None),
    ] {
        let mut engine = board(now, &mine, &[]);
        engine.state.players[0]
            .mana_pool
            .add(ManaColor::Green, green);
        let step = engine.state().turn.step;
        walk_until(&mut engine, |e| asks(e) || e.state().turn.step != step);
        assert_eq!(asks(&engine), mine[1] == COLORLESS && green > 0, "{mine:?}");
        if let Some(becomes) = becomes {
            assert_eq!(unspent(&engine, 0), becomes);
        }
    }
}

/// "Loses all unspent mana" asks each of them as well.
#[test]
fn an_effect_that_empties_pools_asks_too() {
    let now = baylee_core::preset::RULES_REVISION;
    let both = [RED, COLORLESS];
    let mut engine = board(now, &[TOOL, RED, COLORLESS], &both);
    for seat in [0, 1] {
        engine.state.players[seat]
            .mana_pool
            .add(ManaColor::Green, 1);
    }
    let tool = on_board(&engine, TOOL);
    activate(&mut engine, me(), tool, LOSE_MANA);
    walk_until(&mut engine, asks);
    choose_color(&mut engine, me(), ManaColor::Colorless);
    choose_color(&mut engine, them(), ManaColor::Red);
    assert_eq!(
        (unspent(&engine, 0), unspent(&engine, 1)),
        ([0, 0, 1], [1, 0, 0])
    );
}

/// Milling does not move the source: its own counter still pays.
#[test]
fn a_mill_leaves_the_source_where_its_counters_are() {
    let now = baylee_core::preset::RULES_REVISION;
    let mut engine = board(now, &[TOOL], &[]);
    let tool = on_board(&engine, TOOL);
    let counters = &mut engine.state.object_mut(tool).unwrap().counters;
    counters.add(CounterKind::Charge, 1);
    engine.refresh_offer();
    let library = engine.state().zones.list(ZoneLocation::Library(me())).len();
    activate(&mut engine, me(), tool, MILL_AND_UNCOUNT);
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![tool],
                },
            )
            .expect("its own counter pays");
    }
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 21);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(me())).len(),
        library - 1
    );
}

/// `COMPAT(rules_revision 6)`: below it nobody is asked, at a step's end or by an
/// effect, and the effect that began first says what the mana becomes.
#[test]
fn an_older_game_asks_nothing_about_unspent_mana() {
    for (first, second, turned) in [(RED, COLORLESS, [2, 0, 0]), (COLORLESS, RED, [0, 0, 2])] {
        for by_effect in [false, true] {
            let mut engine = board(5, &[TOOL, first, second], &[]);
            engine.state.players[0].mana_pool.add(ManaColor::Green, 2);
            engine.refresh_offer();
            let step = engine.state().turn.step;
            if by_effect {
                let tool = on_board(&engine, TOOL);
                activate(&mut engine, me(), tool, LOSE_MANA);
            }
            walk_until(&mut engine, |e| {
                assert!(!asks(e));
                if by_effect {
                    e.state().zones.stack_is_empty()
                } else {
                    e.state().turn.step != step
                }
            });
            assert_eq!(unspent(&engine, 0), turned, "{first}, {by_effect}");
        }
    }
}
