//! Tier-3 Engine Rank #1 Slice A deterministic mechanics tests:
//! 1. `CaptureAffected` harvesting `DamageDealt` (objects & players; 0-damage ignored)
//! 2. `CaptureAffected` harvesting `ObjectTapped` (already-tapped permanents ignored)
//! 3. `CaptureAffected` capturing `ManifestDread` (manifested permanent only, not milled card)
//! 4. `PlayerRel::RememberedPlayer` & `PlayerRel::RememberedOwner` (incl. `ChoosePlayerFrom`,
//!    `Discard` player capture, `Filter::ControlledBy`/`OwnedBy`, and nested save/restore)
//! 5. `Filter::BlockedByRemembered` in combat

#![allow(clippy::too_many_lines, clippy::items_after_statements)]

use super::*;
use crate::object::Status;
use baylee_cards_dsl::{
    AbilityDef, Amount, CounterKind, Duration, Effect, Filter, KeywordSet, Modifier, PlayerRel,
    TargetReq, TargetSpec, spell,
};
use baylee_core::types::TypeSet;

const M0: u32 = 99_940;
const M1: u32 = 99_941;
const M2: u32 = 99_942;
const M3: u32 = 99_943;
const M4: u32 = 99_944;
const M5: u32 = 99_945;
const M6: u32 = 99_946;
const M7: u32 = 99_947;

fn bench_main<const N: usize>(seed: u64, cards: Vec<&'static CardDef>, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn cast_from_hand(engine: &mut Bench, seat: PlayerId, card_idx: u32) -> ObjectId {
    let id = objects(engine, ZoneLocation::Hand(seat), card_idx)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card: id })
        .expect("cast starts");
    id
}

