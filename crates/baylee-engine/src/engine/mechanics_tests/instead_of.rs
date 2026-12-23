//! Something else instead: of losing unspent mana, of untapping, of being
//! destroyed, of conniving, of a token.

use super::*;
use crate::object::Status;
use crate::turn::Step;
use baylee_cards_dsl::{
    Amount, CostPart, CounterKind, DestructionInstead, Filter, Modifier, PlayerRel, PtCount,
    ReplacementRule, TargetSpec, TokenDef, static_ability,
};
use baylee_core::mana::ManaColor;

const RULE: u32 = 99_760;
const OTHER_RULE: u32 = 99_761;
const TOOL: u32 = 99_762;
const BEAR: u32 = 99_763;
const NAMESAKE: u32 = 99_764;

static CREATURE: Option<TargetReq> = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)));
static YOURS_WITH_A_COUNTER: Filter =
    Filter::And(&[Filter::YOUR_CREATURE, Filter::HasCounter(CounterKind::P1P1)]);
static SNACK: TokenDef = TokenDef {
    name: "Snack",
    types: TypeSet::ARTIFACT,
    ..TokenDef::DEFAULT
};
static COIN: TokenDef = TokenDef {
    name: "Coin",
    types: TypeSet::ARTIFACT,
    ..TokenDef::DEFAULT
};

/// The Tool's abilities, by index.
const LOSE_MANA: u32 = 0;
const UNTAP: u32 = 1;
const DESTROY: u32 = 2;
const SNACK_NOW: u32 = 3;
const DISCARD_A_NAMESAKE: u32 = 4;
static TOOLS: &[AbilityDef] = &[
    free(
        &[Effect::LoseUnspentMana {
            who: PlayerRel::You,
        }],
        None,
    ),
    free(&[Effect::UntapTarget], CREATURE),
    free(
        &[Effect::Destroy {
            target: TargetSpec::Object(&Filter::CREATURE),
            no_regen: false,
        }],
        CREATURE,
    ),
    free(&[Effect::CreateToken { token: &SNACK }], None),
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::Discard(&Filter::SharesNameWithPermanent(
                &Filter::YOUR_CREATURE,
            ))],
        },
        &[Effect::DrawCards {
            amount: Amount::Fixed(2),
        }],
        None,
    ),
];
/// The Bear untaps itself for {Q}, or connives.
static BEARS: &[AbilityDef] = &[
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::UntapSelf],
        },
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
        None,
    ),
    free(
        &[Effect::Connive {
            amount: Amount::Fixed(1),
        }],
        None,
    ),
];

/// A board with these rules on it, a Tool and a Bear of mine.
fn board(rule: &'static [AbilityDef], other: &'static [AbilityDef], hand: &[u32]) -> Bench {
    let thing = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let bear = |index, abilities| {
        card(
            index,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        thing(RULE, "Rule", rule),
        thing(OTHER_RULE, "Other Rule", other),
        thing(TOOL, "Tool", TOOLS),
        bear(BEAR, BEARS),
        bear(NAMESAKE, &[]),
    ];
    let mine = Seat::with(&[RULE, OTHER_RULE, TOOL, BEAR]).holding(hand);
    let mut engine = bench_at(
        baylee_core::preset::RULES_REVISION,
        760,
        cards,
        [mine, Seat::with(&[])],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn unspent(engine: &Bench) -> [u64; 3] {
    let pool = &engine.state().players[0].mana_pool;
    [ManaColor::Red, ManaColor::Green, ManaColor::Colorless].map(|c| pool.unspent(Some(c)))
}

/// Two red and a green mana, and then the end of the step.
fn after_the_step(engine: &mut Bench) -> [u64; 3] {
    let pool = &mut engine.state.players[0].mana_pool;
    pool.add(ManaColor::Red, 2);
    pool.add(ManaColor::Green, 1);
    let step = engine.state().turn.step;
    walk_until(engine, |e| e.state().turn.step != step);
    unspent(engine)
}

fn use_tool(engine: &mut Bench, index: u32, on: Option<ObjectId>) {
    let tool = on_board(engine, TOOL);
    activate(engine, me(), tool, index);
    if let Some(target) = on {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![target],
                    players: vec![],
                },
            )
            .expect("a target it offered");
    }
    settle(engine, me());
}

static RED_STAYS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::UnspentManaStays {
        who: PlayerRel::You,
        color: Some(ManaColor::Red),
    }
)];
static TURNS_COLORLESS: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::UnspentManaBecomes(ManaColor::Colorless)
)];

#[test]
fn unspent_mana_stays_or_turns() {
    assert_eq!(after_the_step(&mut board(&[], &[], &[])), [0, 0, 0]);
    assert_eq!(after_the_step(&mut board(RED_STAYS, &[], &[])), [2, 0, 0]);
    assert_eq!(
        after_the_step(&mut board(TURNS_COLORLESS, &[], &[])),
        [0, 0, 3]
    );
    // What stays is not lost, so nothing turns it.
    assert_eq!(
        after_the_step(&mut board(TURNS_COLORLESS, RED_STAYS, &[])),
        [2, 0, 1]
    );
}

