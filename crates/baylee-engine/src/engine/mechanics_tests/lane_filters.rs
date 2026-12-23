//! The filters, amounts and player rules of the lane "filters" against
//! made-up cards: goaded, renowned, suspended and transformed permanents,
//! even mana values, your speed, the highest life total among opponents and
//! a player with shroud.

use super::*;
use crate::event::Cause;
use baylee_cards_dsl::{
    Amount, AmountCmp, Condition, CounterKind, Filter, LifeTotalOperand, Modifier, PlayerRel,
    TargetSpec, ThisWay, Trigger, TriggerZone, static_ability,
};

const BEAR: u32 = 99_740;
const TAUNT: u32 = 99_741;
const BANNER: u32 = 99_742;
const WAKE: u32 = 99_743;
const MARK: u32 = 99_744;
const MASK: u32 = 99_745;
const PINGER: u32 = 99_746;
const TURNER: u32 = 99_747;
const SLEEPER: u32 = 99_748;
const PIERCER: u32 = 99_749;
const X_SPELL: u32 = 99_750;
const SLAYER: u32 = 99_751;
const VIGIL: u32 = 99_752;
const BREAKER: u32 = 99_753;

static GOADED_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::Goaded]);
static A_BEAR: Filter = Filter::And(&[Filter::CREATURE, Filter::Named("Bear")]);
static GOAD_ONE: &[AbilityDef] = &[free(
    &[Effect::Goad {
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];
static SLAY_ONE: &[AbilityDef] = &[free(
    &[Effect::Destroy {
        target: TargetSpec::Object(&Filter::CREATURE),
        no_regen: false,
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];
static GOADED_ARE_BIGGER: &[AbilityDef] =
    &[static_ability!(GOADED_CREATURE, Modifier::ModifyPT(3, 3))];
static GOADED_DIED: &[AbilityDef] = &[AbilityDef::Triggered {
    trigger: Trigger::Dies(&GOADED_CREATURE),
    effects: &[Effect::gain_life(1)],
    targets: None,
    second_targets: None,
    third_targets: None,
    zone: TriggerZone::Battlefield,
    once_per_turn: false,
    condition: None,
    resolves_if_targets_illegal: false,
}];
static BREAK: &[AbilityDef] = &[free(
    &[
        Effect::SacrificeFilter {
            who: PlayerRel::EachOpponent,
            filter: &Filter::CREATURE,
        },
        Effect::DiscardAmountForPlayers {
            who: PlayerRel::EachOpponent,
            amount: Amount::ConstantMinus {
                constant: 1,
                subtract: &Amount::ThisWayBy {
                    what: ThisWay::SacrificedCount,
                    who: PlayerRel::Recipient,
                },
            },
        },
    ],
    None,
)];
static BLOCKING_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::Blocking]);
static BLOCKER_DIED: &[AbilityDef] = &[AbilityDef::Triggered {
    trigger: Trigger::Dies(&BLOCKING_CREATURE),
    effects: &[Effect::gain_life(1)],
    targets: None,
    second_targets: None,
    third_targets: None,
    zone: TriggerZone::Battlefield,
    once_per_turn: false,
    condition: None,
    resolves_if_targets_illegal: false,
}];
static MARKED: &[AbilityDef] = &[static_ability!(A_BEAR, Modifier::Goaded)];
static SHROUDED: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::PlayerShroud {
        who: PlayerRel::You
    }
)];
static PIERCING: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::IgnoreOpponentsHexproof
)];
static PING: &[AbilityDef] = &[free(
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::AnyPlayer,
    }],
    Some(TargetReq::one(TargetSpec::AnyPlayer)),
)];
static ASLEEP: &[AbilityDef] = &[AbilityDef::Suspend {
    counters: 2,
    cost: ManaCost::parse("{G}"),
}];

