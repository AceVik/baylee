//! What unspent mana becomes instead of being lost, chosen by its player
//! where several effects say so (CR 616.1), and a mill among other costs.

use super::*;
use baylee_cards_dsl::{CostPart, CounterKind, Filter, Modifier, PlayerRel, static_ability};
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

fn choose_color(engine: &mut Bench, player: PlayerId, color: ManaColor) {
    let Pending::ChooseColor {
        player: asked,
        options,
    } = engine.pending().clone()
    else {
        panic!("which mana, not {:?}", engine.pending());
    };
    assert_eq!(asked, player);
    assert_eq!(options, [ManaColor::Red, ManaColor::Colorless]);
    engine
        .apply(player, PlayerAction::ChooseColor(color))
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
    let asked = |e: &Bench| matches!(e.pending(), Pending::ChooseColor { .. });
    for seat in [0, 1] {
        engine.state.players[seat]
            .mana_pool
            .add(ManaColor::Green, 2);
    }
    let step = engine.state().turn.step;
    walk_until(&mut engine, asked);
    assert_eq!(engine.state().turn.step, step, "the step has not ended yet");
    choose_color(&mut engine, me(), ManaColor::Red);
    choose_color(&mut engine, them(), ManaColor::Colorless);
    assert_ne!(engine.state().turn.step, step);
    assert_eq!(
        (unspent(&engine, 0), unspent(&engine, 1)),
        ([2, 0, 0], [0, 0, 2])
    );
    walk_until(&mut engine, asked);
    choose_color(&mut engine, me(), ManaColor::Colorless);
    choose_color(&mut engine, them(), ManaColor::Colorless);
    assert_eq!(unspent(&engine, 0), [0, 0, 2]);
}

/// Nothing to lose, or both effects saying the same, is no question.
#[test]
fn one_kind_of_mana_is_no_choice() {
    let now = baylee_core::preset::RULES_REVISION;
    for mine in [&[RED, COLORLESS][..], &[RED, RED]] {
        let mut engine = board(now, mine, &[]);
        let turn = engine.state().turn.number;
        if mine[1] == RED {
            engine.state.players[0].mana_pool.add(ManaColor::Green, 1);
        }
        walk_until(&mut engine, |e| {
            assert!(!matches!(e.pending(), Pending::ChooseColor { .. }));
            e.state().turn.number > turn
        });
        assert_eq!(unspent(&engine, 0)[0], u64::from(mine[1] == RED));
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
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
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
