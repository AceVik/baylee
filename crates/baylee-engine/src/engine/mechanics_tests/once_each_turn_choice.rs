//! "Whenever …, you may …. Do this only once each turn."
//! (`Effect::MayDoOnceEachTurn`): declining spends nothing, doing it spends
//! the turn's go and keeps the ability from triggering again (CR 603.2h), and
//! the go belongs to the permanent as it is now and to who controls it.

use super::*;
use baylee_cards_dsl::{
    Amount, CopyMod, Cost, CounterKind, Duration, Filter, PlayerRel, TargetSpec, Trigger,
    mana_ability, spell, triggered,
};
use baylee_core::mana::ManaColor;

/// "Whenever you gain life, you may put that many +1/+1 counters on each
/// creature you control. Do this only once each turn."
const PARAGON: u32 = 9710;
/// "Whenever you cast an instant spell, you may copy that spell. Do this
/// only once each turn."
const MIRROR: u32 = 9711;
/// The mirror whose copy is altered: "…, except the copy isn't legendary."
const BENT_MIRROR: u32 = 9717;
/// "Whenever you cast a noncreature spell, you may return target creature
/// card with mana value equal to that spell's mana value from your
/// graveyard to your hand. Do this only once each turn."
const ARCHIVE: u32 = 9718;
/// "Whenever you cast an artifact spell, you may copy that spell, except
/// the copy isn't legendary. Do this only once each turn."
const FORGE: u32 = 9719;
/// "{T}: Add {C}."
const ROCK: u32 = 9722;
/// A legendary artifact for {1}.
const RELIC: u32 = 9720;
/// A creature for {2}.
const BEAR: u32 = 9721;
/// A vanilla 1/1.
const CUB: u32 = 9712;
/// "{0} instant: You gain 3 life."
const TONIC: u32 = 9713;
/// "{0} instant: Counter target spell."
const DENY: u32 = 9714;
/// "{0}: Exile target enchantment, then return it."
const BLINKER: u32 = 9715;
/// "Whenever you gain life, you may put a +1/+1 counter on target creature.
/// Do this only once each turn."
const MENTOR: u32 = 9716;
/// "{0}: Counter target ability."
const STIFLER: u32 = 9723;
/// "{0}: Gain control of target enchantment."
const THIEF: u32 = 9724;

static PARAGON_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::GainsLife(PlayerRel::You),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::AddCounterFilter {
            filter: &Filter::YOUR_CREATURE,
            kind: CounterKind::P1P1,
            amount: Amount::EventAmount,
        }],
    }]
)];
static MIRROR_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::And(&[Filter::INSTANT, Filter::ControlledByYou])),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::CopyEventSpellOrAbility],
    }]
)];
static BENT_MIRROR_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::And(&[Filter::INSTANT, Filter::ControlledByYou])),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::CopySpellOrAbility {
            target: TargetSpec::EventObject,
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::RemoveSupertype(
                baylee_core::types::SupertypeSet::LEGENDARY
            )],
            may_choose_new_targets: false,
        }],
    }]
)];
static SAME_VALUE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CmcEqualsAmount(&Amount::EventManaValue),
]);
static ARCHIVE_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::And(&[
        Filter::NONCREATURE,
        Filter::ControlledByYou
    ])),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::GraveyardToHand {
            target: TargetSpec::CardInGraveyard(&SAME_VALUE, PlayerRel::You),
        }],
    }],
    targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
        &SAME_VALUE,
        PlayerRel::You
    )))
)];
static FORGE_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::YOUR_ARTIFACT),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::CopySpellOrAbility {
            target: TargetSpec::EventObject,
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::RemoveSupertype(
                baylee_core::types::SupertypeSet::LEGENDARY,
            )],
            may_choose_new_targets: false,
        }],
    }]
)];
static ROCK_ABILITIES: &[AbilityDef] = &[mana_ability!(
    Cost::TAP,
    &[Effect::mana(ManaColor::Colorless, 1)]
)];
static MENTOR_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::GainsLife(PlayerRel::You),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static TONIC_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::gain_life(3)])];
static DENY_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::CounterTargetSpell],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];
static BLINKER_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::blink_to_owner(TargetSpec::Object(
        &Filter::ENCHANTMENT,
    ))],
    Some(TargetReq::one(TargetSpec::Object(&Filter::ENCHANTMENT))),
)];

static STIFLER_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::CounterTargetAbility],
    Some(TargetReq::one(TargetSpec::AbilityOnStack(&Filter::Any))),
)];
static THIEF_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::GainControlEx {
        target: TargetSpec::Object(&Filter::ENCHANTMENT),
        to: PlayerRel::You,
        duration: Duration::Permanent,
        untap: false,
        haste_until_eot: false,
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::ENCHANTMENT))),
)];

