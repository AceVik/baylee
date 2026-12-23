//! Cards of the newest sets whose sentences several pieces make together: a
//! power-up ability heard as it is activated, an extra turn in which none can
//! be, a permanent spell or an ability with {X}, a creature and a loyalty
//! ability of an opponent.

use super::*;
use baylee_cards_dsl::prelude::{activated, cost, triggered};
use baylee_cards_dsl::{
    ActivatedAbilityKind, ActivatedUse, Activations, Amount, CostReduction, CounterKind,
    EnterModifier, Filter, Modifier, PlayerRel, StaticRule, Trigger,
};
use baylee_core::mana::ManaColor;

const WATCH: u32 = 99_860;
const HERO: u32 = 99_861;
const TURNER: u32 = 99_862;
const SPELL: u32 = 99_863;
const GROWER: u32 = 99_864;
const WELL: u32 = 99_865;
const WALKER: u32 = 99_866;
const BEAR: u32 = 99_867;

fn creature(index: u32, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        creature_face("Test creature", "{1}", 2, 2),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn counters(engine: &Bench, id: ObjectId) -> u16 {
    engine
        .state()
        .object(id)
        .expect("on the battlefield")
        .counters
        .get(CounterKind::P1P1)
}

fn legal(engine: &Bench, source: ObjectId, ability: u32) -> bool {
    offer(engine).1.abilities.contains(&(source, ability))
}

// ------------------------------------------------------------- power-up

const GROW: Effect = Effect::AddCounter {
    kind: CounterKind::P1P1,
    amount: Amount::Fixed(1),
};
static HEARS_POWER_UP: &[AbilityDef] = &[triggered!(
    Trigger::SpellOrAbility {
        who: PlayerRel::You,
        spell: None,
        ability: Some(ActivatedUse {
            source: &Filter::Any,
            loyalty: None,
            mana: None,
            with_x: false,
            kind: Some(ActivatedAbilityKind::PowerUp),
        }),
    },
    &[GROW]
)];
/// A power-up ability, and another that may be activated once.
static HERO_ABILITIES: &[AbilityDef] = &[
    activated!(
        cost!("{0}"),
        &[Effect::gain_life(1)],
        once_per_permanent = true,
        cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)
    ),
    activated!(
        cost!("{0}"),
        &[Effect::gain_life(1)],
        once_per_permanent = true
    ),
];

#[test]
fn only_your_own_power_up_abilities_are_heard() {
    let mut engine = bench_now(
        99_860,
        vec![
            creature(WATCH, HEARS_POWER_UP),
            creature(HERO, HERO_ABILITIES),
        ],
        [Seat::with(&[WATCH, HERO]), Seat::with(&[HERO])],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    for (seat, ability, heard) in [(me(), 1, 0), (me(), 0, 1), (them(), 0, 1)] {
        to_main(&mut engine, seat);
        let hero = *objects(&engine, ZoneLocation::Battlefield, HERO)
            .iter()
            .find(|id| engine.state().object(**id).unwrap().controller == seat)
            .unwrap();
        activate(&mut engine, seat, hero, ability);
        settle(&mut engine, seat);
        assert_eq!(counters(&engine, watch), heard, "{seat:?} {ability}");
    }
}

static TURNS: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[
        GROW,
        Effect::ExtraTurnWith {
            during: &[Modifier::Rule(StaticRule::CantActivate {
                who: PlayerRel::EachPlayer,
                sources: &Filter::Any,
                which: Activations::Of(ActivatedAbilityKind::PowerUp),
            })],
            end_step: &[],
        },
    ],
    once_per_permanent = true,
    cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)
)];

