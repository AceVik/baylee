//! `Filter::HasDealtDamage` against made-up cards: "has hexproof as long as
//! it hasn't dealt damage yet".

use super::*;
use crate::event::Cause;
use baylee_cards_dsl::{Amount, Filter, Modifier, PlayerRel, TargetSpec, static_ability};
use baylee_core::ids::Defender;

/// Has hexproof until it has dealt damage, and pings.
const SHY: u32 = 99_790;
/// "Creatures you control that have dealt damage have flying."
const BANNER: u32 = 99_791;
/// Pings; it says nothing about damage it has dealt.
const PLAIN: u32 = 99_792;
/// Prevents the damage creatures would deal this turn.
const SHIELD: u32 = 99_793;

/// The ping of [`SHY`] and [`PLAIN`], by index: to its own controller, so no
/// other permanent and no opponent takes part.
const PING: u32 = 0;
const PINGING: AbilityDef = free(
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::Player(PlayerRel::You),
    }],
    None,
);
static SHYNESS: &[AbilityDef] = &[
    PINGING,
    static_ability!(
        Filter::And(&[Filter::This, Filter::Not(&Filter::HasDealtDamage)]),
        Modifier::AddKeyword(KeywordSet::HEXPROOF)
    ),
];
static BANNERS: &[AbilityDef] = &[static_ability!(
    Filter::And(&[
        Filter::CREATURE,
        Filter::ControlledByYou,
        Filter::HasDealtDamage
    ]),
    Modifier::AddKeyword(KeywordSet::FLYING)
)];
static SHIELDS: &[AbilityDef] = &[free(
    &[Effect::PreventAllDamageFromMatchingThisTurn {
        target: None,
        sources: &Filter::CREATURE,
        combat_only: false,
    }],
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(SHY, creature_face("Shy", "{0}", 2, 5), SHYNESS),
        plain(BANNER, face("Banner", "{0}", TypeSet::ENCHANTMENT), BANNERS),
        plain(PLAIN, creature_face("Plain", "{0}", 2, 5), &[PINGING]),
        plain(SHIELD, face("Shield", "{0}", TypeSet::ARTIFACT), SHIELDS),
    ]
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards(), seats);
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn has(engine: &Bench, creature: ObjectId, keyword: KeywordSet) -> bool {
    engine
        .state()
        .object(creature)
        .expect("the creature")
        .characteristics()
        .keywords
        .contains(keyword)
}

fn act(engine: &mut Bench, index: u32) {
    let source = on_board(engine, index);
    activate(engine, me(), source, PING);
    settle(engine, me());
}

/// Damage no combat dealt counts, only for the creature that dealt it, and
/// not for this turn alone.
#[test]
fn it_is_gone_for_good_once_it_has_dealt_damage() {
    let mut engine = board(790, [Seat::with(&[SHY, PLAIN]), Seat::default()]);
    let shy = on_board(&engine, SHY);
    act(&mut engine, PLAIN);
    assert!(has(&engine, shy, KeywordSet::HEXPROOF), "another dealt it");
    act(&mut engine, SHY);
    assert!(!has(&engine, shy, KeywordSet::HEXPROOF));
    to_main(&mut engine, them());
    assert!(!has(&engine, shy, KeywordSet::HEXPROOF), "the next turn");
}

/// Combat damage counts, to a player and to a creature that blocks.
#[test]
fn combat_damage_counts_to_a_player_and_to_a_blocker() {
    for blocked in [false, true] {
        let mut engine = board(791, [Seat::with(&[SHY]), Seat::with(&[PLAIN])]);
        let (shy, plain) = (on_board(&engine, SHY), on_board(&engine, PLAIN));
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: vec![(shy, Defender::Player(them()))],
                },
            )
            .expect("it attacks");
        assert!(has(&engine, shy, KeywordSet::HEXPROOF), "not yet");
        if blocked {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChooseBlockers { .. })
            });
            engine
                .apply(
                    them(),
                    PlayerAction::DeclareBlockers {
                        blockers: vec![(plain, shy)],
                    },
                )
                .expect("it blocks");
        }
        walk_until(&mut engine, |e| {
            e.state().turn.phase == Phase::SecondMain
                && matches!(e.pending(), Pending::Priority { .. })
        });
        assert_eq!(life(&engine, them()), if blocked { 20 } else { 18 });
        assert!(!has(&engine, shy, KeywordSet::HEXPROOF), "{blocked}");
    }
}

/// CR 615.1: damage that was prevented was not dealt.
#[test]
fn prevented_damage_was_not_dealt() {
    let mut engine = board(792, [Seat::with(&[SHY, SHIELD]), Seat::default()]);
    let shy = on_board(&engine, SHY);
    act(&mut engine, SHIELD);
    act(&mut engine, SHY);
    assert_eq!(life(&engine, me()), 20);
    assert!(has(&engine, shy, KeywordSet::HEXPROOF));
}

/// CR 400.7: one that left and came back is a new object.
#[test]
fn a_creature_that_came_back_has_dealt_none() {
    let mut engine = board(793, [Seat::with(&[SHY]), Seat::default()]);
    let shy = on_board(&engine, SHY);
    act(&mut engine, SHY);
    assert!(!has(&engine, shy, KeywordSet::HEXPROOF));
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for zone in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
        state
            .move_object(shy, zone, ZonePosition::Top, Cause::DevCommand)
            .expect("the blink");
    }
    to_main(&mut engine, them());
    assert!(has(&engine, shy, KeywordSet::HEXPROOF));
}

/// The fact is kept for every permanent, whatever its own text, and only in a
/// game with a card that asks.
#[test]
fn another_card_can_ask_and_without_one_nothing_is_kept() {
    let fact = crate::object::Rider::HasDealtDamage;
    let mut engine = board(794, [Seat::with(&[PLAIN, BANNER]), Seat::default()]);
    let plain = on_board(&engine, PLAIN);
    assert!(!has(&engine, plain, KeywordSet::FLYING));
    act(&mut engine, PLAIN);
    assert!(has(&engine, plain, KeywordSet::FLYING));
    act(&mut engine, PLAIN);
    let kept = |e: &Bench, id| {
        let object = e.state().object(id).expect("the creature");
        object.riders.iter().filter(|r| **r == fact).count()
    };
    assert_eq!(kept(&engine, plain), 1, "once, however often it deals");

    let mut engine = board(794, [Seat::with(&[PLAIN]), Seat::default()]);
    let plain = on_board(&engine, PLAIN);
    act(&mut engine, PLAIN);
    assert_eq!(kept(&engine, plain), 0);
}
