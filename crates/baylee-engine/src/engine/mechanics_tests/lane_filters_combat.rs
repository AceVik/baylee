//! Attacking alone, a permanent with something attached to it, a color in a
//! mana cost, and what a few cards ask of the whole game: who has dealt combat
//! damage, extra turns, and the numbers an event carries. Made-up cards.

use super::*;
use crate::event::Cause;
use crate::state::game_facts::GameFacts;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, CounterKind, DelayedDuration, DelayedStep, DelayedTriggerWhen,
    Duration, Filter, Modifier, MoveSubject, PlayerRel, TargetSpec, Trigger, TriggerRemember,
    ZoneRef, ZoneSel, static_ability, triggered,
};
use baylee_core::color::Color;
use baylee_core::mana::ManaColor;

const BEAR: u32 = 99_790;
const RUNT: u32 = 99_791;
const SLAYER: u32 = 99_792;
const BADGE: u32 = 99_793;
const SCOUT: u32 = 99_794;
const HYBRID: u32 = 99_795;
const BANNER: u32 = 99_796;
const SPITTER: u32 = 99_797;
const HOURGLASS: u32 = 99_798;
const ALMANAC: u32 = 99_799;
const PRISM: u32 = 99_800;
const TIDE: u32 = 99_801;
const TALLY: u32 = 99_802;
const DENIAL: u32 = 99_803;
const PAIR: u32 = 99_804;
const WALL: u32 = 99_805;
const TAKER: u32 = 99_806;
const PURGE: u32 = 99_807;
const ISLET: u32 = 99_808;
const MOOR: u32 = 99_809;

static SLAY_ONE: &[AbilityDef] = &[free(
    &[Effect::Destroy {
        target: TargetSpec::Object(&Filter::CREATURE),
        no_regen: false,
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];
static BADGED: Filter = Filter::HasAttached(&Filter::Named("Badge"));
static ANOTHER_BADGED: Filter = Filter::And(&[Filter::CREATURE, Filter::Another, BADGED]);
static WITH_A_BADGED_FRIEND: Filter =
    Filter::And(&[Filter::This, Filter::ControllerControls(&ANOTHER_BADGED)]);
static SCOUTS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&WITH_A_BADGED_FRIEND),
    &[Effect::gain_life(1)]
)];
static FRESH: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::HasDealtCombatDamage)]);
static FRESH_ARE_BIGGER: &[AbilityDef] = &[static_ability!(FRESH, Modifier::ModifyPT(3, 3))];
static SPITS: &[AbilityDef] = &[free(
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::Player(PlayerRel::EachOpponent),
    }],
    None,
)];
static ONE_MORE_TURN: &[AbilityDef] = &[free(&[Effect::TakeExtraTurn], None)];
static EXTRA_TURNS: &[AbilityDef] = &[free(
    &[Effect::GainLife {
        amount: Amount::ExtraTurnsBegun,
    }],
    None,
)];
static COLORS: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::ControlledByYou),
    &[Effect::GainLife {
        amount: Amount::EventColors,
    }]
)];
static BLUE_SYMBOLS: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::ControlledByYou),
    &[Effect::GainLife {
        amount: Amount::EventManaSymbols(Color::Blue),
    }]
)];
static GROWS: &[AbilityDef] = &[
    free(
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(3),
        }],
        None,
    ),
    triggered!(
        Trigger::CountersPlaced {
            filter: &Filter::This,
            kind: CounterKind::P1P1,
            by: PlayerRel::You,
            first_this_turn: false,
        },
        &[Effect::GainLife {
            amount: Amount::EventAmount,
        }]
    ),
];
static DENIES: &[AbilityDef] = &[free(
    &[Effect::CounterTargetSpell],
    Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
)];

