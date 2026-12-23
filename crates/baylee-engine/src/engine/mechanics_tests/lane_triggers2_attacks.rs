//! "Whenever a creature attacks [a player who is …]"
//! (`Filter::AttackingDefender`) and "if that player is the monarch"
//! (`Condition::AttackedPlayerIs`), against made-up cards and three seats.
use super::lane_triggers2_events::finish;
use super::*;
use baylee_cards_dsl::{
    Amount, Condition, DefenderIs, DelayedDuration, DelayedTriggerWhen, Duration, Filter, Layer,
    Modifier, PlayerRel, StepKind, TargetSpec, Trigger, TriggerRemember, static_ability, triggered,
};
use baylee_core::ids::Defender;

const BEAR: u32 = 99_740;
const WOLF: u32 = 99_741;
const WALKER: u32 = 99_742;
const SIEGE: u32 = 99_743;
const LISTENER: u32 = 99_744;
const IF_MONARCH: u32 = 99_745;
const DRIVER: u32 = 99_746;
const LEADER: u32 = 99_747;
const BLADE: u32 = 99_748;
const BANNER: u32 = 99_749;
const RELIC: u32 = 99_750;
const HUNGRY: u32 = 99_751;
const SAGE: u32 = 99_752;

const fn third() -> PlayerId {
    PlayerId::new(2)
}

const fn attacks(what: &'static [Filter]) -> Filter {
    Filter::And(what)
}
static MONARCH: Filter = attacks(&[
    Filter::CREATURE,
    Filter::AttackingDefender(DefenderIs::Monarch),
]);
static RICHER: Filter = attacks(&[
    Filter::CREATURE,
    Filter::AttackingDefender(DefenderIs::PlayerWithMoreLifeThanYou),
]);
static RICHEST: Filter = attacks(&[
    Filter::CREATURE,
    Filter::AttackingDefender(DefenderIs::Player(PlayerRel::MostLifeOrTied)),
]);
static RIVAL: Filter = attacks(&[
    Filter::CREATURE,
    Filter::AttackingDefender(DefenderIs::Player(PlayerRel::EachOpponent)),
]);
static TWO_RELICS: Filter = attacks(&[
    Filter::CREATURE,
    Filter::AttackingDefender(DefenderIs::PlayerControlling(&Filter::ARTIFACT, 2)),
]);
static RIVAL_WALKER: Filter = attacks(&[
    Filter::CREATURE,
    Filter::AttackingDefender(DefenderIs::PlaneswalkerOf(PlayerRel::EachOpponent)),
]);
static A_BATTLE: Filter = attacks(&[
    Filter::CREATURE,
    Filter::AttackingDefender(DefenderIs::Battle),
]);
/// What each of the Listener's abilities is worth, so one life total tells
/// them apart.
const HEARD_MONARCH: i32 = 1;
const HEARD_RICHER: i32 = 10;
const HEARD_RICHEST: i32 = 100;
const HEARD_RIVAL: i32 = 1_000;
const HEARD_RELICS: i32 = 10_000;
const HEARD_WALKER: i32 = 100_000;
const HEARD_BATTLE: i32 = 1_000_000;
static LISTENS: &[AbilityDef] = &[
    triggered!(Trigger::Attacks(&MONARCH), &[Effect::gain_life(1)]),
    triggered!(Trigger::Attacks(&RICHER), &[Effect::gain_life(10)]),
    triggered!(Trigger::Attacks(&RICHEST), &[Effect::gain_life(100)]),
    triggered!(Trigger::Attacks(&RIVAL), &[Effect::gain_life(1_000)]),
    triggered!(Trigger::Attacks(&TWO_RELICS), &[Effect::gain_life(10_000)]),
    triggered!(
        Trigger::Attacks(&RIVAL_WALKER),
        &[Effect::gain_life(100_000)]
    ),
    triggered!(Trigger::Attacks(&A_BATTLE), &[Effect::gain_life(1_000_000)]),
];
static ASKS_AGAIN: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&RIVAL),
    &[Effect::gain_life(5)],
    condition = Some(Condition::AttackedPlayerIs(DefenderIs::Monarch))
)];

