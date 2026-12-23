//! A loyalty cost of "−X" (CR 606.4, 107.3a): X is announced before the
//! targets, at most the loyalty there is, and the ability reads it.

use super::*;
use crate::choice::NumberPrompt;
use baylee_cards_dsl::{Modifier, static_ability};

const ANY_BODY: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static VALUE_X: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcExactlyX]);
const OF_VALUE_X: TargetSpec = TargetSpec::CardInGraveyard(&VALUE_X, PlayerRel::You);
static WALKER: &[AbilityDef] = &[
    loyalty!(1, &[Effect::gain_life(1)]),
    loyalty!(
        AbilityDef::LOYALTY_MINUS_X,
        &[Effect::GainLife { amount: Amount::X }],
        targets = Some(TargetReq::one(ANY_BODY))
    ),
    loyalty!(
        AbilityDef::LOYALTY_MINUS_X,
        RETURN,
        targets = Some(
            TargetReq::up_to(MINE, 3).with_total_at_most(TargetMeasure::ManaValue, &Amount::X)
        )
    ),
    loyalty!(
        AbilityDef::LOYALTY_MINUS_X,
        &[Effect::GraveyardToBattlefield {
            target: OF_VALUE_X,
            owner_control: false,
            counters: None,
        }],
        targets = Some(TargetReq::one(OF_VALUE_X))
    ),
    loyalty!(
        AbilityDef::LOYALTY_MINUS_X,
        &[Effect::TapTarget],
        targets = Some(TargetReq::x_targets(ANY_BODY))
    ),
];

fn walker(loyalty: u16) -> &'static CardDef {
    let mut walker = face("Weighing Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(loyalty);
    card(SPELL, walker, KeywordSet::EMPTY, WALKER)
}

#[track_caller]
fn asked_for_x(engine: &Bench) -> (u32, u32) {
    let Pending::ChooseNumber {
        player,
        min,
        max,
        reason: NumberPrompt::X,
    } = engine.pending()
    else {
        panic!("X comes first, got {:?}", engine.pending())
    };
    assert_eq!(*player, me());
    (*min, *max)
}

fn loyalty_on(engine: &Bench, id: ObjectId) -> u16 {
    engine
        .state()
        .object(id)
        .expect("still an object")
        .counters
        .get(CounterKind::Loyalty)
}

/// The walker with `loyalty` in play beside my creatures `graveyard` in the
/// graveyard, against one body; its ability `index` has been started.
fn started(loyalty: u16, graveyard: &[u32], index: u32) -> (Bench, ObjectId) {
    let (mut engine, _) = game(walker(loyalty), true, graveyard, &[BODY]);
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    assert_eq!(loyalty_on(&engine, source), loyalty);
    activate(&mut engine, me(), source, index);
    (engine, source)
}

/// X comes before the target (CR 601.2b, 601.2c), the loyalty is paid once
/// the target is known, and "X" is what was announced. The walker's last
/// loyalty may be spent: the ability resolves without it (CR 113.7a).
#[test]
fn a_loyalty_cost_of_minus_x_takes_what_is_announced() {
    for x in [0, 3, 4] {
        let (mut engine, source) = started(4, &[], 1);
        let before = life(&engine, me());
        assert_eq!(asked_for_x(&engine), (0, 4));
        announce_x(&mut engine, x);
        assert_eq!(loyalty_on(&engine, source), 4, "nothing is paid yet");
        let body = the(&engine, ZoneLocation::Battlefield, BODY);
        choose(&mut engine, &[body]);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()) - before, x.cast_signed());
        if x == 4 {
            assert_eq!(zone_of(&engine, source), Zone::Graveyard);
        } else {
            assert_eq!(loyalty_on(&engine, source), 4 - x as u16);
            let Pending::Priority { legal, .. } = engine.pending() else {
                panic!("my main phase again, got {:?}", engine.pending())
            };
            assert!(
                !legal.abilities.iter().any(|(id, _)| *id == source),
                "one loyalty ability a turn (CR 606.3), X = 0 included"
            );
        }
    }
}

/// More than the loyalty there is cannot be announced (CR 606.6).
#[test]
fn x_is_no_more_than_the_loyalty_there_is() {
    let (mut engine, source) = started(2, &[], 1);
    assert_eq!(asked_for_x(&engine), (0, 2));
    assert!(engine.apply(me(), PlayerAction::ChooseNumber(3)).is_err());
    announce_x(&mut engine, 2);
    let body = the(&engine, ZoneLocation::Battlefield, BODY);
    choose(&mut engine, &[body]);
    settle(&mut engine, me());
    assert_eq!(zone_of(&engine, source), Zone::Graveyard);
}