#[test]
fn no_power_up_ability_is_activated_during_the_extra_turn_alone() {
    let mut engine = bench_now(
        99_861,
        vec![creature(TURNER, TURNS), creature(HERO, HERO_ABILITIES)],
        [Seat::with(&[TURNER, HERO]), Seat::with(&[HERO])],
    );
    to_main(&mut engine, me());
    let turner = the(&engine, ZoneLocation::Battlefield, TURNER);
    let hero = *objects(&engine, ZoneLocation::Battlefield, HERO)
        .iter()
        .find(|id| engine.state().object(**id).unwrap().controller == me())
        .unwrap();
    let first = engine.state().turn.number;
    activate(&mut engine, me(), turner, 0);
    settle(&mut engine, me());
    assert_eq!(counters(&engine, turner), 1);
    assert!(legal(&engine, hero, 0), "this turn is not that turn");
    walk_until(&mut engine, |e| e.state().turn.number > first);
    to_main(&mut engine, me());
    assert_eq!(engine.state().turn.number, first + 1, "the extra turn");
    assert!(!legal(&engine, hero, 0));
    assert!(legal(&engine, hero, 1), "another ability");
    to_main(&mut engine, them());
    assert_eq!(engine.state().turn.number, first + 2);
    to_main(&mut engine, me());
    assert!(legal(&engine, hero, 0), "the rule ended with that turn");
}

// ------------------------------------------------------------- X becomes 5

const PERMANENT: Filter = Filter::HasType(
    TypeSet::ARTIFACT
        .union(TypeSet::BATTLE)
        .union(TypeSet::CREATURE)
        .union(TypeSet::ENCHANTMENT)
        .union(TypeSet::LAND)
        .union(TypeSet::PLANESWALKER),
);
static FIVE_FOR_EITHER: &[AbilityDef] = &[triggered!(
    Trigger::SpellOrAbility {
        who: PlayerRel::You,
        spell: Some(&Filter::And(&[PERMANENT, Filter::XInManaCost])),
        ability: Some(ActivatedUse {
            source: &Filter::Any,
            loyalty: None,
            mana: Some(false),
            with_x: true,
            kind: None,
        }),
    },
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::EventXBecomes {
            value: Amount::Fixed(5),
        }],
    }]
)];
static GAIN_X: &[AbilityDef] = &[baylee_cards_dsl::spell!(&[Effect::GainLife {
    amount: Amount::X
}])];
static RAVENOUS: &[EnterModifier] = &[EnterModifier::ravenous()];
static DRINK: &[AbilityDef] = &[
    activated!(cost!("{X}"), &[Effect::GainLife { amount: Amount::X }]),
    activated!(cost!("{1}"), &[Effect::gain_life(1)]),
];

/// `spell` of the hand, or the ability of that place on the well, for X = 1
/// where it has one; whether the offer of five came, and it is accepted.
fn with_x_of_one(engine: &mut Bench, spell: Option<u32>, ability: u32) -> bool {
    if let Some(index) = spell {
        let card = objects(engine, ZoneLocation::Hand(me()), index)[0];
        engine
            .apply(me(), PlayerAction::CastSpell { card })
            .expect("mana floats");
    } else {
        let well = the(engine, ZoneLocation::Battlefield, WELL);
        activate(engine, me(), well, ability);
    }
    if matches!(engine.pending(), Pending::ChooseNumber { .. }) {
        engine
            .apply(me(), PlayerAction::ChooseNumber(1))
            .expect("X is affordable");
    }
    let mut offered = false;
    for _ in 0..40 {
        walk_until(engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
                || e.state().zones.stack_is_empty()
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
        });
        if !matches!(engine.pending(), Pending::YesNo { .. }) {
            return offered;
        }
        offered = true;
        engine.apply(me(), PlayerAction::YesNo(true)).expect("may");
    }
    panic!("the offer comes again and again");
}