fn board(mine: &[u32], hand: &[u32], theirs: &[u32]) -> Bench {
    board_at(
        baylee_core::preset::RULES_REVISION,
        [
            Seat::with(mine).holding(hand),
            Seat::default().holding(theirs),
        ],
    )
}

fn board_at(revision: u16, seats: [Seat; 2]) -> Bench {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{2}", TypeSet::ENCHANTMENT);
    let instant = |name| face(name, "{0}", TypeSet::INSTANT);
    let mut engine = bench_at(
        revision,
        3510,
        vec![
            of(PARAGON, enchantment("Paragon"), PARAGON_ABILITIES),
            of(MIRROR, enchantment("Mirror"), MIRROR_ABILITIES),
            of(
                BENT_MIRROR,
                enchantment("Bent Mirror"),
                BENT_MIRROR_ABILITIES,
            ),
            of(ARCHIVE, enchantment("Archive"), ARCHIVE_ABILITIES),
            of(FORGE, enchantment("Forge"), FORGE_ABILITIES),
            of(
                RELIC,
                FaceDef {
                    supertypes: baylee_core::types::SupertypeSet::LEGENDARY,
                    ..face("Relic", "{1}", TypeSet::ARTIFACT)
                },
                &[],
            ),
            of(BEAR, creature_face("Bear", "{2}", 2, 2), &[]),
            of(ROCK, face("Rock", "{2}", TypeSet::ARTIFACT), ROCK_ABILITIES),
            of(MENTOR, enchantment("Mentor"), MENTOR_ABILITIES),
            of(CUB, creature_face("Cub", "{1}", 1, 1), &[]),
            of(TONIC, instant("Tonic"), TONIC_ABILITIES),
            of(DENY, instant("Deny"), DENY_ABILITIES),
            of(
                BLINKER,
                face("Blinker", "{2}", TypeSet::ARTIFACT),
                BLINKER_ABILITIES,
            ),
            of(
                STIFLER,
                face("Stifler", "{2}", TypeSet::ARTIFACT),
                STIFLER_ABILITIES,
            ),
            of(
                THIEF,
                face("Thief", "{2}", TypeSet::ARTIFACT),
                THIEF_ABILITIES,
            ),
        ],
        seats,
    );
    to_main(&mut engine, me());
    engine
}

/// Casts one Tonic from my hand.
fn cast_tonic(engine: &mut Bench) -> ObjectId {
    cast_tonic_for(engine, me())
}

/// Casts one Tonic from the hand of `seat`, who holds priority.
fn cast_tonic_for(engine: &mut Bench, seat: PlayerId) -> ObjectId {
    let tonic = objects(engine, ZoneLocation::Hand(seat), TONIC)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card: tonic })
        .unwrap();
    tonic
}

/// Lets the stack resolve, answering every "you may" with `answer`, and
/// returns how often I was asked.
fn resolve(engine: &mut Bench, answer: bool) -> usize {
    resolve_for(engine, me(), answer)
}

/// [`resolve`] where `seat` is the one asked.
fn resolve_for(engine: &mut Bench, seat: PlayerId, answer: bool) -> usize {
    let mut asked = 0;
    loop {
        walk_until(engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
                || (e.state().zones.stack_is_empty()
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == me()))
        });
        let Pending::YesNo { player, .. } = engine.pending().clone() else {
            return asked;
        };
        assert_eq!(player, seat, "its controller is asked");
        asked += 1;
        engine.apply(player, PlayerAction::YesNo(answer)).unwrap();
    }
}

fn counters(engine: &Bench) -> u16 {
    let cub = the(engine, ZoneLocation::Battlefield, CUB);
    engine
        .state()
        .object(cub)
        .unwrap()
        .counters
        .get(CounterKind::P1P1)
}

#[test]
fn declining_keeps_the_go_and_doing_it_spends_it_until_the_next_turn() {
    let mut engine = board(&[PARAGON, CUB], &[TONIC; 4], &[]);
    let gain = |engine: &mut Bench, answer| {
        cast_tonic(engine);
        (resolve(engine, answer), counters(engine))
    };
    assert_eq!(gain(&mut engine, false), (1, 0), "asked, declined");
    assert_eq!(gain(&mut engine, true), (1, 3), "asked again, and done");
    assert_eq!(gain(&mut engine, true), (0, 3), "done this turn already");
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(gain(&mut engine, true), (1, 6), "a new turn, a new go");
}