static WATCHED: &[Effect] = &[Effect::AddCounterFilter {
    filter: &Filter::Reference,
    kind: CounterKind::P1P1,
    amount: Amount::Fixed(1),
}];
static IN_PAIRS: &[AbilityDef] = &[triggered!(
    Trigger::AttackWithExactly(2),
    &[
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[
                Effect::PumpEventObject {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::FIRST_STRIKE,
                    duration: Duration::UntilEndOfTurn,
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::OnTrigger {
                        trigger: &Trigger::DealsCombatDamageToPlayer(&Filter::This),
                        watch: TriggerRemember::EventObject,
                        duration: DelayedDuration::ThisCombat,
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::None,
                    effects: WATCHED,
                },
            ],
        },
        Effect::gain_life(1),
    ]
)];
static BACK_TAPPED: &[Effect] = &[Effect::MoveAndModify {
    subject: MoveSubject::Target(TargetSpec::EventObject),
    expected_origin: Some(ZoneRef::Exile),
    blink: false,
    owner_control: true,
    tapped: true,
    face: None,
    counters: None,
    modifiers: &[],
    duration: Duration::Indefinitely,
    attach_source: false,
    when_source_leaves: None,
}];
static TAKES_ONE: &[AbilityDef] = &[triggered!(
    Trigger::OneOrMoreCardsDiscarded {
        who: PlayerRel::You,
        filter: &Filter::LAND,
        first_this_turn: false,
        per_player: true,
    },
    &[Effect::MayDo {
        effects: &[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Found,
            filter: &Filter::InZone(ZoneRef::Graveyard),
            min: 1,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::Exile,
            not_chosen_movement: ChooseMove::None,
            then: &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false,
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EventObject,
                effects: BACK_TAPPED,
            }],
            for_unchosen: &[],
        }],
    }]
)];
static PURGES: &[AbilityDef] = &[free(
    &[Effect::DiscardForPlayers {
        who: PlayerRel::You,
        count: 3,
    }],
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let artifact = |name| face(name, "{0}", TypeSet::ARTIFACT);
    vec![
        plain(BEAR, creature_face("Bear", "{2}{R}", 2, 2), &[]),
        plain(RUNT, creature_face("Runt", "{1}", 1, 1), &[]),
        plain(SLAYER, artifact("Slayer"), SLAY_ONE),
        plain(
            BADGE,
            FaceDef {
                subtypes: &[baylee_core::generated::subtypes::artifact::EQUIPMENT],
                ..artifact("Badge")
            },
            &[],
        ),
        plain(SCOUT, creature_face("Scout", "{1}", 1, 1), SCOUTS),
        plain(HYBRID, face("Hybrid", "{U}{U}{U/R}", TypeSet::SORCERY), &[]),
        plain(BANNER, artifact("Banner"), FRESH_ARE_BIGGER),
        plain(SPITTER, creature_face("Spitter", "{1}", 2, 2), SPITS),
        plain(HOURGLASS, artifact("Hourglass"), ONE_MORE_TURN),
        plain(ALMANAC, artifact("Almanac"), EXTRA_TURNS),
        plain(PRISM, artifact("Prism"), COLORS),
        plain(TIDE, artifact("Tide"), BLUE_SYMBOLS),
        plain(TALLY, creature_face("Tally", "{1}", 1, 1), GROWS),
        plain(DENIAL, artifact("Denial"), DENIES),
        plain(PAIR, artifact("Pair"), IN_PAIRS),
        plain(WALL, creature_face("Wall", "{1}", 0, 5), &[]),
        plain(TAKER, artifact("Taker"), TAKES_ONE),
        plain(PURGE, artifact("Purge"), PURGES),
        plain(ISLET, face("Islet", "", TypeSet::LAND), &[]),
        plain(MOOR, face("Moor", "", TypeSet::LAND), &[]),
    ]
}

fn board(seed: u64, mine: Seat, theirs: Seat) -> Bench {
    let mut engine = bench(seed, cards(), [mine, theirs]);
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, card: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, card)
}

fn is(engine: &Bench, filter: &Filter, id: ObjectId) -> bool {
    let state = engine.state();
    let object = state.object(id).expect("the object is there");
    crate::eval::matches(filter, state, object, me(), id)
}

fn power(engine: &Bench, id: ObjectId) -> Option<i16> {
    let object = engine.state().object(id).expect("the object is there");
    object.characteristics().power
}