fn turner() -> &'static CardDef {
    let back = FaceDef {
        castable_from_hand: false,
        ..creature_face("Turned", "{0}", 4, 4)
    };
    Box::leak(Box::new(CardDef {
        index: CardIndex::new(TURNER),
        oracle_id: "test",
        scryfall_id: "test",
        faces: Box::leak(Box::new([creature_face("Turner", "{1}", 2, 2), back])),
        color_identity: baylee_core::color::ColorSet::EMPTY,
        keywords: KeywordSet::EMPTY,
        commander: CommanderRule::NotEligible,
        partner: PartnerKind::None,
        fuse: false,
        coverage: Coverage::Implemented,
        abilities: &[],
        copies: baylee_cards_dsl::CopyLimit::Format,
        deck_rules: &[],
    }))
}

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let artifact = |name| face(name, "{0}", TypeSet::ARTIFACT);
    vec![
        plain(BEAR, creature_face("Bear", "{3}", 2, 2), &[]),
        plain(TAUNT, artifact("Taunt"), GOAD_ONE),
        plain(SLAYER, artifact("Slayer"), SLAY_ONE),
        plain(BANNER, artifact("Banner"), GOADED_ARE_BIGGER),
        plain(WAKE, artifact("Wake"), GOADED_DIED),
        plain(MARK, artifact("Mark"), MARKED),
        plain(MASK, artifact("Mask"), SHROUDED),
        plain(VIGIL, artifact("Vigil"), BLOCKER_DIED),
        plain(BREAKER, artifact("Breaker"), BREAK),
        plain(PINGER, artifact("Pinger"), PING),
        plain(PIERCER, artifact("Piercer"), PIERCING),
        plain(SLEEPER, creature_face("Sleeper", "{4}{G}", 4, 4), ASLEEP),
        plain(X_SPELL, face("X spell", "{X}{R}", TypeSet::SORCERY), &[]),
        turner(),
    ]
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards(), seats);
    to_main(&mut engine, me());
    engine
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

/// Activates the ability of my `card` at `creature` and lets it resolve.
fn aim(engine: &mut Bench, card: u32, creature: ObjectId) {
    let source = the(engine, ZoneLocation::Battlefield, card);
    activate(engine, me(), source, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![creature],
                players: vec![],
            },
        )
        .expect("a creature is a legal target");
    settle(engine, me());
}

fn goad(engine: &mut Bench, creature: ObjectId) {
    aim(engine, TAUNT, creature);
}

fn dies(engine: &mut Bench, creature: ObjectId) {
    aim(engine, SLAYER, creature);
}

/// CR 701.15a, 701.15b: goaded from the resolution until the goader's next
/// turn, and an effect whose set is the goaded creatures follows both ends.
#[test]
fn a_goaded_creature_is_one_until_the_goaders_next_turn() {
    let mut engine = board(
        740,
        [Seat::with(&[TAUNT, BANNER]), Seat::with(&[BEAR, TURNER])],
    );
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let other = the(&engine, ZoneLocation::Battlefield, TURNER);
    assert!(!is(&engine, &Filter::Goaded, bear));
    assert_eq!(power(&engine, bear), Some(2));
    goad(&mut engine, bear);
    assert!(is(&engine, &Filter::Goaded, bear));
    assert!(!is(&engine, &Filter::Goaded, other));
    assert_eq!(
        (power(&engine, bear), power(&engine, other)),
        (Some(5), Some(2))
    );
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == them()),
    );
    assert_eq!(power(&engine, bear), Some(5), "goaded on its own turn");
    engine
        .apply(
            them(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(bear, baylee_core::ids::Defender::Player(me()))],
            },
        )
        .expect("it has to attack");
    to_main(&mut engine, me());
    assert!(!is(&engine, &Filter::Goaded, bear));
    assert_eq!(power(&engine, bear), Some(2));
}