/// A target that has to fit X is offered only as far as X was announced, and
/// the ability of the same walker without an X asks nothing.
#[test]
fn the_targets_of_a_loyalty_ability_read_its_x() {
    let (mut engine, source) = started(4, &[BODY + 1, BODY + 2, BODY + 3], 2);
    announce_x(&mut engine, 2);
    let mine = |n: u32| the(&engine, ZoneLocation::Graveyard(me()), BODY + n);
    let (one, two) = (mine(1), mine(2));
    let mut seen = offered(&engine);
    seen.sort_unstable();
    let mut wanted = vec![one, two];
    wanted.sort_unstable();
    assert_eq!(seen, wanted);
    choose(&mut engine, &[two]);
    settle(&mut engine, me());
    assert_eq!(zone_of(&engine, two), Zone::Battlefield);
    assert_eq!(loyalty_on(&engine, source), 2);

    let (mut engine, source) = started(4, &[], 0);
    settle(&mut engine, me());
    assert_eq!(loyalty_on(&engine, source), 5);
}

/// "Target creature card with mana value X": what fits is measured with the X
/// just announced, and measured so again as the ability resolves.
#[test]
fn a_target_with_mana_value_x_fits_the_announced_x() {
    let (mut engine, source) = started(4, &[BODY + 1, BODY + 2, BODY + 3], 3);
    announce_x(&mut engine, 2);
    let two = the(&engine, ZoneLocation::Graveyard(me()), BODY + 2);
    let Pending::ChooseTargets { options, .. } = engine.pending() else {
        panic!("expected a target, got {:?}", engine.pending())
    };
    assert_eq!(options, &[two]);
    choose(&mut engine, &[two]);
    settle(&mut engine, me());
    assert_eq!(zone_of(&engine, two), Zone::Battlefield);
    assert_eq!(loyalty_on(&engine, source), 2);
}

/// "−X: Tap X target creatures": exactly X of them, and no greater X than
/// there are targets for (CR 601.2c). For X = 0 there is nothing to choose.
#[test]
fn as_many_targets_as_the_announced_x() {
    let start = || {
        let (mut engine, _) = game(walker(5), true, &[], &[BODY, BODY + 1, BODY + 2]);
        let source = the(&engine, ZoneLocation::Battlefield, SPELL);
        activate(&mut engine, me(), source, 4);
        assert_eq!(asked_for_x(&engine), (0, 3), "three creatures there are");
        (engine, source)
    };
    let (mut engine, source) = start();
    announce_x(&mut engine, 2);
    let Pending::ChooseTargets {
        min, max, options, ..
    } = engine.pending()
    else {
        panic!("expected targets, got {:?}", engine.pending())
    };
    assert_eq!((*min, *max, options.len()), (2, 2, 3));
    let chosen = [options[0], options[2]];
    let left = options[1];
    choose(&mut engine, &chosen);
    settle(&mut engine, me());
    let tapped = |id: ObjectId| {
        engine
            .state()
            .object(id)
            .is_some_and(|o| o.status.contains(Status::TAPPED))
    };
    assert!(chosen.iter().all(|&id| tapped(id)) && !tapped(left));
    assert_eq!(loyalty_on(&engine, source), 3);

    let (mut engine, source) = start();
    announce_x(&mut engine, 0);
    settle(&mut engine, me());
    assert_eq!(loyalty_on(&engine, source), 5);
}