#[test]
fn a_permanent_that_left_and_returned_has_a_go_of_its_own() {
    let mut engine = board(&[PARAGON, CUB, BLINKER], &[TONIC; 2], &[]);
    cast_tonic(&mut engine);
    assert_eq!(resolve(&mut engine, true), 1);
    let blinker = the(&engine, ZoneLocation::Battlefield, BLINKER);
    let paragon = the(&engine, ZoneLocation::Battlefield, PARAGON);
    activate(&mut engine, me(), blinker, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![paragon],
                players: vec![],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    cast_tonic(&mut engine);
    assert_eq!((resolve(&mut engine, true), counters(&engine)), (1, 6));
}

/// The spell is copied as it last existed on the stack, so countering it
/// in response saves nothing (CR 707.10, 608.2h).
#[test]
fn a_spell_countered_in_response_is_still_copied() {
    for (mirror, countered) in [
        (MIRROR, false),
        (MIRROR, true),
        (BENT_MIRROR, false),
        (BENT_MIRROR, true),
    ] {
        let mut engine = board(&[mirror], &[TONIC], &[DENY]);
        let tonic = cast_tonic(&mut engine);
        if countered {
            deny(&mut engine, tonic);
        }
        assert_eq!(resolve(&mut engine, true), 1);
        let copied_only = if countered { 3 } else { 6 };
        assert_eq!(
            life(&engine, me()),
            20 + copied_only,
            "{mirror} {countered}"
        );
    }
}

/// Casts my Relic with the mana of my Rock.
fn cast_relic(engine: &mut Bench) -> ObjectId {
    let rock = the(engine, ZoneLocation::Battlefield, ROCK);
    activate(engine, me(), rock, 0);
    let relic = the(engine, ZoneLocation::Hand(me()), RELIC);
    engine
        .apply(me(), PlayerAction::CastSpell { card: relic })
        .unwrap();
    relic
}

/// The opponent answers the spell on the stack with their Deny.
fn deny(engine: &mut Bench, spell: ObjectId) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    let deny = the(engine, ZoneLocation::Hand(them()), DENY);
    engine
        .apply(them(), PlayerAction::CastSpell { card: deny })
        .unwrap();
    engine
        .apply(
            them(),
            PlayerAction::ChooseTargets {
                objects: vec![spell],
                players: vec![],
            },
        )
        .unwrap();
}

/// A permanent spell's copy becomes a token (CR 707.10f), here one the
/// legend rule leaves beside the original, and alone if that was countered.
#[test]
fn a_permanent_spell_countered_in_response_still_leaves_its_token() {
    for countered in [false, true] {
        let mut engine = board(&[FORGE, ROCK], &[RELIC], &[DENY]);
        let relic = cast_relic(&mut engine);
        if countered {
            deny(&mut engine, relic);
        }
        assert_eq!(resolve(&mut engine, true), 1);
        let state = engine.state();
        let relics: Vec<_> = state
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .filter_map(|id| state.object(*id))
            .filter(|object| state.names.get(object.characteristics().name) == "Relic")
            .map(|object| {
                let legendary = baylee_core::types::SupertypeSet::LEGENDARY;
                (
                    object.id == relic,
                    object.characteristics().supertypes.contains(legendary),
                )
            })
            .collect();
        let token = (false, false);
        let expected: &[_] = if countered {
            &[token]
        } else {
            &[token, (true, true)]
        };
        assert_eq!(relics, expected, "{countered}");
    }
}

/// The spell's mana value is the one it was cast with, so countering it in
/// response neither makes the target illegal nor changes what can be chosen.
#[test]
fn a_target_measured_by_the_spell_outlives_the_spell() {
    for countered in [false, true] {
        let mut engine = board(&[ARCHIVE, ROCK], &[RELIC, CUB, BEAR], &[DENY]);
        let [cub, bear] = [CUB, BEAR].map(|index| {
            let id = the(&engine, ZoneLocation::Hand(me()), index);
            engine
                .state
                .move_object(
                    id,
                    ZoneLocation::Graveyard(me()),
                    crate::zone::ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .unwrap();
            id
        });
        let relic = cast_relic(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let choose = |objects| PlayerAction::ChooseTargets {
            objects,
            players: vec![],
        };
        assert!(engine.apply(me(), choose(vec![bear])).is_err());
        engine.apply(me(), choose(vec![cub])).unwrap();
        if countered {
            deny(&mut engine, relic);
        }
        assert_eq!(resolve(&mut engine, true), 1);
        let hand = objects(&engine, ZoneLocation::Hand(me()), CUB);
        assert_eq!(hand, vec![cub], "{countered}");
    }
}

/// Answers the open question for targets with this one object.
fn aim(engine: &mut Bench, seat: PlayerId, object: ObjectId) {
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![object],
                players: vec![],
            },
        )
        .unwrap();
}