/// "As steps and phases end" is no word about an effect that empties a pool;
/// "if you would lose unspent mana" is.
#[test]
fn an_effect_that_empties_a_pool_still_does() {
    for (rule, left) in [(RED_STAYS, [0, 0, 0]), (TURNS_COLORLESS, [0, 0, 3])] {
        let mut engine = board(rule, &[], &[]);
        let pool = &mut engine.state.players[0].mana_pool;
        pool.add(ManaColor::Red, 2);
        pool.add(ManaColor::Green, 1);
        use_tool(&mut engine, LOSE_MANA, None);
        assert_eq!(unspent(&engine), left);
    }
}

/// Another player's mana is not theirs to keep.
#[test]
fn the_other_players_mana_is_lost() {
    let mut engine = board(RED_STAYS, TURNS_COLORLESS, &[]);
    engine.state.players[1].mana_pool.add(ManaColor::Red, 2);
    after_the_step(&mut engine);
    assert_eq!(engine.state().players[1].mana_pool.unspent(None), 0);
}

#[test]
fn a_power_follows_the_unspent_mana() {
    static COUNTS: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::ModifyPTByCount(PtCount::UnspentMana(Some(ManaColor::Green)))
    )];
    let mut engine = board(COUNTS, &[], &[]);
    let bear = on_board(&engine, BEAR);
    let power = |e: &Bench| e.state().object(bear).unwrap().characteristics().power;
    assert_eq!(power(&engine), Some(2));
    engine.state.players[0].mana_pool.add(ManaColor::Green, 3);
    engine.state.players[0].mana_pool.add(ManaColor::Red, 1);
    engine.state.refresh_characteristics();
    assert_eq!(power(&engine), Some(5));
    let step = engine.state().turn.step;
    walk_until(&mut engine, |e| e.state().turn.step != step);
    assert_eq!(power(&engine), Some(2), "the mana is gone, and its power");
}

#[test]
fn what_cant_become_untapped_stays_tapped() {
    static FROZEN: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::CantBecomeUntapped
    )];
    for (rule, held) in [(&[][..], false), (FROZEN, true)] {
        let mut engine = board(rule, &[], &[]);
        let bear = on_board(&engine, BEAR);
        engine.state.set_tapped(bear, true);
        engine
            .state
            .object_mut(bear)
            .unwrap()
            .counters
            .add(CounterKind::Stun, 1);
        let tapped = |e: &Bench| {
            let bear = e.state().object(bear).unwrap();
            bear.status.contains(Status::TAPPED)
        };
        let stunned = |e: &Bench| {
            let bear = e.state().object(bear).unwrap();
            bear.counters.get(CounterKind::Stun)
        };
        // A stun counter goes instead of the untapping, which can't happen.
        use_tool(&mut engine, UNTAP, Some(bear));
        assert!(tapped(&engine));
        assert_eq!(stunned(&engine), u16::from(held));
        use_tool(&mut engine, UNTAP, Some(bear));
        assert_eq!(tapped(&engine), held);
        // Its own untap step, two turns on.
        engine.state.set_tapped(bear, true);
        let turn = engine.state().turn.number;
        walk_until(&mut engine, |e| {
            e.state().turn.number == turn + 2 && holds_priority_in(e, me(), Step::Upkeep)
        });
        assert_eq!(tapped(&engine), held);
        // And {Q} is no way out.
        engine.state.set_tapped(bear, true);
        engine.state.board_state_changed();
        to_main(&mut engine, me());
        let (_, legal) = offer(&engine);
        assert_eq!(legal.abilities.contains(&(bear, 0)), !held);
    }
}

#[test]
fn counters_go_instead_of_the_creature() {
    static SURGEON: &[AbilityDef] = &[static_ability!(
        YOURS_WITH_A_COUNTER,
        Modifier::InsteadOfDestruction(DestructionInstead::RemoveCountersAndHeal(
            CounterKind::P1P1
        ))
    )];
    let mut engine = board(SURGEON, &[], &[]);
    let bear = on_board(&engine, BEAR);
    {
        let bear = engine.state.object_mut(bear).unwrap();
        bear.counters.add(CounterKind::P1P1, 2);
        bear.damage = 1;
    }
    engine.state.invalidate_projections();
    use_tool(&mut engine, DESTROY, Some(bear));
    let left = engine.state().object(bear).unwrap();
    assert_eq!(left.zone, crate::zone::Zone::Battlefield);
    assert_eq!((left.counters.get(CounterKind::P1P1), left.damage), (0, 0));
    assert!(
        !left.status.contains(Status::TAPPED),
        "it is no regeneration"
    );
    // Without a counter nothing stands in the way.
    use_tool(&mut engine, DESTROY, Some(bear));
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty());
}