#[test]
fn a_permanent_spell_or_an_ability_with_x_takes_five_once_each_turn() {
    for spell_first in [true, false] {
        let mut engine = bench_now(
            99_862,
            vec![
                creature(WATCH, FIVE_FOR_EITHER),
                card(
                    SPELL,
                    face("Gain X", "{X}", TypeSet::SORCERY),
                    KeywordSet::EMPTY,
                    GAIN_X,
                ),
                card(
                    GROWER,
                    FaceDef {
                        enter_modifiers: RAVENOUS,
                        ..creature_face("Grower", "{X}", 1, 1)
                    },
                    KeywordSet::EMPTY,
                    &[],
                ),
                card(
                    WELL,
                    face("Well", "{1}", TypeSet::ARTIFACT),
                    KeywordSet::EMPTY,
                    DRINK,
                ),
            ],
            [
                Seat::with(&[WATCH, WELL]).holding(&[SPELL, GROWER]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        engine.state.players[0].mana_pool.add(ManaColor::Green, 9);
        engine.pending = Pending::Priority {
            player: me(),
            legal: Box::new(engine.compute_legal(me())),
        };
        assert!(!with_x_of_one(&mut engine, Some(SPELL), 0), "no permanent");
        assert!(!with_x_of_one(&mut engine, None, 1), "no X in that cost");
        let before = life(&engine, me());
        let (grown, gained) = if spell_first {
            assert!(with_x_of_one(&mut engine, Some(GROWER), 0));
            assert!(!with_x_of_one(&mut engine, None, 0), "once each turn");
            (5, 1)
        } else {
            assert!(with_x_of_one(&mut engine, None, 0));
            assert!(
                !with_x_of_one(&mut engine, Some(GROWER), 0),
                "once each turn"
            );
            (1, 5)
        };
        let grower = the(&engine, ZoneLocation::Battlefield, GROWER);
        assert_eq!(counters(&engine, grower), grown);
        assert_eq!(life(&engine, me()) - before, gained);
    }
}

// ----------------------------------------------- an opponent's doings

const fn sting(whom: PlayerRel) -> Effect {
    Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: baylee_cards_dsl::TargetSpec::Player(whom),
    }
}
static STINGS: &[AbilityDef] = &[
    triggered!(
        Trigger::EntersBattlefield(&Filter::And(&[
            Filter::CREATURE,
            Filter::ControlledByOpponent
        ])),
        &[sting(PlayerRel::ControllerOfEvent)]
    ),
    triggered!(
        Trigger::LoyaltyAbilityActivated {
            filter: &Filter::Any,
            who: PlayerRel::EachOpponent,
        },
        &[sting(PlayerRel::EventPlayer)]
    ),
];
static LOYAL: &[AbilityDef] = &[AbilityDef::Loyalty {
    cost: 1,
    effects: &[Effect::gain_life(0)],
    targets: None,
    second_targets: None,
    third_targets: None,
}];

#[test]
fn an_opponents_creature_and_loyalty_ability_cost_them_one_each() {
    let mut engine = bench_now(
        99_863,
        vec![
            creature(WATCH, STINGS),
            creature(BEAR, &[]),
            card(
                WALKER,
                FaceDef {
                    loyalty: Some(4),
                    ..face("Test walker", "{0}", TypeSet::PLANESWALKER)
                },
                KeywordSet::EMPTY,
                LOYAL,
            ),
        ],
        [
            Seat::with(&[WATCH, WALKER]).holding(&[BEAR]),
            Seat::with(&[WALKER]).holding(&[BEAR]),
        ],
    );
    for (seat, lost) in [(me(), 0), (them(), 2)] {
        to_main(&mut engine, seat);
        engine.state.players[usize::from(seat.get())]
            .mana_pool
            .add(ManaColor::Green, 1);
        let walker = *objects(&engine, ZoneLocation::Battlefield, WALKER)
            .iter()
            .find(|id| engine.state().object(**id).unwrap().controller == seat)
            .unwrap();
        engine
            .apply(
                seat,
                PlayerAction::ActivateAbility {
                    source: walker,
                    ability_index: 0,
                },
            )
            .unwrap();
        settle(&mut engine, seat);
        engine.state.players[usize::from(seat.get())]
            .mana_pool
            .add(ManaColor::Green, 1);
        engine.pending = Pending::Priority {
            player: seat,
            legal: Box::new(engine.compute_legal(seat)),
        };
        let card = the(&engine, ZoneLocation::Hand(seat), BEAR);
        engine
            .apply(seat, PlayerAction::CastSpell { card })
            .expect("mana floats");
        settle(&mut engine, seat);
        assert_eq!(life(&engine, seat), 20 - lost, "{seat:?}");
        assert_eq!(life(&engine, me()), 20);
    }
}

// ------------------------------------- a sorcery that comes back on its own

static CADET: baylee_cards_dsl::TokenDef = baylee_cards_dsl::TokenDef {
    name: "Cadet",
    types: TypeSet::CREATURE,
    subtypes: &[baylee_core::generated::subtypes::creature::WIZARD],
    power: Some(2),
    toughness: Some(2),
    ..baylee_cards_dsl::TokenDef::DEFAULT
};
/// "Create a 2/2 Wizard token named Cadet, then put a +1/+1 counter on each
/// other Wizard token you control. At the beginning of each upkeep, if an
/// opponent was dealt noncombat damage last turn, return this card from your
/// graveyard to your hand."
static STAGES: &[AbilityDef] = &[
    baylee_cards_dsl::spell!(&[Effect::CaptureAffected {
        first: &[Effect::CreateToken { token: &CADET }],
        then: &[Effect::AddCounterFilter {
            filter: &Filter::And(&[
                Filter::HasSubtype(baylee_core::generated::subtypes::creature::WIZARD),
                Filter::NotRemembered,
                Filter::IsToken,
                Filter::ControlledByYou,
            ]),
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
    }]),
    triggered!(
        Trigger::StepBegin {
            step: baylee_cards_dsl::StepKind::Upkeep,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::bounce(baylee_cards_dsl::TargetSpec::ThisObject)],
        zone = baylee_cards_dsl::TriggerZone::Graveyard,
        condition = Some(baylee_cards_dsl::Condition::NoncombatDamageLastTurn(
            PlayerRel::EachOpponent
        ))
    ),
];
static BURNS: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: baylee_cards_dsl::TargetSpec::Player(PlayerRel::EachOpponent),
    }]
)];