fn attack_with(engine: &mut Bench, creatures: &[ObjectId]) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let attackers = creatures
        .iter()
        .map(|&id| (id, baylee_core::ids::Defender::Player(them())))
        .collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("they may attack");
}

fn to_step(engine: &mut Bench, step: crate::turn::Step) {
    walk_until(engine, |e| holds_priority_in(e, me(), step));
}

fn use_ability(engine: &mut Bench, card: u32) {
    let source = on_board(engine, card);
    activate(engine, me(), source, 0);
    settle(engine, me());
}

/// CR 506.5: a creature attacks alone when it is the only attacking creature,
/// even if others were declared with it.
#[test]
fn a_creature_attacks_alone_once_the_others_are_gone() {
    let mut engine = board(790, Seat::with(&[BEAR, RUNT, SLAYER]), Seat::default());
    let (bear, runt) = (on_board(&engine, BEAR), on_board(&engine, RUNT));
    assert!(!is(&engine, &Filter::AttackingAlone, bear), "no combat yet");
    attack_with(&mut engine, &[bear, runt]);
    settle(&mut engine, me());
    assert!(!is(&engine, &Filter::AttackingAlone, bear));
    assert!(!is(&engine, &Filter::AttackingAlone, runt));
    let slayer = on_board(&engine, SLAYER);
    activate(&mut engine, me(), slayer, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![runt],
                players: vec![],
            },
        )
        .expect("a creature is a legal target");
    settle(&mut engine, me());
    assert!(is(&engine, &Filter::AttackingAlone, bear));
    let slayer = on_board(&engine, SLAYER);
    assert!(!is(&engine, &Filter::AttackingAlone, slayer));
}

/// The badge has to be on another creature of the attacker's controller; one
/// on the attacker, or on an opponent's creature, does not do.
#[test]
fn an_attack_asks_for_another_creature_with_a_badge() {
    for (seed, wearer, gained) in [(791, BEAR, 1), (792, SCOUT, 0), (793, RUNT, 0)] {
        let mut engine = board(seed, Seat::with(&[SCOUT, BEAR, BADGE]), Seat::with(&[RUNT]));
        let (badge, wearer) = (on_board(&engine, BADGE), on_board(&engine, wearer));
        assert!(!is(&engine, &BADGED, wearer));
        engine.state.attach(badge, wearer);
        assert!(is(&engine, &BADGED, wearer));
        assert!(!is(&engine, &BADGED, badge));
        let before = life(&engine, me());
        let scout = on_board(&engine, SCOUT);
        attack_with(&mut engine, &[scout]);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + gained, "seed {seed}");
    }
}

/// CR 107.4e: a hybrid symbol is both of its colors.
#[test]
fn a_hybrid_symbol_is_a_color_in_a_mana_cost() {
    let engine = board(794, Seat::with(&[BEAR]).holding(&[HYBRID]), Seat::default());
    let bear = on_board(&engine, BEAR);
    let hybrid = the(&engine, ZoneLocation::Hand(me()), HYBRID);
    for (color, in_bear, in_hybrid) in [
        (Color::Blue, false, true),
        (Color::Red, true, true),
        (Color::Green, false, false),
    ] {
        let filter = Filter::ColorInManaCost(color);
        assert_eq!(is(&engine, &filter, bear), in_bear, "{color:?}");
        assert_eq!(is(&engine, &filter, hybrid), in_hybrid, "{color:?}");
    }
}

/// Damage by an ability is no combat damage, and a creature that left and came
/// back is another one (CR 400.7).
#[test]
fn a_creature_is_fresh_until_it_deals_combat_damage() {
    let mut engine = board(795, Seat::with(&[SPITTER, BANNER]), Seat::default());
    let spitter = on_board(&engine, SPITTER);
    use_ability(&mut engine, SPITTER);
    assert_eq!(power(&engine, spitter), Some(5));
    attack_with(&mut engine, &[spitter]);
    settle(&mut engine, me());
    assert_eq!(power(&engine, spitter), Some(5), "attacking is not enough");
    to_step(&mut engine, crate::turn::Step::CombatEnd);
    assert_eq!(power(&engine, spitter), Some(2));
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for zone in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
        state
            .move_object(spitter, zone, ZonePosition::Top, Cause::DevCommand)
            .expect("the blink");
    }
    settle(&mut engine, me());
    assert!(!is(&engine, &Filter::HasDealtCombatDamage, spitter));
}

