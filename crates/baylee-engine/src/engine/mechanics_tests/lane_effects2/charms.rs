//! "Choose one. If this spell was cast using teamwork, choose both instead."
//! with the targets of either mode, cast each way; and a charm that hands a
//! permanent over, from an opponent and to one.

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::effect::TargetSlot;
use baylee_cards_dsl::{AmountCmp, Condition, Duration, Modifier, SpellMode, ThisWay, TokenDef};

const BIG: u32 = 99_850;
const TOUGH: u32 = 99_851;
const RELIC: u32 = 99_852;
const LAW: u32 = 99_853;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const MY_CREATURE: TargetSpec = TargetSpec::Object(&Filter::YOUR_CREATURE);
const THEIR_CREATURE: TargetSpec = TargetSpec::Object(&Filter::OPPONENT_CREATURE);
static DEAD_RELIC: Filter = Filter::And(&[Filter::ARTIFACT, Filter::NONCREATURE]);
static STURDY: Filter = Filter::And(&[Filter::CREATURE, Filter::ToughnessAtLeast(4)]);
static WEIGHTY: Filter = Filter::And(&[Filter::ENCHANTMENT, Filter::CmcAtLeast(4)]);
static WHALE: TokenDef = TokenDef {
    name: "Whale",
    types: TypeSet::CREATURE,
    power: Some(6),
    toughness: Some(5),
    keywords: KeywordSet::HEXPROOF,
    ..TokenDef::DEFAULT
};

/// A token for a player, or one or two permanents back.
static TIDE: &[SpellMode] = &[
    baylee_cards_dsl::mode!(
        &[Effect::CreateTokensFor {
            player: PlayerRel::Chosen,
            token: &WHALE,
            amount: Amount::Fixed(1),
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),
    baylee_cards_dsl::mode!(
        &[Effect::bounce(TargetSpec::Object(&Filter::NONLAND))],
        targets = Some(TargetReq {
            min: 1,
            ..TargetReq::up_to(TargetSpec::Object(&Filter::NONLAND), 2)
        })
    ),
];
/// A counter, or a fight.
static BRAWL: &[SpellMode] = &[
    baylee_cards_dsl::mode!(
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        targets = Some(TargetReq::one(CREATURE))
    ),
    baylee_cards_dsl::mode!(
        &[Effect::Fight {
            fighter: TargetSlot::First,
            foe: TargetSlot::Second,
        }],
        targets = Some(TargetReq::one(MY_CREATURE)),
        second_targets = Some(TargetReq::one(THEIR_CREATURE))
    ),
];
/// A noncreature artifact destroyed, or damage equal to its power.
static RAGE: &[SpellMode] = &[
    baylee_cards_dsl::mode!(
        &[Effect::destroy(TargetSpec::Object(&DEAD_RELIC))],
        targets = Some(TargetReq::one(TargetSpec::Object(&DEAD_RELIC)))
    ),
    baylee_cards_dsl::mode!(
        &[Effect::DamageEqualToPower {
            dealer: TargetSlot::First,
            to: TargetSlot::Second,
        }],
        targets = Some(TargetReq::one(MY_CREATURE)),
        second_targets = Some(TargetReq::one(THEIR_CREATURE))
    ),
];
/// A tough creature exiled, or a heavy enchantment.
static VERDICT: &[SpellMode] = &[
    baylee_cards_dsl::mode!(
        &[Effect::exile(TargetSpec::Object(&STURDY))],
        targets = Some(TargetReq::one(TargetSpec::Object(&STURDY)))
    ),
    baylee_cards_dsl::mode!(
        &[Effect::exile(TargetSpec::Object(&WEIGHTY))],
        targets = Some(TargetReq::one(TargetSpec::Object(&WEIGHTY)))
    ),
];
/// Deathtouch, or -2/-2.
static VENOM: &[SpellMode] = &[
    baylee_cards_dsl::mode!(
        &[Effect::PumpTarget {
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::DEATHTOUCH,
            duration: Duration::UntilEndOfTurn,
        }],
        targets = Some(TargetReq::one(CREATURE))
    ),
    baylee_cards_dsl::mode!(
        &[Effect::PumpTarget {
            power: Amount::NegXFixed(2),
            toughness: Amount::NegXFixed(2),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn,
        }],
        targets = Some(TargetReq::one(CREATURE))
    ),
];
static THEIRS: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByOpponent]);
static MINE_TO_GIVE: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]);
/// I take one and its former controller draws three, or I give one and draw.
static BARGAIN: &[SpellMode] = &[
    baylee_cards_dsl::mode!(
        &[Effect::ForEachPlayer {
            players: PlayerRel::ControllerOfTarget,
            effects: &[
                Effect::continuous(&Filter::This, Modifier::GainControl, Duration::Indefinitely),
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(3),
                    who: PlayerRel::EventPlayer,
                },
            ],
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&THEIRS)))
    ),
    baylee_cards_dsl::mode!(
        &[
            Effect::WithSecondTarget(&[Effect::GainControlEx {
                target: TargetSpec::Object(&MINE_TO_GIVE),
                to: PlayerRel::FirstTargetPlayerOrController,
                duration: Duration::Permanent,
                untap: false,
                haste_until_eot: false,
            }]),
            Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::ThisWay(ThisWay::ControlChanged),
                    op: AmountCmp::AtLeast,
                    right: &Amount::Fixed(1),
                },
                then: &[Effect::draw(3)],
                otherwise: &[],
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&MINE_TO_GIVE)))
    ),
];