#[test]
fn capture_damage_dealt_remembers_damaged_creature_or_player_and_ignores_zero() {
    let bear_def = card(
        M0,
        creature_face("Bear", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let ping_def = card(
        M1,
        face("PingAndTap", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        const {
            &[spell!(
                &[Effect::CaptureAffected {
                    first: &[Effect::DealDamage {
                        amount: Amount::Fixed(1),
                        target: TargetSpec::AnyTarget,
                    }],
                    then: &[
                        Effect::ForEachRemembered {
                            filter: &Filter::CREATURE,
                            effects: &[Effect::TapEventObject],
                        },
                        Effect::LoseLife {
                            target: PlayerRel::RememberedPlayer,
                            amount: Amount::Fixed(3),
                        },
                    ],
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyTarget))
            )]
        },
    );
    let zero_ping_def = card(
        M2,
        face("ZeroPing", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        const {
            &[spell!(
                &[Effect::CaptureAffected {
                    first: &[Effect::DealDamage {
                        amount: Amount::Fixed(0),
                        target: TargetSpec::AnyTarget,
                    }],
                    then: &[
                        Effect::ForEachRemembered {
                            filter: &Filter::CREATURE,
                            effects: &[Effect::TapEventObject],
                        },
                        Effect::LoseLife {
                            target: PlayerRel::RememberedPlayer,
                            amount: Amount::Fixed(5),
                        },
                    ],
                }],
                targets = Some(TargetReq::one(TargetSpec::AnyTarget))
            )]
        },
    );

    let mut engine = bench_main(
        101,
        vec![bear_def, ping_def, zero_ping_def],
        [Seat::with(&[]).holding(&[M2, M1, M1]), Seat::with(&[M0])],
    );
    let bear = the(&engine, ZoneLocation::Battlefield, M0);

    // 1. 0 damage to Bear -> Bear stays untapped!
    cast_from_hand(&mut engine, me(), M2);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    assert!(
        !engine
            .state
            .object(bear)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    assert_eq!(life(&engine, them()), 20);

    // 2. 1 damage to Bear -> Bear is remembered and tapped, player loses no extra life.
    cast_from_hand(&mut engine, me(), M1);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    assert!(
        engine
            .state
            .object(bear)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    assert_eq!(life(&engine, them()), 20);

    // 3. 1 damage to opponent -> opponent takes 1 damage AND is RememberedPlayer (loses 3 more).
    cast_from_hand(&mut engine, me(), M1);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 16);
}

#[test]
fn capture_tap_all_counts_only_newly_tapped_permanents() {
    static OPP_CREATURES: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByOpponent]);
    let bear_def = card(
        M0,
        creature_face("Bear", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    static TAP_DRAIN_AB: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
        first: &[Effect::TapAll {
            filter: &OPP_CREATURES,
        }],
        then: &[Effect::LoseLife {
            target: PlayerRel::Opponent,
            amount: Amount::RememberedCount,
        }],
    }])];
    let tap_drain_def = card(
        M1,
        face("TapAndDrain", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        TAP_DRAIN_AB,
    );

    let mut engine = bench_main(
        102,
        vec![bear_def, tap_drain_def],
        [Seat::with(&[]).holding(&[M1]), Seat::with(&[M0, M0])],
    );
    let bears = objects(&engine, ZoneLocation::Battlefield, M0);
    assert_eq!(bears.len(), 2);
    // Pre-tap one of the two Bears so only 1 is actually tapped by TapAll!
    engine
        .state
        .object_mut(bears[0])
        .unwrap()
        .status
        .insert(Status::TAPPED);

    cast_from_hand(&mut engine, me(), M1);
    settle(&mut engine, me());
    assert!(
        engine
            .state
            .object(bears[1])
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    assert_eq!(
        life(&engine, them()),
        19,
        "only the 1 newly tapped creature should be remembered",
    );
}

#[test]
fn capture_manifest_dread_remembers_only_manifested_permanent_not_milled_card() {
    let bear_def = card(
        M0,
        creature_face("Bear", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let dread_def = card(
        M1,
        face("DreadBuff", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        const {
            &[spell!(&[Effect::CaptureAffected {
                first: &[Effect::ManifestDread],
                then: &[Effect::AddCounterFilter {
                    filter: &Filter::IsRemembered,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(2),
                }],
            }])]
        },
    );

    let mut engine = bench_main(
        103,
        vec![bear_def, dread_def],
        [Seat::with(&[]).holding(&[M1]), Seat::with(&[])],
    );

    cast_from_hand(&mut engine, me(), M1);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected manifest dread choice");
    };
    assert_eq!(options.len(), 2);
    let chosen = options[0];
    let milled = options[1];
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![chosen],
            },
        )
        .unwrap();
    settle(&mut engine, me());

    assert_eq!(
        engine.state.object(chosen).unwrap().zone,
        Zone::Battlefield,
        "chosen card manifested onto battlefield",
    );
    assert_eq!(
        engine
            .state
            .object(chosen)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        2,
        "manifested permanent received +1/+1 counters",
    );
    assert_eq!(
        engine.state.object(milled).unwrap().zone,
        Zone::Graveyard,
        "other card went to graveyard",
    );
    assert_eq!(
        engine
            .state
            .object(milled)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        0,
        "milled card must NOT be captured as manifested",
    );
}

#[test]
fn player_memory_choose_player_discard_remembered_owner_and_nested_restore() {
    static REM_PLAYER_CREATURES: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::ControlledBy(PlayerRel::RememberedPlayer),
    ]);
    let bear_def = card(
        M0,
        creature_face("Bear", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    static CHOOSE_TAP_AB: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
        first: &[Effect::ChoosePlayerFrom {
            among: PlayerRel::EachPlayer,
        }],
        then: &[
            // Nested capture overwrites remembered players inside inner scope,
            // then restores outer remembered_players on exit!
            Effect::CaptureAffected {
                first: &[Effect::DiscardForPlayers {
                    who: PlayerRel::EachPlayer,
                    count: 1,
                }],
                then: &[Effect::LoseLife {
                    target: PlayerRel::RememberedPlayer,
                    amount: Amount::Fixed(2),
                }],
            },
            Effect::TapAll {
                filter: &REM_PLAYER_CREATURES,
            },
        ],
    }])];
    let choose_tap_def = card(
        M3,
        face("ChooseAndTap", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        CHOOSE_TAP_AB,
    );
    static DESTROY_OWNER_DRAWS_AB: &[AbilityDef] = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
            then: &[Effect::DrawCardsFor {
                who: PlayerRel::RememberedOwner,
                amount: Amount::Fixed(1),
            }],
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let destroy_owner_draws_def = card(
        M4,
        face("DestroyOwnerDraws", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        DESTROY_OWNER_DRAWS_AB,
    );

    let mut engine = bench_main(
        104,
        vec![bear_def, choose_tap_def, destroy_owner_draws_def],
        [Seat::with(&[M0]).holding(&[M3, M4]), Seat::with(&[M0])],
    );

    let all_bears = objects(&engine, ZoneLocation::Battlefield, M0);
    let p0_bear = all_bears
        .iter()
        .copied()
        .find(|&id| engine.state.object(id).unwrap().controller == me())
        .unwrap();
    let p1_bear = all_bears
        .iter()
        .copied()
        .find(|&id| engine.state.object(id).unwrap().controller == them())
        .unwrap();

    // Cast ChooseAndTap: choose opponent (P1).
    cast_from_hand(&mut engine, me(), M3);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    engine
        .apply(me(), PlayerAction::ChoosePlayer(them()))
        .unwrap();
    // Inner discard asks P0 to discard their 1 remaining card (M4); P1 has 0 cards in hand.
    walk_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards { .. } | Pending::Priority { .. }
        )
    });
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .unwrap();
    }
    settle(&mut engine, me());

    // Inner discard: only P0 discarded (P1 had 0 cards), so ONLY P0 lost 2 life!
    assert_eq!(life(&engine, me()), 18);
    assert_eq!(life(&engine, them()), 20);
    // Outer remembered_players restored to [P1]: only P1's Bear was tapped!
    assert!(
        !engine
            .state
            .object(p0_bear)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    assert!(
        engine
            .state
            .object(p1_bear)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );

    // Test RememberedOwner vs controller: hand P1's Bear to P0's control, then destroy it!
    // P1 is still the OWNER, so P1 (not P0) must draw 1 card!
    let mut engine2 = bench_main(
        105,
        vec![bear_def, destroy_owner_draws_def],
        [Seat::with(&[]).holding(&[M4]), Seat::with(&[M0])],
    );
    let stolen_bear = the(&engine2, ZoneLocation::Battlefield, M0);
    engine2.state.object_mut(stolen_bear).unwrap().controller = me();
    let p0_hand_before = engine2.state.zones.list(ZoneLocation::Hand(me())).len();
    let p1_hand_before = engine2.state.zones.list(ZoneLocation::Hand(them())).len();

    cast_from_hand(&mut engine2, me(), M4);
    engine2
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![stolen_bear],
            },
        )
        .unwrap();
    settle(&mut engine2, me());

    assert_eq!(
        engine2.state.zones.list(ZoneLocation::Hand(me())).len(),
        p0_hand_before - 1,
        "controller P0 must NOT draw from RememberedOwner",
    );
    assert_eq!(
        engine2.state.zones.list(ZoneLocation::Hand(them())).len(),
        p1_hand_before + 1,
        "owner P1 must draw 1 card from RememberedOwner",
    );
}