/// A game in which no card asks keeps no such record, so its replay hashes
/// are the ones it always had.
#[test]
fn nobody_asks_and_nothing_is_kept() {
    let mut engine = board(796, Seat::with(&[SPITTER, HOURGLASS]), Seat::default());
    let spitter = on_board(&engine, SPITTER);
    let turn = engine.state().turn.number;
    use_ability(&mut engine, HOURGLASS);
    attack_with(&mut engine, &[spitter]);
    walk_until(&mut engine, |e| e.state().turn.number > turn);
    assert_eq!(engine.state().turn.active, me(), "the extra turn");
    assert_eq!(engine.state().game_facts, GameFacts::default());
}

/// An extra turn counts once it begins, and only for who takes it.
#[test]
fn an_extra_turn_counts_when_it_begins() {
    let mut engine = board(797, Seat::with(&[HOURGLASS, ALMANAC]), Seat::default());
    let turn = engine.state().turn.number;
    let start = life(&engine, me());
    use_ability(&mut engine, HOURGLASS);
    use_ability(&mut engine, ALMANAC);
    assert_eq!(life(&engine, me()), start, "not taken yet");
    walk_until(&mut engine, |e| e.state().turn.number > turn);
    to_main(&mut engine, me());
    assert_eq!(engine.state().turn.number, turn + 1);
    use_ability(&mut engine, ALMANAC);
    assert_eq!(life(&engine, me()), start + 1);
    walk_until(&mut engine, |e| e.state().turn.number > turn + 2);
    to_main(&mut engine, me());
    use_ability(&mut engine, ALMANAC);
    assert_eq!(life(&engine, me()), start + 2, "an ordinary turn adds none");
}

/// The colors and the symbols of the spell that was cast, also when it has
/// been countered before the trigger resolves (CR 608.2h).
#[test]
fn a_cast_trigger_counts_the_colors_and_symbols_of_the_spell() {
    for (seed, watcher, countered, gained) in [
        (798, PRISM, false, 2),
        (799, PRISM, true, 2),
        (800, TIDE, false, 3),
        (801, TIDE, true, 3),
    ] {
        let mut engine = board(
            seed,
            Seat::with(&[watcher, DENIAL]).holding(&[HYBRID]),
            Seat::default(),
        );
        engine.state.players[0].mana_pool.add(ManaColor::Blue, 3);
        engine.pending = Pending::Priority {
            player: me(),
            legal: Box::new(engine.compute_legal(me())),
        };
        let before = life(&engine, me());
        let spell = the(&engine, ZoneLocation::Hand(me()), HYBRID);
        engine
            .apply(me(), PlayerAction::CastSpell { card: spell })
            .expect("the spell can be cast");
        if countered {
            let denial = on_board(&engine, DENIAL);
            activate(&mut engine, me(), denial, 0);
            if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
                engine
                    .apply(
                        me(),
                        PlayerAction::ChooseTargets {
                            objects: vec![spell],
                            players: vec![],
                        },
                    )
                    .expect("a spell is a legal target");
            }
        }
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + gained, "seed {seed}");
    }
}

/// "That many", of the counters that were put. `COMPAT(rules_revision 6)`:
/// below it such a trigger carried no number.
#[test]
fn a_counters_trigger_knows_how_many_were_put() {
    for (seed, revision, gained) in [(802, 6, 3), (803, 5, 0)] {
        let mut engine = board(seed, Seat::with(&[TALLY]), Seat::default());
        engine.state.rules_revision = revision;
        let before = life(&engine, me());
        use_ability(&mut engine, TALLY);
        assert_eq!(life(&engine, me()), before + gained, "revision {revision}");
    }
}