#[test]
fn the_source_goes_instead_of_the_creature() {
    static EMERGENCE: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::InsteadOfDestruction(DestructionInstead::SacrificeSourceForIndestructible)
    )];
    let mut engine = board(EMERGENCE, &[], &[]);
    let bear = on_board(&engine, BEAR);
    engine.state.object_mut(bear).unwrap().damage = 5;
    settle(&mut engine, me());
    let turn = engine.state().turn.number;
    use_tool(&mut engine, DESTROY, Some(bear));
    assert!(objects(&engine, ZoneLocation::Battlefield, RULE).is_empty());
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(me()), RULE).len(),
        1
    );
    // Destroyed twice in one turn: it is indestructible until the turn ends.
    use_tool(&mut engine, DESTROY, Some(bear));
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR), [bear]);
    walk_until(&mut engine, |e| {
        e.state().turn.number == turn + 2 && holds_priority_in(e, me(), Step::Main)
    });
    use_tool(&mut engine, DESTROY, Some(bear));
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty());
}

/// Destroyed together with what it saves, the source saves it whichever of
/// the two goes first (CR 608.2f), by an effect and by lethal damage.
#[test]
fn a_source_that_goes_too_still_saves_the_other() {
    static SURGEON: &[AbilityDef] = &[static_ability!(
        YOURS_WITH_A_COUNTER,
        Modifier::InsteadOfDestruction(DestructionInstead::RemoveCountersAndHeal(
            CounterKind::P1P1
        ))
    )];
    static EMERGENCE: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::InsteadOfDestruction(DestructionInstead::SacrificeSourceForIndestructible)
    )];
    for rule in [SURGEON, EMERGENCE] {
        for source_first in [true, false] {
            let mut engine = board(rule, &[], &[]);
            let (source, bear) = (on_board(&engine, RULE), on_board(&engine, BEAR));
            let counters = &mut engine.state.object_mut(bear).unwrap().counters;
            counters.add(CounterKind::P1P1, 1);
            engine.state.invalidate_projections();
            let both = if source_first {
                [source, bear]
            } else {
                [bear, source]
            };
            crate::sba::destroy_all(&mut engine.state, &both, false);
            assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR), [bear]);
            assert!(objects(&engine, ZoneLocation::Battlefield, RULE).is_empty());
        }
    }
    // Lethal damage on both: the source is a creature like the other.
    let creature = |index, abilities| {
        card(
            index,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    for [first, second] in [[RULE, BEAR], [BEAR, RULE]] {
        let mut engine = bench(
            761,
            vec![creature(RULE, SURGEON), creature(BEAR, &[])],
            [Seat::with(&[first, second]), Seat::with(&[])],
        );
        to_main(&mut engine, me());
        let (source, bear) = (on_board(&engine, RULE), on_board(&engine, BEAR));
        let hurt = engine.state.object_mut(bear).unwrap();
        hurt.counters.add(CounterKind::P1P1, 1);
        hurt.damage = 3;
        engine.state.object_mut(source).unwrap().damage = 2;
        engine.state.invalidate_projections();
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("priority is mine");
        assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR), [bear]);
        assert!(objects(&engine, ZoneLocation::Battlefield, RULE).is_empty());
    }
}

#[test]
fn a_card_is_drawn_before_it_connives() {
    static LEADER: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::DrawBeforeConniving
    )];
    for (first, second, drawn) in [(&[][..], &[][..], 1), (LEADER, &[], 2), (LEADER, LEADER, 3)] {
        let mut engine = board(first, second, &[]);
        let bear = on_board(&engine, BEAR);
        let cards =
            |e: &Bench, zone: fn(PlayerId) -> ZoneLocation| e.state().zones.list(zone(me())).len();
        let library = cards(&engine, ZoneLocation::Library);
        let hand = cards(&engine, ZoneLocation::Hand);
        activate(&mut engine, me(), bear, 1);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert_eq!(library - cards(&engine, ZoneLocation::Library), drawn);
        assert_eq!(cards(&engine, ZoneLocation::Hand) - hand, drawn);
    }
}

#[test]
fn a_token_becomes_one_of_each() {
    static ALSO_A_COIN: &[AbilityDef] = &[AbilityDef::Replacement(
        ReplacementRule::TokensBecomeOneOfEach {
            controller_filter: &Filter::ControlledByYou,
            token_filter: &Filter::Named("Snack"),
            tokens: &[&SNACK, &COIN],
            condition: None,
        },
    )];
    let mut engine = board(ALSO_A_COIN, &[], &[]);
    use_tool(&mut engine, SNACK_NOW, None);
    let named = |e: &Bench, name: &str| {
        let list = e.state().zones.list(ZoneLocation::Battlefield);
        list.iter()
            .filter(|id| {
                let o = e.state().object(**id).unwrap();
                o.token.is_some_and(|t| t.name == name)
            })
            .count()
    };
    assert_eq!((named(&engine, "Snack"), named(&engine, "Coin")), (1, 1));
}

#[test]
fn a_card_with_the_name_of_a_permanent() {
    for (hand, offered) in [(NAMESAKE, true), (OTHER_RULE, false)] {
        let engine = board(&[], &[], &[hand]);
        let tool = on_board(&engine, TOOL);
        let (_, legal) = offer(&engine);
        assert_eq!(
            legal.abilities.contains(&(tool, DISCARD_A_NAMESAKE)),
            offered
        );
    }
}