#[test]
fn filter_blocked_by_remembered_matches_only_creatures_blocked_by_captured_blocker() {
    static BLOCKED_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::BlockedByRemembered]);
    let attacker_def = card(
        M5,
        creature_face("Attacker", "{0}", 3, 3),
        KeywordSet::HASTE,
        &[],
    );
    let blocker_def = card(
        M6,
        creature_face("Blocker", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    static RIDE_DOWN_AB: &[AbilityDef] = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
            then: &[Effect::ModifyFilter {
                filter: &BLOCKED_CREATURE,
                controlled_by: None,
                modifier: Modifier::AddKeyword(KeywordSet::TRAMPLE),
                duration: Duration::UntilEndOfTurn,
            }],
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let ride_down_def = card(
        M7,
        face("RideDownShape", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        RIDE_DOWN_AB,
    );

    let mut engine = bench_main(
        106,
        vec![attacker_def, blocker_def, ride_down_def],
        [Seat::with(&[M5, M5]).holding(&[M7]), Seat::with(&[M6])],
    );
    let attackers = objects(&engine, ZoneLocation::Battlefield, M5);
    assert_eq!(attackers.len(), 2);
    let blocker = the(&engine, ZoneLocation::Battlefield, M6);

    // Advance to ChooseAttackers and attack with both attackers.
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: attackers
                    .iter()
                    .map(|&id| (id, baylee_core::ids::Defender::Player(them())))
                    .collect(),
            },
        )
        .unwrap();

    // Advance to ChooseBlockers and block ONLY attackers[0].
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            them(),
            PlayerAction::DeclareBlockers {
                blockers: vec![(blocker, attackers[0])],
            },
        )
        .unwrap();

    // Wait for P0 priority in DeclareBlockers and cast RideDownShape on blocker!
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    cast_from_hand(&mut engine, me(), M7);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![blocker],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    engine.state.refresh_characteristics();

    assert!(
        engine
            .state
            .object(attackers[0])
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::TRAMPLE),
        "attacker blocked by the remembered destroyed blocker must gain trample",
    );
    assert!(
        !engine
            .state
            .object(attackers[1])
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::TRAMPLE),
        "unblocked attacker must NOT gain trample",
    );
}