/// Exactly two, and "those creatures" are the two that attacked: each gets its
/// counter only for combat damage it deals itself to a player this combat.
#[test]
fn an_attack_with_exactly_two_creatures_watches_those_two() {
    for (seed, attackers, triggers) in [
        (804, &[BEAR][..], false),
        (805, &[BEAR, RUNT][..], true),
        (806, &[BEAR, RUNT, SPITTER][..], false),
    ] {
        let mut engine = board(
            seed,
            Seat::with(&[PAIR, BEAR, RUNT, SPITTER]),
            Seat::with(&[WALL]),
        );
        let [bear, runt, wall] = [BEAR, RUNT, WALL].map(|card| on_board(&engine, card));
        let attacking: Vec<_> = attackers.iter().map(|&c| on_board(&engine, c)).collect();
        let before = life(&engine, me());
        attack_with(&mut engine, &attacking);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + i32::from(triggers));
        let strikes_first = |engine: &Bench, id| {
            let object = engine.state().object(id).expect("it is there");
            object
                .characteristics()
                .keywords
                .contains(KeywordSet::FIRST_STRIKE)
        };
        assert_eq!(strikes_first(&engine, bear), triggers);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
        });
        engine
            .apply(
                them(),
                PlayerAction::DeclareBlockers {
                    blockers: vec![(wall, bear)],
                },
            )
            .expect("it may block");
        to_step(&mut engine, crate::turn::Step::CombatEnd);
        assert_eq!(power(&engine, bear), Some(2), "blocked, seed {seed}");
        let grown = if triggers { 2 } else { 1 };
        assert_eq!(power(&engine, runt), Some(grown), "seed {seed}");
    }
}

/// Of the cards discarded together only those the event was about, and only
/// while they are in the graveyard, can be taken; the one taken comes back
/// tapped at the next end step, once.
#[test]
fn one_of_the_discarded_lands_is_taken_and_comes_back_tapped() {
    for (seed, moved_on) in [(807, false), (808, true)] {
        let mut engine = board(
            seed,
            Seat::with(&[TAKER, PURGE]).holding(&[ISLET, MOOR, RUNT]),
            Seat::default(),
        );
        let [islet, moor, runt] =
            [ISLET, MOOR, RUNT].map(|card| the(&engine, ZoneLocation::Hand(me()), card));
        let purge = on_board(&engine, PURGE);
        activate(&mut engine, me(), purge, 0);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let discarded = PlayerAction::ChooseObjects {
            objects: vec![islet, moor, runt],
        };
        engine.apply(me(), discarded).expect("three are discarded");
        if moved_on {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::Priority { .. })
            });
            engine
                .dev_state_mut(me())
                .expect("dev commands")
                .move_object(
                    islet,
                    ZoneLocation::Hand(me()),
                    ZonePosition::Top,
                    Cause::DevCommand,
                )
                .expect("the move");
        }
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        engine
            .apply(me(), PlayerAction::YesNo(true))
            .expect("an answer");
        if let Pending::ChooseCards { options, .. } = engine.pending() {
            let offered: std::collections::BTreeSet<_> = options.iter().copied().collect();
            let expected = if moved_on {
                [moor].into()
            } else {
                [islet, moor].into()
            };
            assert_eq!(offered, expected, "seed {seed}");
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseObjects {
                        objects: vec![moor],
                    },
                )
                .expect("one of them");
        }
        settle(&mut engine, me());
        let zone = |engine: &Bench, id| engine.state().object(id).expect("it is there").zone;
        assert_eq!(zone(&engine, moor), crate::zone::Zone::Exile);
        to_step(&mut engine, crate::turn::Step::End);
        assert_eq!(zone(&engine, moor), crate::zone::Zone::Battlefield);
        let land = engine.state().object(moor).expect("it is there");
        assert!(land.status.contains(crate::object::Status::TAPPED));
        assert_ne!(zone(&engine, islet), crate::zone::Zone::Battlefield);
        assert_eq!(zone(&engine, runt), crate::zone::Zone::Graveyard);
    }
}