/// Once the action was taken the ability doesn't trigger (CR 603.2h), so
/// nobody is asked for a target in vain. Below rules revision 6 it does.
#[test]
fn a_targeted_ability_whose_action_was_taken_asks_for_no_target() {
    for (revision, again) in [(5, 1), (baylee_core::preset::RULES_REVISION, 0)] {
        let mut engine = board_at(
            revision,
            [
                Seat::with(&[MENTOR, CUB]).holding(&[TONIC; 2]),
                Seat::default(),
            ],
        );
        let mentor = the(&engine, ZoneLocation::Battlefield, MENTOR);
        let cub = the(&engine, ZoneLocation::Battlefield, CUB);
        let mut targets = [0; 2];
        for (chosen, asked) in targets.iter_mut().zip([1, 0]) {
            cast_tonic(&mut engine);
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChooseTargets { .. })
                    || e.state().zones.stack_is_empty()
            });
            if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
                aim(&mut engine, me(), cub);
                *chosen += 1;
            }
            assert_eq!((resolve(&mut engine, true), counters(&engine)), (asked, 1));
        }
        assert_eq!(targets, [1, again], "{revision}");
        assert_eq!(triggered(&engine, mentor), 1 + again, "{revision}");
    }
}

/// Neither a no nor a countered ability is the action taken, so each leaves
/// the next event its trigger.
#[test]
fn a_no_and_a_countered_ability_leave_the_action_to_take() {
    let mut engine = board(&[PARAGON, CUB, STIFLER], &[TONIC; 4], &[]);
    let paragon = the(&engine, ZoneLocation::Battlefield, PARAGON);
    let stifler = the(&engine, ZoneLocation::Battlefield, STIFLER);
    cast_tonic(&mut engine);
    assert_eq!(resolve(&mut engine, false), 1);
    cast_tonic(&mut engine);
    walk_until(&mut engine, |e| triggered(e, paragon) == 2);
    let ability = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .unwrap();
    activate(&mut engine, me(), stifler, 0);
    aim(&mut engine, me(), ability);
    assert_eq!((resolve(&mut engine, true), counters(&engine)), (0, 0));
    cast_tonic(&mut engine);
    assert_eq!((resolve(&mut engine, true), counters(&engine)), (1, 3));
    cast_tonic(&mut engine);
    assert_eq!((resolve(&mut engine, true), counters(&engine)), (0, 3));
    assert_eq!(triggered(&engine, paragon), 3);
}

/// Two that triggered before the action was taken are both on the stack; the
/// first to resolve takes it and the other does nothing.
#[test]
fn an_ability_already_on_the_stack_does_nothing_once_the_action_was_taken() {
    let mut engine = board(&[PARAGON, CUB], &[TONIC; 2], &[]);
    let paragon = the(&engine, ZoneLocation::Battlefield, PARAGON);
    cast_tonic(&mut engine);
    walk_until(&mut engine, |e| triggered(e, paragon) == 1);
    cast_tonic(&mut engine);
    walk_until(&mut engine, |e| triggered(e, paragon) == 2);
    assert_eq!(engine.state().zones.list(ZoneLocation::Stack).len(), 2);
    assert_eq!((resolve(&mut engine, true), counters(&engine)), (1, 3));
}

/// The rule asks about the source's controller: an opponent who takes the
/// permanent has not taken its action. Below rules revision 6 nobody could
/// take it again.
#[test]
fn a_new_controller_has_the_action_to_take() {
    for (revision, theirs) in [(5, 0), (baylee_core::preset::RULES_REVISION, 1)] {
        let mut engine = board_at(
            revision,
            [
                Seat::with(&[PARAGON]).holding(&[TONIC]),
                Seat::with(&[THIEF, CUB]).holding(&[TONIC; 2]),
            ],
        );
        let paragon = the(&engine, ZoneLocation::Battlefield, PARAGON);
        let thief = the(&engine, ZoneLocation::Battlefield, THIEF);
        cast_tonic(&mut engine);
        assert_eq!(resolve(&mut engine, true), 1);
        let turn = engine.state().turn.number;
        let their_priority = |engine: &mut Bench| {
            engine.apply(me(), PlayerAction::PassPriority).unwrap();
        };
        their_priority(&mut engine);
        activate(&mut engine, them(), thief, 0);
        aim(&mut engine, them(), paragon);
        settle(&mut engine, me());
        for asked in [theirs, 0] {
            their_priority(&mut engine);
            cast_tonic_for(&mut engine, them());
            assert_eq!(resolve_for(&mut engine, them(), true), asked, "{revision}");
        }
        assert_eq!(usize::from(counters(&engine)), 3 * theirs, "{revision}");
        assert_eq!(engine.state().turn.number, turn, "one turn throughout");
    }
}
