//! "A creature dealt damage this way", "a player dealt damage this way": what
//! follows is about those the damage was dealt to, not about those it was
//! meant for.

use super::*;
use baylee_cards_dsl::{
    Amount, DelayedDuration, DelayedTriggerWhen, Duration, Filter, Modifier, PlayerRel, TargetSpec,
    Trigger, TriggerRemember, activated,
};

const BELL: u32 = 99_930;
const BEAR: u32 = 99_931;
const OX: u32 = 99_932;

const STRONGER: u32 = 0;
const CANT_BLOCK: u32 = 1;
const NO_LIFE: u32 = 2;
const I_GAIN: u32 = 3;
const THIS_DIES: u32 = 4;
const MINE_DIES: u32 = 5;
const SHIELD: u32 = 6;
const DESTROY: u32 = 7;
const THEY_GAIN: u32 = 8;

const ANY: TargetSpec = TargetSpec::AnyTarget;
const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);

const fn two_to(target: TargetSpec) -> Effect {
    Effect::DealDamage {
        amount: Amount::Fixed(2),
        target,
    }
}
const TWO_TO_EACH: Effect = Effect::DealDamageEach {
    amount: Amount::Fixed(2),
    filter: &Filter::CREATURE,
};
const ONE_LIFE: &[Effect] = &[Effect::gain_life(1)];
const fn when_it_dies(trigger: &'static Trigger) -> Effect {
    Effect::RegisterDelayedTrigger {
        when: DelayedTriggerWhen::OnTrigger {
            trigger,
            watch: TriggerRemember::EventObject,
            duration: DelayedDuration::OneShotThisTurn,
        },
        condition: None,
        targets: None,
        remember: TriggerRemember::None,
        effects: ONE_LIFE,
    }
}

static BELLS: &[AbilityDef] = &[
    // "… any target. If a creature is dealt damage this way, it gets +5/+0."
    activated!(
        Cost::FREE,
        &[Effect::CaptureAffected {
            first: &[two_to(ANY)],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::CREATURE,
                effects: &[Effect::PumpEventObject {
                    power: Amount::Fixed(5),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn,
                }],
            }],
        }],
        target = Some(ANY)
    ),
    // "… each creature. Creatures dealt damage this way can't block."
    activated!(
        Cost::FREE,
        &[Effect::CaptureAffected {
            first: &[TWO_TO_EACH],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::AddTempModifier {
                    target: TargetSpec::EventObject,
                    modifier: Modifier::CantBlock(&Filter::Any),
                    duration: Duration::UntilEndOfTurn,
                }],
            }],
        }]
    ),
    // "If a player is dealt damage this way, they can't gain life for the
    // rest of the game."
    activated!(
        Cost::FREE,
        &[Effect::CaptureAffected {
            first: &[two_to(ANY)],
            then: &[Effect::ForEachPlayer {
                players: PlayerRel::RememberedPlayer,
                effects: &[Effect::continuous(
                    &Filter::Any,
                    Modifier::PlayersCantGainLife(PlayerRel::EventPlayer),
                    Duration::Indefinitely,
                )],
            }],
        }],
        target = Some(ANY)
    ),
    // "If a player is dealt damage this way, you gain 1 life."
    activated!(
        Cost::FREE,
        &[Effect::CaptureAffected {
            first: &[two_to(ANY)],
            then: &[Effect::ForEachPlayer {
                players: PlayerRel::RememberedPlayer,
                effects: &[Effect::gain_life(1)],
            }],
        }],
        target = Some(ANY)
    ),
    // "When a creature dealt damage this way dies this turn, …"
    activated!(
        Cost::FREE,
        &[Effect::CaptureAffected {
            first: &[two_to(ANY)],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::CREATURE,
                effects: &[when_it_dies(&Trigger::Dies(&Filter::This))],
            }],
        }],
        target = Some(ANY)
    ),
    // "Whenever a creature you control dealt damage this way dies this
    // turn, …"
    activated!(
        Cost::FREE,
        &[Effect::CaptureAffected {
            first: &[TWO_TO_EACH],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::CREATURE,
                effects: &[when_it_dies(&Trigger::Dies(&Filter::And(&[
                    Filter::This,
                    Filter::ControlledByYou,
                ])))],
            }],
        }]
    ),
    activated!(
        Cost::FREE,
        &[Effect::PreventNextDamage {
            target: ANY,
            amount: Amount::Fixed(2),
        }],
        target = Some(ANY)
    ),
    activated!(
        Cost::FREE,
        &[Effect::destroy(A_CREATURE)],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[Effect::GainLifeFor {
            amount: Amount::Fixed(3),
            who: PlayerRel::EachPlayer,
        }]
    ),
];

fn board(seed: u64, mine: &[u32], theirs: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(BELL, face("Bell", "{0}", TypeSet::ARTIFACT), none, BELLS),
        card(BEAR, creature_face("Bear", "{1}{G}", 2, 2), none, &[]),
        card(OX, creature_face("Ox", "{1}", 0, 6), none, &[]),
    ];
    let mut engine = bench_now(seed, cards, [Seat::with(mine), Seat::with(theirs)]);
    to_main(&mut engine, me());
    engine
}

enum At {
    Card(u32),
    Player(PlayerId),
}

