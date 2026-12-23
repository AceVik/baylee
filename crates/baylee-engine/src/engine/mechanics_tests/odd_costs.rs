//! Costs that say more than a fixed price: X cards in a flashback cost, X
//! life or half one's life for an ability, permanents untapped, and "unless
//! you pay its mana cost".

use super::*;
use baylee_cards_dsl::{Amount, CostDeed, CostPart, CounterKind, Filter, PlayerRel};
use baylee_core::mana::ManaColor;

const BLAST: u32 = 99_720;
const KIN: u32 = 99_721;
const TOOL: u32 = 99_722;
const BEAR: u32 = 99_723;
const RELIC: u32 = 99_724;
const DIRGE: u32 = 99_725;

static GAINS_X: &[AbilityDef] = &[AbilityDef::Spell {
    effects: &[Effect::GainLife { amount: Amount::X }],
    targets: None,
    second_targets: None,
    third_targets: None,
    condition: None,
}];
static GAINS_ONE: &[AbilityDef] = &[AbilityDef::Spell {
    effects: GAIN_ONE,
    targets: None,
    second_targets: None,
    third_targets: None,
    condition: None,
}];
static GAIN_ONE: &[Effect] = &[Effect::GainLife {
    amount: Amount::Fixed(1),
}];

const PAY_X: u32 = 0;
const PAY_HALF: u32 = 1;
const PAY_PER_COUNTER: u32 = 2;
const UNTAP_TWO: u32 = 3;
const REMOVE_ALL: u32 = 4;
const fn costs(parts: &'static [CostPart]) -> AbilityDef {
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts,
        },
        &[Effect::DrawCards {
            amount: Amount::Fixed(1),
        }],
        None,
    )
}
static TOOLS: &[AbilityDef] = &[
    costs(&[CostPart::PayLifeX, CostPart::PayLife(2)]),
    costs(&[CostPart::Do(CostDeed::PayLife(&Amount::Half {
        base: &Amount::LifeTotal(PlayerRel::You),
        round_up: true,
    }))]),
    costs(&[CostPart::Do(CostDeed::PayLife(&Amount::Times {
        base: &Amount::CountersOnSource(CounterKind::Charge),
        factor: 3,
    }))]),
    costs(&[
        CostPart::UntapOther(&Filter::YOUR_CREATURE),
        CostPart::UntapOther(&Filter::YOUR_CREATURE),
    ]),
    // "Remove all charge counters from this: You gain 1 life for each charge
    // counter removed this way."
    AbilityDef::Activated {
        cost: Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::RemoveCounterSelfX {
                kind: CounterKind::Charge,
            }],
        },
        effects: &[Effect::GainLife { amount: Amount::X }],
        targets: None,
        second_targets: None,
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Defined(Amount::CountersOnSource(
            CounterKind::Charge,
        )),
        cost_reduction: None,
    },
];
static RELICS: &[AbilityDef] = &[free(
    &[Effect::PlayerMayPayItsManaCostOr {
        player: PlayerRel::You,
        effect: &Effect::SacrificeSelf,
    }],
    None,
)];

fn board(mine: &[u32], hand: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let flashback = |parts| FaceDef {
        flashback: Some(ManaCost::ZERO),
        flashback_parts: parts,
        ..face("Blast", "{X}{X}{R}", TypeSet::SORCERY)
    };
    let mut engine = bench(
        720,
        vec![
            card(
                BLAST,
                flashback(&[CostPart::DiscardX(&Filter::Any)]),
                none,
                GAINS_X,
            ),
            card(
                KIN,
                flashback(&[CostPart::Behold(&Filter::CREATURE); 3]),
                none,
                GAINS_ONE,
            ),
            card(
                DIRGE,
                flashback(&[CostPart::ExileFromGraveyardX(&Filter::Any)]),
                none,
                GAINS_X,
            ),
            card(TOOL, face("Tool", "{0}", TypeSet::ARTIFACT), none, TOOLS),
            card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
            card(
                RELIC,
                face("Relic", "{1}{U}", TypeSet::ARTIFACT),
                none,
                RELICS,
            ),
        ],
        [Seat::with(mine).holding(hand), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    engine
}

fn in_hand(engine: &Bench) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(me())).len()
}