/// CR 603.10a: "whenever a goaded creature dies" asks the creature as it
/// last was on the battlefield, whichever way it was goaded.
#[test]
fn a_goaded_creature_that_dies_was_goaded() {
    for (seed, by_static) in [(741, false), (742, true)] {
        let mark = if by_static { MARK } else { BANNER };
        let mut engine = board(
            seed,
            [
                Seat::with(&[TAUNT, SLAYER, WAKE, mark]),
                Seat::with(&[BEAR, TURNER]),
            ],
        );
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        let other = the(&engine, ZoneLocation::Battlefield, TURNER);
        let before = life(&engine, me());
        dies(&mut engine, other);
        assert_eq!(life(&engine, me()), before, "nothing had goaded that one");
        if !by_static {
            goad(&mut engine, bear);
        }
        assert!(is(&engine, &Filter::Goaded, bear));
        dies(&mut engine, bear);
        assert_eq!(
            life(&engine, me()),
            before + 1,
            "goaded by a static: {by_static}"
        );
    }
}

/// CR 603.10a for a blocker: "whenever a blocking creature dies" sees the
/// one that was blocking and no other. `COMPAT(rules_revision 6)`: below it
/// the dead creature was no longer known to have been blocking.
#[test]
fn a_blocking_creature_that_dies_was_blocking() {
    for (seed, revision, blocks, gained) in
        [(752, 6, true, 1), (753, 6, false, 0), (754, 5, true, 0)]
    {
        let mut engine = board(
            seed,
            [Seat::with(&[SLAYER, VIGIL, BEAR]), Seat::with(&[TURNER])],
        );
        engine.state.rules_revision = revision;
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        let blocker = the(&engine, ZoneLocation::Battlefield, TURNER);
        let before = life(&engine, me());
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(bear, baylee_core::ids::Defender::Player(them()))],
                },
            )
            .expect("it may attack");
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
        });
        engine
            .apply(
                them(),
                PlayerAction::DeclareBlockers {
                    blockers: if blocks {
                        vec![(blocker, bear)]
                    } else {
                        vec![]
                    },
                },
            )
            .expect("it may block");
        settle(&mut engine, me());
        dies(&mut engine, blocker);
        assert_eq!(
            life(&engine, me()),
            before + gained,
            "revision {revision}, blocks: {blocks}"
        );
    }
}