/// "Counter target loyalty ability of a planeswalker": not any other ability
/// that planeswalker has (CR 606.2).
#[test]
fn only_a_loyalty_ability_is_a_loyalty_ability() {
    const DENIAL: u32 = 99_870;
    static BOTH: &[AbilityDef] = &[
        loyalty!(1, &[Effect::gain_life(1)]),
        free(&[Effect::gain_life(5)], None),
    ];
    static DENY: &[AbilityDef] = &[spell!(
        &[Effect::CounterTargetAbility],
        targets = Some(TargetReq::one(TargetSpec::AbilityOnStack(&Filter::And(&[
            Filter::LoyaltyAbility,
            Filter::ActivatedAbilityFrom(&Filter::PLANESWALKER),
        ]))))
    )];
    let mut walker = face("Weighing Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(3);
    let mut engine = bench(
        7741,
        vec![
            card(SPELL, walker, KeywordSet::EMPTY, BOTH),
            card(
                DENIAL,
                face("Denial", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                DENY,
            ),
        ],
        [Seat::with(&[SPELL]).holding(&[DENIAL]), Seat::default()],
    );
    to_main(&mut engine, me());
    let before = life(&engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    activate(&mut engine, me(), source, 0);
    let loyalty = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("the loyalty ability");
    activate(&mut engine, me(), source, 1);
    let denial = the(&engine, ZoneLocation::Hand(me()), DENIAL);
    engine
        .apply(me(), PlayerAction::CastSpell { card: denial })
        .expect("one ability to counter");
    let Pending::ChooseTargets { options, .. } = engine.pending() else {
        panic!("expected the ability, got {:?}", engine.pending())
    };
    assert_eq!(options, &[loyalty]);
    choose(&mut engine, &[loyalty]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 5, "the other one resolved");
}

/// A loyalty ability another permanent gave the planeswalker is one as well,
/// also once that permanent is gone (CR 606.2, CR 113.7a); an activated
/// ability it gave is not.
#[test]
fn a_gained_loyalty_ability_is_a_loyalty_ability() {
    const DENIAL: u32 = 99_870;
    const TALENT: u32 = 99_871;
    static PLUS: AbilityDef = loyalty!(1, &[Effect::gain_life(3)]);
    static PLAIN: AbilityDef = free(&[Effect::gain_life(5)], None);
    static GIVES: &[AbilityDef] = &[
        static_ability!(
            Filter::PLANESWALKER,
            Modifier::GrantActivatedDefinition(&PLUS)
        ),
        static_ability!(
            Filter::PLANESWALKER,
            Modifier::GrantActivatedDefinition(&PLAIN)
        ),
    ];
    static DENY: &[AbilityDef] = &[spell!(
        &[Effect::CounterTargetAbility],
        targets = Some(TargetReq::one(TargetSpec::AbilityOnStack(&Filter::And(&[
            Filter::LoyaltyAbility,
            Filter::ActivatedAbilityFrom(&Filter::PLANESWALKER),
        ]))))
    )];
    for talent_leaves in [false, true] {
        let mut walker = face("Blank Walker", "{0}", TypeSet::PLANESWALKER);
        walker.loyalty = Some(3);
        let mut engine = bench(
            7742,
            vec![
                card(SPELL, walker, KeywordSet::EMPTY, &[]),
                card(
                    TALENT,
                    face("Talent", "{0}", TypeSet::ENCHANTMENT),
                    KeywordSet::EMPTY,
                    GIVES,
                ),
                card(
                    DENIAL,
                    face("Denial", "{0}", TypeSet::INSTANT),
                    KeywordSet::EMPTY,
                    DENY,
                ),
            ],
            [
                Seat::with(&[SPELL, TALENT]).holding(&[DENIAL]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let before = life(&engine, me());
        let source = the(&engine, ZoneLocation::Battlefield, SPELL);
        let gained: Vec<u32> = engine
            .compute_legal(me())
            .abilities
            .iter()
            .filter(|(id, _)| *id == source)
            .map(|(_, index)| *index)
            .collect();
        assert_eq!(gained.len(), 2, "one of each kind");
        activate(&mut engine, me(), source, gained[0]);
        let loyalty = *engine
            .state()
            .zones
            .list(ZoneLocation::Stack)
            .last()
            .expect("the loyalty ability");
        activate(&mut engine, me(), source, gained[1]);
        if talent_leaves {
            let talent = the(&engine, ZoneLocation::Battlefield, TALENT);
            engine
                .state
                .move_object(
                    talent,
                    ZoneLocation::Graveyard(me()),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .expect("the talent leaves");
            engine.state.refresh_characteristics();
        }
        let denial = the(&engine, ZoneLocation::Hand(me()), DENIAL);
        engine
            .apply(me(), PlayerAction::CastSpell { card: denial })
            .expect("one ability to counter");
        let Pending::ChooseTargets { options, .. } = engine.pending() else {
            panic!("expected the ability, got {:?}", engine.pending())
        };
        assert_eq!(options, &[loyalty], "the talent left: {talent_leaves}");
        choose(&mut engine, &[loyalty]);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + 5, "the other one resolved");
    }
}

static THEIR_CREATURES: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledBy(PlayerRel::TargetPlayerOrController),
]);
const PLAYER_OR_WALKER: TargetSpec = TargetSpec::PlayerOrObject(&Filter::PLANESWALKER);
/// "−8: This planeswalker deals 10 damage to target player or planeswalker and
/// each creature that player or that planeswalker's controller controls", an
/// ability that counts how often the source deals damage, and a shield.
static BURNING: &[AbilityDef] = &[
    loyalty!(
        -8,
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(10),
                target: PLAYER_OR_WALKER,
            },
            Effect::DealDamageEach {
                amount: Amount::Fixed(10),
                filter: &THEIR_CREATURES,
            },
        ],
        targets = Some(TargetReq::one(PLAYER_OR_WALKER))
    ),
    triggered!(Trigger::DealsDamage(&Filter::This), &[Effect::gain_life(1)]),
    free(
        &[Effect::PreventNextDamage {
            target: ANY_BODY,
            amount: Amount::Fixed(2),
        }],
        Some(TargetReq::one(ANY_BODY)),
    ),
];
/// Below rules revision 6 what is dealt damage are three events, now it is
/// one (CR 120.4).
const EVENTS: [(u16, i32); 2] = [(5, 3), (baylee_core::preset::RULES_REVISION, 1)];

/// My main phase with the burning planeswalker (loyalty 9) and a body of mine,
/// against two bodies and a planeswalker of loyalty 12.
fn burning(revision: u16) -> (Bench, ObjectId) {
    let walker = |index, name, loyalty, abilities| {
        let mut walker = face(name, "{0}", TypeSet::PLANESWALKER);
        walker.loyalty = Some(loyalty);
        card(index, walker, KeywordSet::EMPTY, abilities)
    };
    let mut cards = bodies();
    cards.push(walker(SPELL, "Burning Walker", 9, BURNING));
    cards.push(walker(HELPER, "Burnt Walker", 12, &[]));
    let mut engine = bench_at(
        revision,
        7743,
        cards,
        [
            Seat::with(&[SPELL, GIANT]),
            Seat::with(&[HELPER, GIANT, GIANT]),
        ],
    );
    to_main(&mut engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    (engine, source)
}

fn aim(engine: &mut Bench, objects: &[ObjectId], players: &[PlayerId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: players.to_vec(),
            },
        )
        .expect("a target it offered");
    settle(engine, me());
}

/// Whatever watches the source deal damage sees the player and their creatures
/// dealt damage once.
#[test]
fn a_player_and_their_creatures_are_dealt_damage_at_once() {
    for (revision, events) in EVENTS {
        let (mut engine, source) = burning(revision);
        let before = life(&engine, me());
        activate(&mut engine, me(), source, 0);
        aim(&mut engine, &[], &[them()]);
        assert_eq!(life(&engine, them()), 10);
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, GIANT).len(),
            1,
            "only mine is left"
        );
        let other = the(&engine, ZoneLocation::Battlefield, HELPER);
        assert_eq!(loyalty_on(&engine, other), 12, "it was not the target");
        assert_eq!(life(&engine, me()), before + events, "revision {revision}");
    }
}