/// Puts the one `index` of the hand into the graveyard and says which it is.
fn bury(engine: &mut Bench, index: u32) -> ObjectId {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .state
        .move_object(
            card,
            ZoneLocation::Graveyard(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the card moves");
    // The offer is made anew when priority comes round again.
    let turn = engine.state().turn.number;
    walk_until(engine, |e| {
        e.state().turn.number == turn + 2 && holds_priority_in(e, me(), Step::Main)
    });
    card
}

fn choose(engine: &mut Bench, objects: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: objects.to_vec(),
            },
        )
        .expect("these pay");
}

/// Conflagrate: X is announced, then that many cards are discarded, and the
/// X of the spell is that number.
#[test]
fn a_flashback_cost_takes_x_cards() {
    let mut engine = board(&[], &[BLAST, BEAR, BEAR, BEAR]);
    let blast = bury(&mut engine, BLAST);
    let held = in_hand(&engine);
    engine
        .apply(me(), PlayerAction::CastSpell { card: blast })
        .expect("cast from the graveyard");
    let Pending::ChooseNumber { min, max, .. } = *engine.pending() else {
        panic!("which X, not {:?}", engine.pending());
    };
    assert_eq!((min as usize, max as usize), (0, held));
    engine
        .apply(me(), PlayerAction::ChooseNumber(2))
        .expect("two");
    let bears = objects(&engine, ZoneLocation::Hand(me()), BEAR);
    let mut named = 0;
    while let Pending::ChooseCards { min, .. } = engine.pending().clone() {
        let more = named + usize::from(min);
        choose(&mut engine, &bears[named..more]);
        named = more;
    }
    settle(&mut engine, me());
    assert_eq!(held - in_hand(&engine), 2);
    assert_eq!(life(&engine, me()), 22);
    assert_eq!(
        engine.state().object(blast).map(|o| o.zone),
        Some(crate::zone::Zone::Exile)
    );
}

/// Summons of Saruman: the spell has left the graveyard when its own cost is
/// paid (CR 601.2a), so it is none of the X cards.
#[test]
fn a_flashback_spell_does_not_exile_itself_to_pay() {
    let mut engine = board(&[], &[DIRGE, BEAR]);
    let bear = the(&engine, ZoneLocation::Hand(me()), BEAR);
    engine
        .state
        .move_object(
            bear,
            ZoneLocation::Graveyard(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the card moves");
    let dirge = bury(&mut engine, DIRGE);
    let buried = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(me()))
        .len();
    engine
        .apply(me(), PlayerAction::CastSpell { card: dirge })
        .expect("cast from the graveyard");
    let Pending::ChooseNumber { max, .. } = *engine.pending() else {
        panic!("which X, not {:?}", engine.pending());
    };
    assert_eq!(max as usize, buried - 1);
}

/// Kindle the Inner Flame: three different ones, revealed or chosen.
#[test]
fn a_flashback_cost_beholds_three_different_cards() {
    for bears_held in [1, 2] {
        let hand = [&[KIN][..], &[BEAR; 2][..bears_held]].concat();
        let mut engine = board(&[BEAR], &hand);
        let kin = bury(&mut engine, KIN);
        let offered = offer(&engine).1.castable.contains(&kin);
        assert_eq!(offered, bears_held == 2, "{bears_held} held, one in play");
        if !offered {
            continue;
        }
        engine
            .apply(me(), PlayerAction::CastSpell { card: kin })
            .expect("three to behold");
        let mut beheld = Vec::new();
        while let Pending::ChooseCards { options, .. } = engine.pending().clone() {
            assert!(options.iter().all(|id| !beheld.contains(id)));
            beheld.push(options[0]);
            choose(&mut engine, &options[..1]);
        }
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 21);
        assert_eq!(objects(&engine, ZoneLocation::Hand(me()), BEAR).len(), 2);
        assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR).len(), 1);
    }
}