/// CR 400.7: the creature that comes back is another object.
#[test]
fn a_creature_that_came_back_is_not_goaded() {
    let mut engine = board(743, [Seat::with(&[TAUNT]), Seat::with(&[BEAR])]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    goad(&mut engine, bear);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for zone in [ZoneLocation::Exile(them()), ZoneLocation::Battlefield] {
        state
            .move_object(bear, zone, ZonePosition::Top, Cause::DevCommand)
            .expect("the blink");
    }
    assert!(!is(&engine, &Filter::Goaded, bear));
}

/// CR 702.112b: the designation stays with the permanent and with nothing
/// it becomes later.
#[test]
fn a_renowned_creature_is_one_while_it_stays() {
    let mut engine = board(744, [Seat::with(&[BEAR]), Seat::default()]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    assert!(!is(&engine, &Filter::Renowned, bear));
    let state = engine.dev_state_mut(me()).expect("dev commands");
    let object = state.object_mut(bear).expect("the bear");
    object.riders.push(crate::object::Rider::Renowned);
    assert!(is(&engine, &Filter::Renowned, bear));
    let object = engine
        .dev_state_mut(me())
        .and_then(|state| state.object_mut(bear))
        .expect("the bear");
    object.status.insert(crate::object::Status::PHASED_OUT);
    assert!(
        !is(&engine, &Filter::Renowned, bear),
        "phased out (CR 702.26b)"
    );
}

/// CR 702.62b: in exile, with suspend, with a time counter. Each of the
/// three is asked for.
#[test]
fn a_suspended_card_has_suspend_and_a_time_counter_in_exile() {
    let mut engine = board(
        745,
        [
            Seat::with(&[SLEEPER]).holding(&[SLEEPER, BEAR]),
            Seat::default(),
        ],
    );
    let there = the(&engine, ZoneLocation::Battlefield, SLEEPER);
    let sleeper = the(&engine, ZoneLocation::Hand(me()), SLEEPER);
    let bear = the(&engine, ZoneLocation::Hand(me()), BEAR);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for id in [sleeper, bear] {
        state
            .move_object(
                id,
                ZoneLocation::Exile(me()),
                ZonePosition::Top,
                Cause::Effect,
            )
            .expect("exiled");
    }
    assert!(!is(&engine, &Filter::Suspended, sleeper), "no time counter");
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for id in [there, sleeper, bear] {
        let object = state.object_mut(id).expect("the card");
        object.counters.add(CounterKind::Time, 1);
    }
    assert!(is(&engine, &Filter::Suspended, sleeper));
    assert!(!is(&engine, &Filter::Suspended, bear), "no suspend");
    assert!(!is(&engine, &Filter::Suspended, there), "not in exile");
    let object = engine
        .dev_state_mut(me())
        .and_then(|state| state.object_mut(bear))
        .expect("the bear");
    object.riders.push(crate::object::Rider::Suspend);
    assert!(is(&engine, &Filter::Suspended, bear), "it gained suspend");
}

/// CR 701.27g: the back face is up. The front face, a card that has one
/// face, and a face-down permanent are none of it.
#[test]
fn a_transformed_permanent_shows_its_back_face() {
    let mut engine = board(746, [Seat::with(&[TURNER, BEAR]), Seat::default()]);
    let turner_id = the(&engine, ZoneLocation::Battlefield, TURNER);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    assert!(!is(&engine, &Filter::Transformed, turner_id));
    let def = turner();
    let state = engine.dev_state_mut(me()).expect("dev commands");
    assert!(state.turn_over(turner_id, def, 1));
    assert!(is(&engine, &Filter::Transformed, turner_id));
    assert!(!is(&engine, &Filter::Transformed, bear));
    // A copy effect does not turn a card over: only what represents the
    // permanent counts.
    let state = engine.dev_state_mut(me()).expect("dev commands");
    state.object_mut(bear).expect("the bear").face_index = 1;
    assert!(!is(&engine, &Filter::Transformed, bear));
}

/// CR 202.3: zero is even, a card in hand has X at zero and the spell on the
/// stack at what was chosen (CR 202.3e).
#[test]
fn an_even_mana_value_counts_zero_and_the_chosen_x() {
    let mut engine = board(
        747,
        [
            Seat::with(&[TAUNT, BEAR]).holding(&[X_SPELL]),
            Seat::default(),
        ],
    );
    let taunt = the(&engine, ZoneLocation::Battlefield, TAUNT);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let spell = the(&engine, ZoneLocation::Hand(me()), X_SPELL);
    assert!(
        is(&engine, &Filter::ManaValueParity { odd: false }, taunt),
        "zero"
    );
    assert!(
        !is(&engine, &Filter::ManaValueParity { odd: false }, bear),
        "three"
    );
    assert!(
        !is(&engine, &Filter::ManaValueParity { odd: false }, spell),
        "one in the hand"
    );
    let state = engine.dev_state_mut(me()).expect("dev commands");
    let moved = state
        .move_object(spell, ZoneLocation::Stack, ZonePosition::Top, Cause::Spell)
        .expect("on the stack");
    state.object_mut(moved).expect("the spell").x_value = 3;
    state.invalidate_projections();
    state.refresh_characteristics();
    assert!(
        is(&engine, &Filter::ManaValueParity { odd: false }, moved),
        "X is three"
    );
}

/// CR 702.179f: no speed is zero, and it is your own.
#[test]
fn your_speed_is_a_number_and_zero_without_one() {
    let mut engine = board(748, [Seat::with(&[BEAR]), Seat::default()]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let speed =
        |engine: &Bench| crate::eval::amount(&Amount::YourSpeed, engine.state(), me(), bear, None);
    assert_eq!(speed(&engine), 0);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    state.players[1].speed = 4;
    state.players[0].speed = 3;
    assert_eq!(speed(&engine), 3);
}

/// "If an opponent has more life than you" is about the one with the most,
/// and only about one still in the game.
#[test]
fn the_highest_life_total_is_a_live_opponents() {
    let mut engine = board(749, [Seat::with(&[BEAR]), Seat::default(), Seat::default()]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let condition = Condition::LifeTotalCompare {
        left: LifeTotalOperand::HighestOpponent,
        op: AmountCmp::GreaterThan,
        right: LifeTotalOperand::You,
    };
    let holds =
        |engine: &Bench| crate::eval::condition_holds(engine.state(), me(), bear, condition);
    let set = |engine: &mut Bench, totals: [i32; 3]| {
        let state = engine.dev_state_mut(me()).expect("dev commands");
        for (player, total) in state.players.iter_mut().zip(totals) {
            player.life = total;
        }
    };
    set(&mut engine, [10, 5, 12]);
    assert!(holds(&engine), "one of the two is enough");
    set(&mut engine, [12, 5, 12]);
    assert!(!holds(&engine), "as much is not more");
    set(&mut engine, [10, 5, 12]);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    state.players[2].loss = Some(crate::event::LossReason::Conceded);
    assert!(!holds(&engine), "that opponent has left the game");
}

/// CR 702.18a: shroud stops every spell and ability, your own included, and
/// what ignores hexproof does not lift it.
#[test]
fn a_player_with_shroud_is_nobodys_target() {
    let options = |engine: &Bench, chooser: PlayerId| {
        crate::eval::target_player_options(engine.state(), &TargetSpec::AnyPlayer, chooser)
    };
    let bare = board(750, [Seat::with(&[PINGER]), Seat::default()]);
    assert_eq!(options(&bare, me()), vec![me(), them()]);
    let mut engine = board(751, [Seat::with(&[MASK, PINGER]), Seat::with(&[PIERCER])]);
    assert_eq!(options(&engine, me()), vec![them()]);
    assert_eq!(options(&engine, them()), vec![them()]);
    let pinger = the(&engine, ZoneLocation::Battlefield, PINGER);
    activate(&mut engine, me(), pinger, 0);
    assert!(
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![me()],
                },
            )
            .is_err(),
        "your own ability can't target you either"
    );
}

/// "Each opponent sacrifices a creature. Each opponent who can't discards a
/// card": both creatures leave together, and only then does the third seat,
/// which had none, discard (CR 101.4).
#[test]
fn opponents_sacrifice_together_and_the_one_who_cannot_discards() {
    let third = PlayerId::new(2);
    let fourth = PlayerId::new(3);
    let mut engine = board(
        755,
        [
            Seat::with(&[BREAKER, BEAR]),
            Seat::with(&[BEAR, TURNER]),
            Seat::with(&[]).holding(&[BEAR, BEAR]),
            Seat::with(&[BEAR, TURNER]),
        ],
    );
    let hands = |engine: &Bench| {
        [me(), them(), third, fourth]
            .map(|seat| engine.state().zones.list(ZoneLocation::Hand(seat)).len())
    };
    let bears = |engine: &Bench| objects(engine, ZoneLocation::Battlefield, BEAR).len();
    let before = hands(&engine);
    let breaker = the(&engine, ZoneLocation::Battlefield, BREAKER);
    activate(&mut engine, me(), breaker, 0);
    for seat in [them(), fourth] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert_eq!(bears(&engine), 3, "nothing left before everybody chose");
        let Pending::ChooseCards {
            player, options, ..
        } = engine.pending().clone()
        else {
            unreachable!("walked to it");
        };
        assert_eq!((player, options.len()), (seat, 2));
        let bear = options
            .into_iter()
            .find(|id| objects(&engine, ZoneLocation::Battlefield, BEAR).contains(id))
            .expect("their bear");
        engine
            .apply(
                seat,
                PlayerAction::ChooseObjects {
                    objects: vec![bear],
                },
            )
            .expect("their own creature");
    }
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("the third seat discards: {:?}", engine.pending());
    };
    assert_eq!((player, bears(&engine)), (third, 1), "mine is left");
    engine
        .apply(
            third,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .expect("a card of that hand");
    settle(&mut engine, me());
    assert_eq!(
        hands(&engine),
        [before[0], before[1], before[2] - 1, before[3]]
    );
}