const CROWN_ME: u32 = 0;
const WATCH_IT: u32 = 1;
static WATCHED: Filter = attacks(&[
    Filter::This,
    Filter::AttackingDefender(DefenderIs::Player(PlayerRel::EachOpponent)),
]);
static DRIVE: &[AbilityDef] = &[
    free(&[Effect::BecomeMonarch(PlayerRel::You)], None),
    free(
        &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::OnTrigger {
                trigger: &Trigger::Attacks(&WATCHED),
                watch: TriggerRemember::FirstTarget,
                duration: DelayedDuration::ThisTurn,
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::None,
            effects: &[
                Effect::gain_life(7),
                Effect::PumpFilter {
                    filter: &Filter::Reference,
                    controlled_by: None,
                    power: Amount::Fixed(3),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn,
                },
            ],
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
];

static WITH_IT: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Another,
    Filter::ControlledByYou,
    Filter::AttackingDefender(DefenderIs::Player(PlayerRel::DefendingPlayer)),
]);
static IT_ATTACKS: Filter = attacks(&[
    Filter::This,
    Filter::AttackingDefender(DefenderIs::Player(PlayerRel::EachPlayer)),
]);
static LEADS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&IT_ATTACKS),
    &[Effect::PumpFilter {
        filter: &WITH_IT,
        controlled_by: None,
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(0),
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn,
    }]
)];

static HOLDER_ATTACKS: Filter = attacks(&[
    Filter::CREATURE,
    Filter::Not(&Filter::AttachedToBySource),
    Filter::AttackingDefender(DefenderIs::Monarch),
]);
static THEIR_RELIC: Filter = Filter::And(&[Filter::ARTIFACT, Filter::ControlledByDefendingPlayer]);
static BREAKS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&HOLDER_ATTACKS),
    &[Effect::destroy(TargetSpec::Object(&THEIR_RELIC))],
    targets = Some(TargetReq::one(TargetSpec::Object(&THEIR_RELIC)))
)];

static GRANTED: AbilityDef = triggered!(
    Trigger::Attacks(&IT_ATTACKS),
    &[Effect::gain_life(3)],
    condition = Some(Condition::AttackedPlayerIs(
        DefenderIs::PlayerNoOpponentTops
    ))
);
static GRANTS: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::GrantTriggeredDefinition(&GRANTED)
)];

static HUNGERS: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::MustAttackDefender(DefenderIs::PlayerNoOpponentTops),
    condition = Some(Condition::Not(&Condition::ControlCount(
        &Filter::ARTIFACT,
        1
    )))
)];

static YOUR_SAGES: Filter = Filter::And(&[
    Filter::HasSubtype(baylee_core::generated::subtypes::planeswalker::JACE),
    Filter::ControlledByYou,
]);
static HIDES: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::CombatBegin,
        whose: PlayerRel::EachOpponent
    },
    &[Effect::PlayerMayPayOr {
        player: PlayerRel::ActivePlayer,
        mana: Amount::Fixed(2),
        effect: &Effect::CreateContinuousEffect {
            layer: Layer::Text,
            filter: &YOUR_SAGES,
            modifier: Modifier::CantBeAttackedBy(&Filter::ControlledByActivePlayer),
            duration: Duration::UntilEndOfTurn,
        },
    }]
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{0}", TypeSet::ENCHANTMENT);
    vec![
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(WOLF, creature_face("Wolf", "{0}", 2, 2), &[]),
        plain(
            WALKER,
            FaceDef {
                loyalty: Some(9),
                ..face("Walker", "{0}", TypeSet::PLANESWALKER)
            },
            &[],
        ),
        plain(
            SIEGE,
            FaceDef {
                subtypes: &[baylee_core::generated::subtypes::battle::SIEGE],
                defense: Some(9),
                ..face("Siege", "{0}", TypeSet::BATTLE)
            },
            &[],
        ),
        plain(LISTENER, enchantment("Listener"), LISTENS),
        plain(IF_MONARCH, enchantment("Herald"), ASKS_AGAIN),
        plain(DRIVER, enchantment("Driver"), DRIVE),
        plain(LEADER, creature_face("Leader", "{0}", 1, 1), LEADS),
        plain(BLADE, enchantment("Blade"), BREAKS),
        plain(BANNER, enchantment("Banner"), GRANTS),
        plain(RELIC, face("Relic", "{0}", TypeSet::ARTIFACT), &[]),
        plain(HUNGRY, creature_face("Hungry", "{0}", 9, 9), HUNGERS),
        plain(
            SAGE,
            FaceDef {
                loyalty: Some(4),
                subtypes: &[baylee_core::generated::subtypes::planeswalker::JACE],
                ..face("Sage", "{0}", TypeSet::PLANESWALKER)
            },
            HIDES,
        ),
    ]
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards(), seats);
    to_main(&mut engine, me());
    engine
}