fn cadets(engine: &Bench) -> Vec<u16> {
    engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|&id| engine.state().object(id))
        .filter(|object| object.card.is_none())
        .map(|object| object.counters.get(CounterKind::P1P1))
        .collect()
}

#[test]
fn a_stage_is_set_again_after_a_turn_with_noncombat_damage() {
    let mut engine = bench_now(
        99_864,
        vec![
            card(
                SPELL,
                face("Test stage", "{0}", TypeSet::SORCERY),
                KeywordSet::EMPTY,
                STAGES,
            ),
            creature(WATCH, BURNS),
        ],
        [Seat::with(&[WATCH]).holding(&[SPELL]), Seat::default()],
    );
    let play = |engine: &mut Bench| {
        let card = the(engine, ZoneLocation::Hand(me()), SPELL);
        engine
            .apply(me(), PlayerAction::CastSpell { card })
            .expect("a free sorcery");
        settle(engine, me());
    };
    let buried = |engine: &Bench| objects(engine, ZoneLocation::Graveyard(me()), SPELL).len();
    to_main(&mut engine, me());
    play(&mut engine);
    assert_eq!(cadets(&engine), [0]);
    // Nobody was dealt damage: it stays through both next upkeeps.
    to_main(&mut engine, them());
    assert_eq!(buried(&engine), 1);
    to_main(&mut engine, me());
    assert_eq!(buried(&engine), 1);
    let burner = the(&engine, ZoneLocation::Battlefield, WATCH);
    activate(&mut engine, me(), burner, 0);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 19);
    to_main(&mut engine, them());
    assert_eq!(buried(&engine), 0, "back in hand at the opponent's upkeep");
    to_main(&mut engine, me());
    play(&mut engine);
    assert_eq!(cadets(&engine), [1, 0], "the other one, not the new one");
}