fn ring(engine: &mut Bench, ability: u32, at: Option<&At>) {
    let bell = the(engine, ZoneLocation::Battlefield, BELL);
    activate(engine, me(), bell, ability);
    if let Some(at) = at {
        let (objects, players) = match at {
            At::Card(index) => (vec![the(engine, ZoneLocation::Battlefield, *index)], vec![]),
            At::Player(player) => (vec![], vec![*player]),
        };
        engine
            .apply(me(), PlayerAction::ChooseTargets { objects, players })
            .expect("a legal target");
    }
    settle(engine, me());
}

fn lives(engine: &Bench) -> (i32, i32) {
    (life(engine, me()), life(engine, them()))
}

fn power(engine: &Bench, index: u32) -> Option<i16> {
    let id = the(engine, ZoneLocation::Battlefield, index);
    let object = engine.state().object(id).expect("on the battlefield");
    object.characteristics().power
}

#[test]
fn only_a_creature_that_was_dealt_damage_grows() {
    let mut engine = board(910, &[BELL], &[OX]);
    ring(&mut engine, SHIELD, Some(&At::Card(OX)));
    ring(&mut engine, STRONGER, Some(&At::Card(OX)));
    assert_eq!(power(&engine, OX), Some(0), "all of it was prevented");
    ring(&mut engine, STRONGER, Some(&At::Card(OX)));
    assert_eq!(power(&engine, OX), Some(5));
    ring(&mut engine, STRONGER, Some(&At::Player(them())));
    assert_eq!((power(&engine, OX), lives(&engine)), (Some(5), (20, 18)));
}

#[test]
fn creatures_dealt_damage_this_way_cannot_block() {
    let mut engine = board(911, &[BELL], &[OX, BEAR]);
    let [ox, bear] = [OX, BEAR].map(|index| the(&engine, ZoneLocation::Battlefield, index));
    ring(&mut engine, SHIELD, Some(&At::Card(BEAR)));
    ring(&mut engine, CANT_BLOCK, None);
    let stays = |id| {
        let state = engine.state();
        state.effects.iter().any(|fx| {
            matches!(fx.modifier, Modifier::CantBlock(_))
                && crate::effects::applies_to(state, fx, state.object(id).expect("still there"))
        })
    };
    assert_eq!((stays(ox), stays(bear)), (true, false));
}

/// The player who was dealt the damage, for good, and nobody else.
#[test]
fn a_player_dealt_damage_this_way_gains_no_life() {
    let mut engine = board(912, &[BELL], &[OX]);
    ring(&mut engine, NO_LIFE, Some(&At::Card(OX)));
    ring(&mut engine, THEY_GAIN, None);
    assert_eq!(lives(&engine), (23, 23), "a creature was dealt it");
    ring(&mut engine, SHIELD, Some(&At::Player(them())));
    ring(&mut engine, NO_LIFE, Some(&At::Player(them())));
    ring(&mut engine, THEY_GAIN, None);
    assert_eq!(lives(&engine), (26, 26), "nothing was dealt");
    ring(&mut engine, NO_LIFE, Some(&At::Player(them())));
    ring(&mut engine, THEY_GAIN, None);
    assert_eq!(lives(&engine), (29, 24));
    walk_until(&mut engine, |e| {
        holds_priority_in(e, them(), crate::turn::Step::Main)
    });
    let state = engine.state();
    assert!(state.cant_gain_life(them()) && !state.cant_gain_life(me()));
}

#[test]
fn if_a_player_is_dealt_damage_this_way() {
    let mut engine = board(913, &[BELL], &[OX]);
    ring(&mut engine, I_GAIN, Some(&At::Card(OX)));
    assert_eq!(lives(&engine), (20, 20));
    ring(&mut engine, I_GAIN, Some(&At::Player(them())));
    assert_eq!(lives(&engine), (21, 18));
}

/// Dying to the damage itself counts, and so does dying later in the turn.
#[test]
fn when_a_creature_dealt_damage_this_way_dies() {
    let mut engine = board(914, &[BELL], &[OX, BEAR]);
    ring(&mut engine, THIS_DIES, Some(&At::Card(BEAR)));
    assert_eq!(lives(&engine), (21, 20));
    ring(&mut engine, THIS_DIES, Some(&At::Card(OX)));
    assert_eq!(lives(&engine), (21, 20));
    ring(&mut engine, DESTROY, Some(&At::Card(OX)));
    assert_eq!(lives(&engine), (22, 20));
}

#[test]
fn a_creature_that_was_dealt_none_is_not_watched() {
    let mut engine = board(915, &[BELL], &[OX]);
    ring(&mut engine, SHIELD, Some(&At::Card(OX)));
    ring(&mut engine, THIS_DIES, Some(&At::Card(OX)));
    ring(&mut engine, DESTROY, Some(&At::Card(OX)));
    assert_eq!(lives(&engine), (20, 20));
}

#[test]
fn only_creatures_i_control_are_watched() {
    let mut engine = board(916, &[BELL, BEAR], &[BEAR, OX]);
    ring(&mut engine, MINE_DIES, None);
    assert_eq!(lives(&engine), (21, 20), "mine died and one of theirs");
    ring(&mut engine, DESTROY, Some(&At::Card(OX)));
    assert_eq!(lives(&engine), (21, 20));
}