fn crown(engine: &mut Bench, seat: PlayerId) {
    engine.dev_state_mut(me()).expect("dev commands").monarch = Some(seat);
}

fn attack(engine: &mut Bench, with: &[(u32, Defender)]) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let attackers = with
        .iter()
        .map(|&(index, defender)| (the(engine, ZoneLocation::Battlefield, index), defender))
        .collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("a legal attack");
}

/// Life gained once everything the attack set off has resolved.
fn heard(engine: &mut Bench) -> i32 {
    let before = life(engine, me());
    finish(engine);
    life(engine, me()) - before
}

fn power(engine: &Bench, index: u32) -> i16 {
    let id = the(engine, ZoneLocation::Battlefield, index);
    engine
        .state()
        .object(id)
        .and_then(|object| object.characteristics().power)
        .expect("a creature")
}

fn listener() -> Seat {
    Seat::with(&[LISTENER, BEAR, WOLF])
}

/// Each sentence hears the player it describes, and only an attack on the
/// player themselves (CR 508.3a).
#[test]
fn an_attack_on_a_player_with_the_property_is_heard() {
    for (seat, crowned, expected) in [
        // Poorer than you, not the monarch, one relic.
        (them(), third(), HEARD_RIVAL),
        (them(), them(), HEARD_RIVAL + HEARD_MONARCH),
        // The most life of all, more than you, and two relics.
        (
            third(),
            them(),
            HEARD_RIVAL + HEARD_RICHER + HEARD_RICHEST + HEARD_RELICS,
        ),
    ] {
        let mut engine = board(
            740,
            [
                listener(),
                Seat::with(&[RELIC]).at(15),
                Seat::with(&[RELIC, RELIC]).at(30),
            ],
        );
        crown(&mut engine, crowned);
        attack(&mut engine, &[(BEAR, Defender::Player(seat))]);
        assert_eq!(heard(&mut engine), expected, "{seat:?} with {crowned:?}");
    }
}

/// An attack on the monarch's planeswalker is none on the monarch, and one on
/// a battle none on its protector.
#[test]
fn a_planeswalker_and_a_battle_are_no_players() {
    for (index, expected) in [(WALKER, HEARD_WALKER), (SIEGE, HEARD_BATTLE)] {
        let mut engine = board(
            741,
            [
                Seat::with(&[LISTENER, BEAR, SIEGE]),
                Seat::with(&[WALKER]).at(30),
            ],
        );
        crown(&mut engine, them());
        let id = the(&engine, ZoneLocation::Battlefield, index);
        let defender = if index == WALKER {
            Defender::Planeswalker(id)
        } else {
            Defender::Battle(id)
        };
        attack(&mut engine, &[(BEAR, defender)]);
        assert_eq!(heard(&mut engine), expected, "{index}");
    }
}

/// Two creatures attack the monarch: the ability triggers for each.
#[test]
fn it_triggers_for_each_attacker() {
    let mut engine = board(742, [listener(), Seat::default().at(15), Seat::default()]);
    crown(&mut engine, them());
    attack(
        &mut engine,
        &[
            (BEAR, Defender::Player(them())),
            (WOLF, Defender::Player(them())),
        ],
    );
    assert_eq!(heard(&mut engine), 2 * (HEARD_RIVAL + HEARD_MONARCH));
}