/// X life beside 2 fixed: no more than there is after the 2.
#[test]
fn an_ability_costs_x_life() {
    let mut engine = board(&[TOOL], &[]);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    activate(&mut engine, me(), tool, PAY_X);
    let Pending::ChooseNumber { min, max, .. } = *engine.pending() else {
        panic!("which X, not {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 18));
    engine
        .apply(me(), PlayerAction::ChooseNumber(5))
        .expect("five");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 13);
}

/// Half of 7, rounded up, is read as the ability is activated; 3 for each
/// counter is nothing without one, and more than there is can't be paid
/// (CR 119.4).
#[test]
fn a_life_cost_follows_the_board() {
    let mut engine = board(&[TOOL], &[]);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    engine.state.players[0].life = 7;
    activate(&mut engine, me(), tool, PAY_HALF);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 3);
    activate(&mut engine, me(), tool, PAY_PER_COUNTER);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 3);
    for (counters, payable) in [(1, true), (1, false)] {
        engine.state.players[0].life = 5;
        let object = engine.state.object_mut(tool).unwrap();
        object.counters.add(CounterKind::Charge, counters);
        engine.refresh_offer();
        assert_eq!(
            offer(&engine)
                .1
                .abilities
                .contains(&(tool, PAY_PER_COUNTER)),
            payable
        );
        if payable {
            activate(&mut engine, me(), tool, PAY_PER_COUNTER);
            settle(&mut engine, me());
            assert_eq!(life(&engine, me()), 2);
        }
    }
}

/// Two tapped creatures of one's own, which come back upright.
#[test]
fn creatures_are_untapped_to_pay() {
    let mut engine = board(&[TOOL, BEAR, BEAR, BEAR], &[]);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    let offered = |engine: &Bench| offer(engine).1.abilities.contains(&(tool, UNTAP_TWO));
    engine.state.set_tapped(bears[0], true);
    engine.refresh_offer();
    assert!(!offered(&engine), "one is not two");
    engine.state.set_tapped(bears[2], true);
    engine.refresh_offer();
    assert!(offered(&engine));
    activate(&mut engine, me(), tool, UNTAP_TWO);
    while let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        assert!(!options.contains(&bears[1]), "it is not tapped");
        choose(&mut engine, &options[..1]);
    }
    settle(&mut engine, me());
    for bear in bears {
        let status = engine.state().object(bear).unwrap().status;
        assert!(!status.contains(crate::object::Status::TAPPED));
    }
}

/// {1}{U}, not two mana of any kind, and the Relic stays; it goes without.
#[test]
fn a_permanent_is_kept_for_its_own_mana_cost() {
    for (blue, pays) in [(1, true), (0, false)] {
        let mut engine = board(&[RELIC], &[]);
        let relic = the(&engine, ZoneLocation::Battlefield, RELIC);
        let pool = &mut engine.state.players[0].mana_pool;
        pool.add(ManaColor::Blue, blue);
        pool.add(ManaColor::Green, 2 - blue);
        activate(&mut engine, me(), relic, 0);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        let Pending::YesNo {
            prompt: crate::choice::YesNoPrompt::PayMana { cost },
            ..
        } = *engine.pending()
        else {
            panic!("pay its cost, not {:?}", engine.pending());
        };
        assert_eq!(cost, ManaCost::parse("{1}{U}"));
        let answered = engine.apply(me(), PlayerAction::YesNo(true));
        if answered.is_err() {
            engine
                .apply(me(), PlayerAction::YesNo(false))
                .expect("a no");
        }
        settle(&mut engine, me());
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, RELIC).len(),
            usize::from(pays)
        );
    }
}

/// All of them and no fewer: nobody names a number, counters of another kind
/// stay, and none is a price that can be paid.
#[test]
fn all_counters_of_a_kind_are_removed() {
    let mut engine = board(&[TOOL], &[]);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    let counters = &mut engine.state.object_mut(tool).unwrap().counters;
    counters.add(CounterKind::Charge, 3);
    counters.add(CounterKind::P1P1, 2);
    engine.refresh_offer();
    for gained in [3, 0] {
        let before = life(&engine, me());
        activate(&mut engine, me(), tool, REMOVE_ALL);
        assert!(
            matches!(engine.pending(), Pending::Priority { .. }),
            "asked {:?}",
            engine.pending()
        );
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + gained);
        let counters = &engine.state().object(tool).unwrap().counters;
        assert_eq!(counters.get(CounterKind::Charge), 0);
        assert_eq!(counters.get(CounterKind::P1P1), 2);
    }
}