/// Aimed at a planeswalker, it is that planeswalker and the creatures of its
/// controller, not the player; a shield on one of the creatures takes its
/// share from that one alone (CR 615.7), and it is still one event.
#[test]
fn a_planeswalker_and_its_controllers_creatures_are_dealt_damage_at_once() {
    for (revision, events) in EVENTS {
        let (mut engine, source) = burning(revision);
        let before = (life(&engine, me()), life(&engine, them()));
        let theirs: Vec<ObjectId> = objects(&engine, ZoneLocation::Battlefield, GIANT)
            .into_iter()
            .filter(|id| engine.state().object(*id).unwrap().controller == them())
            .collect();
        activate(&mut engine, me(), source, 2);
        aim(&mut engine, &theirs[..1], &[]);
        activate(&mut engine, me(), source, 0);
        let target = the(&engine, ZoneLocation::Battlefield, HELPER);
        aim(&mut engine, &[target], &[]);
        assert_eq!(loyalty_on(&engine, target), 2, "12 less 10");
        assert_eq!(zone_of(&engine, theirs[0]), Zone::Battlefield);
        let marked = engine.state().object(theirs[0]).unwrap().damage;
        assert_eq!(marked, 8, "10 less the 2 prevented");
        assert_eq!(zone_of(&engine, theirs[1]), Zone::Graveyard, "no shield");
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, GIANT).len(),
            2,
            "mine and the one with the shield"
        );
        assert_eq!(life(&engine, them()), before.1, "the player is spared");
        assert_eq!(
            life(&engine, me()),
            before.0 + events,
            "revision {revision}"
        );
    }
}