/// CR 603.4: "if that player is the monarch" is asked as it triggers and as
/// it resolves, of the player that creature attacked, wherever the creature
/// is by then.
#[test]
fn the_monarchy_is_asked_again_as_the_trigger_resolves() {
    for (crowned, taken, gone, expected) in [
        (them(), false, false, 5),
        (them(), false, true, 5),
        (them(), true, false, 0),
        (third(), false, false, 0),
    ] {
        let mut engine = board(
            743,
            [
                Seat::with(&[IF_MONARCH, DRIVER, BEAR]),
                Seat::default(),
                Seat::default(),
            ],
        );
        crown(&mut engine, crowned);
        let before = life(&engine, me());
        attack(&mut engine, &[(BEAR, Defender::Player(them()))]);
        if gone {
            let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
            engine
                .dev_state_mut(me())
                .expect("dev commands")
                .move_object(
                    bear,
                    ZoneLocation::Exile(me()),
                    ZonePosition::Top,
                    crate::event::Cause::DevCommand,
                )
                .expect("the exile");
        }
        if taken {
            let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
            activate(&mut engine, me(), driver, CROWN_ME);
        }
        finish(&mut engine);
        assert_eq!(
            life(&engine, me()) - before,
            expected,
            "{crowned:?} taken {taken} gone {gone}"
        );
    }
}

/// "Other creatures you control attacking that player get +2/+0".
#[test]
fn creatures_attacking_that_player_are_the_ones_beside_it() {
    let mut engine = board(
        744,
        [
            Seat::with(&[LEADER, BEAR, WOLF]),
            Seat::default(),
            Seat::default(),
        ],
    );
    attack(
        &mut engine,
        &[
            (LEADER, Defender::Player(them())),
            (BEAR, Defender::Player(them())),
            (WOLF, Defender::Player(third())),
        ],
    );
    finish(&mut engine);
    assert_eq!(
        [LEADER, BEAR, WOLF].map(|index| power(&engine, index)),
        [1, 4, 2]
    );
}

/// "Target … that player controls", of a trigger that is not the attacker's.
#[test]
fn that_player_is_the_attacked_one_for_a_target() {
    let mut engine = board(
        745,
        [
            Seat::with(&[BLADE, BEAR, RELIC]),
            Seat::with(&[RELIC]),
            Seat::with(&[RELIC]),
        ],
    );
    crown(&mut engine, third());
    attack(&mut engine, &[(BEAR, Defender::Player(third()))]);
    let relics = objects(&engine, ZoneLocation::Battlefield, RELIC);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("no target asked: {:?}", engine.pending());
    };
    let theirs = relics
        .into_iter()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == third())
        })
        .collect::<Vec<_>>();
    assert_eq!(options, theirs);
}

/// "Whenever that creature attacks one of your opponents this turn": the
/// watched creature, for the ability's controller, and "it" is that creature.
#[test]
fn a_watched_creature_is_heard_as_it_attacks_a_rival() {
    for (attacker, expected) in [(BEAR, (7, 5)), (WOLF, (0, 2))] {
        let mut engine = board(
            746,
            [
                Seat::with(&[DRIVER, BEAR, WOLF]),
                Seat::default(),
                Seat::default(),
            ],
        );
        let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        activate(&mut engine, me(), driver, WATCH_IT);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![bear],
                    players: vec![],
                },
            )
            .expect("the bear is watched");
        finish(&mut engine);
        attack(&mut engine, &[(attacker, Defender::Player(third()))]);
        let gained = heard(&mut engine);
        assert_eq!((gained, power(&engine, attacker)), expected, "{attacker}");
    }
}