/// A game of three at my main phase with a charm of `modes` in my hand, a 4/4
/// of mine, and a 3/4, an artifact and an enchantment of mana value 4 of
/// theirs.
fn table(modes: &'static [SpellMode], teamwork: bool) -> Bench {
    let plain = |index, face| card(index, face, KeywordSet::EMPTY, &[]);
    let abilities: &'static [AbilityDef] = Box::leak(Box::new([AbilityDef::ModalSpell {
        choose: baylee_cards_dsl::ModeCount::ONE,
        modes,
    }]));
    let charm = FaceDef {
        rare: rare(FaceRare {
            entwine: teamwork.then_some(baylee_cards_dsl::cost!(Teamwork(4))),
            ..FaceRare::NONE
        }),
        ..face("Charm", "{0}", TypeSet::INSTANT)
    };
    let mut engine = bench_now(
        7730,
        vec![
            card(SPELL, charm, KeywordSet::EMPTY, abilities),
            plain(BIG, creature_face("Big", "{4}", 4, 4)),
            plain(TOUGH, creature_face("Tough", "{3}", 3, 4)),
            plain(RELIC, face("Relic", "{1}", TypeSet::ARTIFACT)),
            plain(LAW, face("Law", "{4}", TypeSet::ENCHANTMENT)),
        ],
        [
            Seat::with(&[BIG]).holding(&[SPELL]),
            Seat::with(&[TOUGH, RELIC, LAW]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn in_play(engine: &Bench, index: u32) -> bool {
    !objects(engine, ZoneLocation::Battlefield, index).is_empty()
}

enum At {
    Objects(Vec<ObjectId>),
    Player(PlayerId),
}

/// Casts the charm with mode `mode`, or with both for its teamwork cost, at
/// these targets in this order, and lets it resolve.
#[track_caller]
fn play(engine: &mut Bench, mode: Option<u8>, targets: Vec<At>) {
    let spell = the(engine, ZoneLocation::Hand(me()), SPELL);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("the charm can be cast");
    let mut targets = targets.into_iter();
    let mut paid = false;
    loop {
        let action = match engine.pending().clone() {
            Pending::ChooseCastMode { options, .. } => PlayerAction::ChooseMode(
                options
                    .iter()
                    .position(|way| match (mode, way.kind) {
                        (Some(mode), CastModeKind::Mode(at)) => usize::from(mode) == at,
                        (None, CastModeKind::Modes(_)) => true,
                        _ => false,
                    })
                    .unwrap_or_else(|| panic!("not among {options:?}")),
            ),
            Pending::ChooseCards { options, .. } => {
                paid = true;
                PlayerAction::ChooseObjects { objects: options }
            }
            Pending::ChooseTargets { .. } => match targets.next().expect("one more target") {
                At::Objects(objects) => PlayerAction::ChooseTargets {
                    objects,
                    players: vec![],
                },
                At::Player(player) => PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![player],
                },
            },
            Pending::ChoosePlayer { .. } => match targets.next().expect("one more target") {
                At::Player(player) => PlayerAction::ChoosePlayer(player),
                At::Objects(_) => panic!("a player is asked for"),
            },
            _ => break,
        };
        engine.apply(me(), action).expect("an answer that fits");
    }
    assert!(targets.next().is_none(), "every target was asked for");
    assert_eq!(paid, mode.is_none(), "teamwork is what both modes cost");
    settle(engine, me());
}

fn stats(engine: &Bench, id: ObjectId) -> (Option<i16>, Option<i16>) {
    let seen = engine
        .state()
        .object(id)
        .expect("in play")
        .characteristics();
    (seen.power, seen.toughness)
}

/// The token's owner is the target, and one or two permanents go back.
#[test]
fn a_tide_brings_a_token_and_takes_two_away() {
    for both in [false, true] {
        let mut engine = table(TIDE, true);
        let (tough, relic) = (on_board(&engine, TOUGH), on_board(&engine, RELIC));
        let back = At::Objects(vec![tough, relic]);
        if both {
            play(&mut engine, None, vec![At::Player(them()), back]);
        } else {
            play(&mut engine, Some(1), vec![back]);
        }
        assert!(!in_play(&engine, TOUGH) && !in_play(&engine, RELIC));
        assert_eq!(objects(&engine, ZoneLocation::Hand(them()), TOUGH).len(), 1);
        let whales: Vec<PlayerId> = engine
            .state()
            .battlefield_view()
            .into_iter()
            .filter_map(|id| engine.state().object(id))
            .filter(|object| !object.is_card())
            .map(|object| object.controller)
            .collect();
        assert_eq!(whales, vec![them(); usize::from(both)]);
    }
}

/// The counter is there before the fight.
#[test]
fn a_brawl_grows_a_creature_and_then_it_fights() {
    let mut engine = table(BRAWL, true);
    let (big, tough) = (on_board(&engine, BIG), on_board(&engine, TOUGH));
    let targets = [big, big, tough].map(|id| At::Objects(vec![id]));
    play(&mut engine, None, targets.into());
    assert!(!in_play(&engine, TOUGH), "4 or 5 damage to a 3/4");
    assert_eq!(stats(&engine, big), (Some(5), Some(5)));
    assert_eq!(engine.state().object(big).unwrap().damage, 3);

    let mut engine = table(BRAWL, true);
    let big = on_board(&engine, BIG);
    play(&mut engine, Some(0), vec![At::Objects(vec![big])]);
    assert_eq!(stats(&engine, big), (Some(5), Some(5)));
    assert!(in_play(&engine, TOUGH), "nobody fights");
}

/// The artifact and the creature; the dealer is dealt nothing.
#[test]
fn a_rage_destroys_an_artifact_and_a_creature_deals_its_power() {
    let mut engine = table(RAGE, true);
    let (big, tough) = (on_board(&engine, BIG), on_board(&engine, TOUGH));
    let relic = on_board(&engine, RELIC);
    let targets = [relic, big, tough].map(|id| At::Objects(vec![id]));
    play(&mut engine, None, targets.into());
    assert!(!in_play(&engine, RELIC) && !in_play(&engine, TOUGH));
    assert_eq!(engine.state().object(big).unwrap().damage, 0);

    let mut engine = table(RAGE, true);
    let targets = [on_board(&engine, BIG), on_board(&engine, TOUGH)];
    play(
        &mut engine,
        Some(1),
        targets.map(|id| At::Objects(vec![id])).into(),
    );
    assert!(in_play(&engine, RELIC) && !in_play(&engine, TOUGH));
}

/// Toughness 4 or greater, mana value 4 or greater; both of them exiled.
#[test]
fn a_verdict_exiles_a_creature_and_an_enchantment() {
    let mut engine = table(VERDICT, true);
    let targets = [on_board(&engine, TOUGH), on_board(&engine, LAW)];
    play(
        &mut engine,
        None,
        targets.map(|id| At::Objects(vec![id])).into(),
    );
    for index in [TOUGH, LAW] {
        assert_eq!(
            objects(&engine, ZoneLocation::Exile(them()), index).len(),
            1
        );
    }

    let mut engine = table(VERDICT, true);
    let law = on_board(&engine, LAW);
    play(&mut engine, Some(1), vec![At::Objects(vec![law])]);
    assert!(in_play(&engine, TOUGH) && !in_play(&engine, LAW));
}

/// Two different creatures, until the turn ends.
#[test]
fn venom_for_one_creature_and_weakness_for_another() {
    let mut engine = table(VENOM, true);
    let (big, tough) = (on_board(&engine, BIG), on_board(&engine, TOUGH));
    let targets = [big, tough].map(|id| At::Objects(vec![id]));
    play(&mut engine, None, targets.into());
    let deadly = |engine: &Bench, id| {
        engine
            .state()
            .object(id)
            .expect("in play")
            .characteristics()
            .keywords
            .contains(KeywordSet::DEATHTOUCH)
    };
    assert!(deadly(&engine, big) && !deadly(&engine, tough));
    assert_eq!(stats(&engine, tough), (Some(1), Some(2)));
    to_main(&mut engine, them());
    assert!(!deadly(&engine, big));
    assert_eq!(stats(&engine, tough), (Some(3), Some(4)));
}

fn hand(engine: &Bench, seat: PlayerId) -> usize {
    engine.state().zones.list(ZoneLocation::Hand(seat)).len()
}

fn controller(engine: &Bench, id: ObjectId) -> PlayerId {
    engine.state().object(id).expect("in play").controller
}

/// Who had it draws, not who has it now, and it stays mine.
#[test]
fn who_loses_a_permanent_draws_three() {
    let mut engine = table(BARGAIN, false);
    let relic = on_board(&engine, RELIC);
    let before = [me(), them()].map(|seat| hand(&engine, seat));
    play(&mut engine, Some(0), vec![At::Objects(vec![relic])]);
    assert_eq!(controller(&engine, relic), me());
    let after = [me(), them()].map(|seat| hand(&engine, seat));
    assert_eq!(after, [before[0] - 1, before[1] + 3], "less the charm");
    to_main(&mut engine, them());
    assert_eq!(controller(&engine, relic), me(), "for good");
}

/// An opponent gets mine and I draw; if it is gone by then, nobody gains
/// control and nobody draws.
#[test]
fn who_gives_a_permanent_away_draws_three() {
    let third = PlayerId::new(2);
    let mut engine = table(BARGAIN, false);
    let big = on_board(&engine, BIG);
    let before = hand(&engine, me());
    let targets = vec![At::Player(third), At::Objects(vec![big])];
    play(&mut engine, Some(1), targets);
    assert_eq!(controller(&engine, big), third);
    assert_eq!(hand(&engine, me()), before - 1 + 3);

    let mut engine = table(BARGAIN, false);
    let big = on_board(&engine, BIG);
    let before = hand(&engine, me());
    let spell = the(&engine, ZoneLocation::Hand(me()), SPELL);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("the charm can be cast");
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("a mode is chosen first");
    };
    let give = options
        .iter()
        .position(|way| way.kind == CastModeKind::Mode(1))
        .expect("the second mode");
    engine
        .apply(me(), PlayerAction::ChooseMode(give))
        .expect("offered");
    engine
        .apply(me(), PlayerAction::ChoosePlayer(third))
        .expect("an opponent");
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![big],
                players: vec![],
            },
        )
        .expect("my permanent");
    move_to_graveyard(&mut engine, me(), big);
    settle(&mut engine, me());
    assert_eq!(hand(&engine, me()), before - 1, "no draw");
}