/// "Whenever this creature attacks a player, if no opponent has more life
/// than that player", granted: your own life does not matter.
#[test]
fn a_granted_trigger_asks_for_the_opponents_life() {
    for (theirs, others, expected) in [(15, 15, 3), (16, 15, 3), (15, 16, 0)] {
        let mut engine = board(
            747,
            [
                Seat::with(&[BANNER, BEAR]).at(40),
                Seat::default().at(theirs),
                Seat::default().at(others),
            ],
        );
        attack(&mut engine, &[(BEAR, Defender::Player(them()))]);
        assert_eq!(heard(&mut engine), expected, "{theirs} beside {others}");
    }
}

/// "Attacks an opponent with the most life among your opponents each combat
/// if able" (CR 508.1d): that opponent and no other, either of two that are
/// tied, and nobody once the condition behind the sentence no longer holds.
#[test]
fn it_has_to_attack_the_opponent_with_the_most_life() {
    let declare = |engine: &mut Bench, seat: Option<PlayerId>| {
        let attackers = seat
            .map(|seat| {
                (
                    the(engine, ZoneLocation::Battlefield, HUNGRY),
                    Defender::Player(seat),
                )
            })
            .into_iter()
            .collect();
        engine
            .apply(me(), PlayerAction::DeclareAttackers { attackers })
            .is_ok()
    };
    for (mine, lives, able) in [
        (&[HUNGRY][..], (15, 30), [false, false, true]),
        // You have more than either of them, which is of no account.
        (&[HUNGRY][..], (12, 11), [false, true, false]),
        (&[HUNGRY][..], (12, 12), [false, true, true]),
        (&[HUNGRY, RELIC][..], (15, 30), [true, true, true]),
    ] {
        for (whom, able) in [None, Some(them()), Some(third())].into_iter().zip(able) {
            let mut engine = board(
                749,
                [
                    Seat::with(mine),
                    Seat::default().at(lives.0),
                    Seat::default().at(lives.1),
                ],
            );
            walk_until(
                &mut engine,
                |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
            );
            assert_eq!(
                declare(&mut engine, whom),
                able,
                "{mine:?} against {lives:?}, attacking {whom:?}"
            );
        }
    }
}

/// "They may pay {2}. If they don't, creatures they control can't attack
/// Jaces you control this turn": the planeswalker is safe, its controller is
/// not, and another planeswalker is not either.
#[test]
fn a_kind_of_planeswalker_can_be_closed_to_attack_for_a_turn() {
    for (lands, pays, able) in [
        (&[][..], false, false),
        (&[forest(), forest()][..], false, false),
        (&[forest(), forest()][..], true, true),
    ] {
        let mut theirs = vec![BEAR, WOLF];
        theirs.extend_from_slice(lands);
        let mut engine = board(750, [Seat::with(&[SAGE, WALKER]), Seat::with(&theirs)]);
        to_main(&mut engine, them());
        for _ in 0..40 {
            match engine.pending().clone() {
                Pending::ChooseAttackers { .. } => break,
                Pending::YesNo { player, .. } => {
                    assert_eq!(player, them(), "the player whose turn it is pays");
                    engine
                        .apply(player, PlayerAction::YesNo(pays))
                        .expect("an answer");
                    // Mana is made once the price is agreed to (CR 605.3a).
                    for source in objects(&engine, ZoneLocation::Battlefield, forest()) {
                        if pays {
                            engine
                                .apply(player, PlayerAction::ActivateManaAbility { source })
                                .expect("a land taps for its own mana");
                        }
                    }
                }
                pending => assert!(walk_past(&mut engine, &pending), "unexpected {pending:?}"),
            }
        }
        let sage = the(&engine, ZoneLocation::Battlefield, SAGE);
        let walker = the(&engine, ZoneLocation::Battlefield, WALKER);
        let Pending::ChooseAttackers { .. } = engine.pending() else {
            panic!("attackers are declared, not {:?}", engine.pending());
        };
        let restrictions = crate::combat::AttackRules::new(engine.state());
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        assert!(restrictions.allows(bear, Defender::Player(me())), "{pays}");
        assert!(restrictions.allows(bear, Defender::Planeswalker(walker)));
        assert_eq!(
            restrictions.allows(bear, Defender::Planeswalker(sage)),
            able,
            "paid: {pays}"
        );
    }
}
