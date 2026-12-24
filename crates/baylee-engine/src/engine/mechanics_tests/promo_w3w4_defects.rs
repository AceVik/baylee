//! Regression tests for Wave 3 & Wave 4 engine defects:
//! 1. `Effect::DealDamageEach` resolution-aware filter (`TargetPlayerOrController`, *Chandra, Pyrogenius* / *Chandra's Fury*)
//! 2. `Effect::DiscardMatching` resolution-aware filter (`CmcEqualsAmount(EventManaValue)`, *Infernal Kirin*)
//! 3. `Effect::TapAll` resolution-aware filter (`ControlledBy(DamagedPlayer)`, *Nature's Will*)
//! 4. `Effect::CreateTokenCopy` untargeted `Filter::AttachedToBySource` + attachment LKI (*Followed Footsteps*)
//! 5. `Effect::PutFromHandOnTopFor` multi-player `PlayerRel::EachPlayer` APNAP sequencing (*Sadistic Augermage*)
//! 6. `RuleContext::event_mana_value` on trigger target selection & stack legality recheck (*Skyfire Kirin*)
//! 7. `Effect::CreateTokenCopy` battlefield target LKI after `Effect::exile` + departed `Layer::Copy` (*Nemesis Trap*)
#![allow(clippy::too_many_lines)]

use super::*;
use baylee_cards_dsl::prelude::{spell, triggered};
use baylee_cards_dsl::{
    Amount, CopyCleanup, Duration, Effect, Filter, KeywordSet, Modifier, PlayerRel, StepKind,
    TargetReq, TargetSpec, Trigger,
};
use baylee_core::ids::Defender;
use baylee_core::mana::ManaColor;
use baylee_core::types::TypeSet;

const BASE: u32 = 19_400;

fn refresh_offer(engine: &mut Bench) {
    if let Pending::Priority { player, .. } = engine.pending().clone() {
        engine.pending = Pending::Priority {
            player,
            legal: Box::new(engine.compute_legal(player)),
        };
    }
}

fn add_pool(engine: &mut Bench, player: PlayerId, color: ManaColor, amount: u32) {
    engine.state.players[usize::from(player.get())]
        .mana_pool
        .add(color, amount);
    refresh_offer(engine);
}

#[test]
fn deal_damage_each_resolves_target_player_or_controller() {
    static SPLASH_FILTER: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::ControlledBy(PlayerRel::TargetPlayerOrController),
    ]);
    static BLAST: [AbilityDef; 1] = [spell!(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(4),
                target: TargetSpec::PlayerOrObject(&Filter::PLANESWALKER)
            },
            Effect::DealDamageEach {
                amount: Amount::Fixed(2),
                filter: &SPLASH_FILTER
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::PlayerOrObject(
            &Filter::PLANESWALKER
        )))
    )];

    let blast = card(
        BASE + 1,
        face("Splash Blast", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        &BLAST,
    );
    let my_bear = card(
        BASE + 2,
        creature_face("My Bear", "{1}{G}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let opp_elf = card(
        BASE + 3,
        creature_face("Opp Elf", "{G}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let opp_wall = card(
        BASE + 4,
        creature_face("Opp Wall", "{2}", 0, 5),
        KeywordSet::EMPTY,
        &[],
    );

    let mut engine = bench(
        1,
        vec![blast, my_bear, opp_elf, opp_wall],
        [
            Seat::with(&[BASE + 2]).holding(&[BASE + 1]),
            Seat::with(&[BASE + 3, BASE + 4]),
        ],
    );
    to_main(&mut engine, me());
    let spell_id = the(&engine, ZoneLocation::Hand(me()), BASE + 1);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell_id })
        .expect("cast splash blast");
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .expect("target opponent");
    settle(&mut engine, me());

    assert_eq!(life(&engine, them()), 16, "opponent takes 4 damage");
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(them()), BASE + 3).len(),
        1,
        "opponent's 2/2 creature dies to 2 splash damage"
    );
    let wall_id = the(&engine, ZoneLocation::Battlefield, BASE + 4);
    assert_eq!(
        engine.state().object(wall_id).unwrap().damage,
        2,
        "opponent's 0/5 takes 2 splash damage"
    );
    let bear_id = the(&engine, ZoneLocation::Battlefield, BASE + 2);
    assert_eq!(
        engine.state().object(bear_id).unwrap().damage,
        0,
        "controller's own creature must not be damaged"
    );
}

#[test]
fn discard_matching_resolves_event_mana_value() {
    static DISCARD_FILTER: Filter = Filter::CmcEqualsAmount(&Amount::EventManaValue);
    static KIRIN_AB: [AbilityDef; 1] = [triggered!(
        Trigger::SpellCast(&Filter::ControlledByYou),
        &[Effect::DiscardMatching {
            who: PlayerRel::Chosen,
            filter: &DISCARD_FILTER
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )];
    static NOOP_SPELL: [AbilityDef; 1] = [spell!(&[])];

    let kirin = card(
        BASE + 10,
        creature_face("Test Kirin", "{2}{B}{B}", 3, 3),
        KeywordSet::EMPTY,
        &KIRIN_AB,
    );
    let cast_mv3 = card(
        BASE + 11,
        face("MV3 Spell", "{3}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        &NOOP_SPELL,
    );
    let opp_mv3 = card(
        BASE + 12,
        creature_face("Opp MV3", "{2}{G}", 3, 3),
        KeywordSet::EMPTY,
        &[],
    );
    let opp_mv2 = card(
        BASE + 13,
        creature_face("Opp MV2", "{1}{G}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );

    let mut engine = bench(
        2,
        vec![kirin, cast_mv3, opp_mv3, opp_mv2],
        [
            Seat::with(&[BASE + 10]).holding(&[BASE + 11]),
            Seat::default().holding(&[BASE + 12, BASE + 13]),
        ],
    );
    to_main(&mut engine, me());
    add_pool(&mut engine, me(), ManaColor::Colorless, 3);
    let spell_id = the(&engine, ZoneLocation::Hand(me()), BASE + 11);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell_id })
        .expect("cast MV3 spell");
    // Choose opponent for trigger target
    assert!(matches!(engine.pending(), Pending::ChooseTargets { .. }));
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .expect("target opponent for discard trigger");
    settle(&mut engine, me());

    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(them()), BASE + 12).len(),
        1,
        "opponent's MV 3 card must be discarded"
    );
    assert_eq!(
        objects(&engine, ZoneLocation::Hand(them()), BASE + 13).len(),
        1,
        "opponent's MV 2 card must remain in hand"
    );
}

#[test]
fn tap_all_resolves_damaged_player_filter() {
    static OPP_LANDS: Filter =
        Filter::And(&[Filter::LAND, Filter::ControlledBy(PlayerRel::DamagedPlayer)]);
    static WILL_AB: [AbilityDef; 1] = [triggered!(
        Trigger::OneOrMoreDealCombatDamageToPlayer(&Filter::YOUR_CREATURE),
        &[Effect::TapAll { filter: &OPP_LANDS }]
    )];

    let will = card(
        BASE + 20,
        face("Test Will", "{2}{G}{G}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        &WILL_AB,
    );
    let attacker = card(
        BASE + 21,
        creature_face("Hasty Attacker", "{R}", 2, 2),
        KeywordSet::HASTE,
        &[],
    );
    let my_land = card(BASE + 22, land_face("My Land"), KeywordSet::EMPTY, &[]);
    let opp_land = card(BASE + 23, land_face("Opp Land"), KeywordSet::EMPTY, &[]);

    let mut engine = bench(
        3,
        vec![will, attacker, my_land, opp_land],
        [
            Seat::with(&[BASE + 20, BASE + 21, BASE + 22]),
            Seat::with(&[BASE + 23]),
        ],
    );
    // Advance to DeclareAttackers
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let atk_id = the(&engine, ZoneLocation::Battlefield, BASE + 21);
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(atk_id, Defender::Player(them()))],
            },
        )
        .expect("attack opponent");
    // Advance through combat to SecondMain
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::Main)
            && e.state().turn.phase == Phase::SecondMain
    });

    let opp_land_id = the(&engine, ZoneLocation::Battlefield, BASE + 23);
    let my_land_id = the(&engine, ZoneLocation::Battlefield, BASE + 22);
    assert!(
        engine
            .state()
            .object(opp_land_id)
            .unwrap()
            .status
            .contains(crate::object::Status::TAPPED),
        "damaged player's land must be tapped"
    );
    assert!(
        !engine
            .state()
            .object(my_land_id)
            .unwrap()
            .status
            .contains(crate::object::Status::TAPPED),
        "attacker controller's land must stay untapped"
    );
}

#[test]
fn create_token_copy_untargeted_attached_to_by_source() {
    static AURA_AB: [AbilityDef; 2] = [
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::CreateTokenCopy {
                target: TargetSpec::Object(&Filter::AttachedToBySource),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None,
            }]
        ),
    ];

    let aura = card(
        BASE + 30,
        FaceDef {
            subtypes: &[baylee_core::generated::subtypes::enchantment::AURA],
            ..face("Copy Aura", "{0}", TypeSet::ENCHANTMENT)
        },
        KeywordSet::EMPTY,
        &AURA_AB,
    );
    let host = card(
        BASE + 31,
        creature_face("Host Beast", "{3}{G}", 4, 4),
        KeywordSet::EMPTY,
        &[],
    );

    let mut engine = bench(
        4,
        vec![aura, host],
        [
            Seat::with(&[BASE + 31]).holding(&[BASE + 30]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let aura_id = the(&engine, ZoneLocation::Hand(me()), BASE + 30);
    let host_id = the(&engine, ZoneLocation::Battlefield, BASE + 31);
    engine
        .apply(me(), PlayerAction::CastSpell { card: aura_id })
        .expect("cast aura");
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![host_id],
                players: vec![],
            },
        )
        .expect("target host");
    settle(&mut engine, me());

    // Advance to our next upkeep (turn 3) and settle trigger
    walk_until(&mut engine, |e| {
        e.state().turn.number >= 3 && holds_priority_in(e, me(), crate::turn::Step::Main)
    });

    let copies: Vec<_> = engine
        .state()
        .battlefield_seen()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                !o.is_card()
                    && o.controller == me()
                    && o.characteristics().power == Some(4)
                    && o.characteristics().toughness == Some(4)
            })
        })
        .collect();
    assert_eq!(
        copies.len(),
        1,
        "upkeep trigger must create a 4/4 token copy of the enchanted creature"
    );
}

#[test]
fn put_from_hand_on_top_for_each_player_prompts_both_players() {
    static TOP_AB: [AbilityDef; 1] = [free(
        &[Effect::PutFromHandOnTopFor {
            player: PlayerRel::EachPlayer,
            count: 1,
        }],
        None,
    )];

    let source = card(
        BASE + 40,
        creature_face("Auger", "{2}{B}", 3, 1),
        KeywordSet::EMPTY,
        &TOP_AB,
    );
    let p0_a = card(
        BASE + 41,
        creature_face("P0 A", "{G}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );
    let p0_b = card(
        BASE + 42,
        creature_face("P0 B", "{G}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );
    let p1_a = card(
        BASE + 43,
        creature_face("P1 A", "{G}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );
    let p1_b = card(
        BASE + 44,
        creature_face("P1 B", "{G}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );

    let mut engine = bench(
        5,
        vec![source, p0_a, p0_b, p1_a, p1_b],
        [
            Seat::with(&[BASE + 40]).holding(&[BASE + 41, BASE + 42]),
            Seat::default().holding(&[BASE + 43, BASE + 44]),
        ],
    );
    to_main(&mut engine, me());
    let src_id = the(&engine, ZoneLocation::Battlefield, BASE + 40);
    let p0_pick = the(&engine, ZoneLocation::Hand(me()), BASE + 41);
    let p1_pick = the(&engine, ZoneLocation::Hand(them()), BASE + 43);

    activate(&mut engine, me(), src_id, 0);
    // Pass priority so the ability resolves and prompts player 0
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![p0_pick],
            },
        )
        .expect("p0 chooses card for top of library");

    // Next it must prompt player 1 (non-active player)!
    assert!(
        matches!(engine.pending(), Pending::ChooseCards { player, .. } if *player == them()),
        "expected ChooseCards for opponent after active player, got {:?}",
        engine.pending()
    );
    engine
        .apply(
            them(),
            PlayerAction::ChooseObjects {
                objects: vec![p1_pick],
            },
        )
        .expect("p1 chooses card for top of library");
    settle(&mut engine, me());

    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(me()))
            .last()
            .copied(),
        Some(p0_pick),
        "p0's chosen card must be on top of p0's library"
    );
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(them()))
            .last()
            .copied(),
        Some(p1_pick),
        "p1's chosen card must be on top of p1's library"
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(me())).len(), 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(them())).len(),
        1
    );
}

#[test]
fn trigger_target_options_and_recheck_use_event_mana_value() {
    static TARGET_MV: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::CmcEqualsAmount(&Amount::EventManaValue),
    ]);
    static SKYFIRE_AB: [AbilityDef; 1] = [triggered!(
        Trigger::SpellCast(&Filter::ControlledByYou),
        &[Effect::continuous(
            &Filter::This,
            Modifier::GainControl,
            Duration::UntilEndOfTurn
        )],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET_MV)))
    )];
    static NOOP_SPELL: [AbilityDef; 1] = [spell!(&[])];

    let kirin = card(
        BASE + 50,
        creature_face("Test Skyfire", "{2}{R}{R}", 3, 3),
        KeywordSet::EMPTY,
        &SKYFIRE_AB,
    );
    let mv3_spell = card(
        BASE + 51,
        face("MV3 Cast", "{3}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        &NOOP_SPELL,
    );
    let opp_mv3 = card(
        BASE + 52,
        creature_face("Opp MV3", "{2}{G}", 3, 3),
        KeywordSet::EMPTY,
        &[],
    );
    let opp_mv2 = card(
        BASE + 53,
        creature_face("Opp MV2", "{1}{G}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    );
    let opp_mv0 = card(
        BASE + 54,
        creature_face("Opp MV0", "{0}", 0, 2),
        KeywordSet::EMPTY,
        &[],
    );

    let mut engine = bench(
        6,
        vec![kirin, mv3_spell, opp_mv3, opp_mv2, opp_mv0],
        [
            Seat::with(&[BASE + 50]).holding(&[BASE + 51]),
            Seat::with(&[BASE + 52, BASE + 53, BASE + 54]),
        ],
    );
    to_main(&mut engine, me());
    add_pool(&mut engine, me(), ManaColor::Colorless, 3);
    let spell_id = the(&engine, ZoneLocation::Hand(me()), BASE + 51);
    let mv3_id = the(&engine, ZoneLocation::Battlefield, BASE + 52);
    let mv2_id = the(&engine, ZoneLocation::Battlefield, BASE + 53);
    let mv0_id = the(&engine, ZoneLocation::Battlefield, BASE + 54);

    engine
        .apply(me(), PlayerAction::CastSpell { card: spell_id })
        .expect("cast MV3 spell");

    let Pending::ChooseTargets {
        options: ref opts, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected ChooseTargets for Skyfire trigger, got {:?}",
            engine.pending()
        );
    };
    assert!(
        opts.contains(&mv3_id),
        "MV 3 creature must be offered as legal target: {opts:?}"
    );
    assert!(
        !opts.contains(&mv2_id),
        "MV 2 creature must NOT be offered: {opts:?}"
    );
    assert!(
        !opts.contains(&mv0_id),
        "MV 0 creature must NOT be offered: {opts:?}"
    );

    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![mv3_id],
                players: vec![],
            },
        )
        .expect("target MV3 creature");
    settle(&mut engine, me());

    assert_eq!(
        engine.state().object(mv3_id).unwrap().controller,
        me(),
        "resolution target recheck must keep MV 3 target legal and gain control of it"
    );
}

#[test]
fn exile_then_create_token_copy_preserves_battlefield_copy_lki() {
    static TRAP_AB: [AbilityDef; 1] = [spell!(
        &[
            Effect::exile(TargetSpec::Object(&Filter::ATTACKING_CREATURE)),
            Effect::CreateTokenCopy {
                target: TargetSpec::Object(&Filter::ATTACKING_CREATURE),
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None,
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ATTACKING_CREATURE
        )))
    )];
    static TEMP_COPY_AB: [AbilityDef; 1] = [free(
        &[Effect::BecomeCopy {
            subject: baylee_cards_dsl::TargetSlot::This,
            subject_filter: None,
            original: TargetSpec::Object(&Filter::CREATURE),
            original_is_second_target: false,
            until_eot: true,
            mods: &[],
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    )];

    let trap = card(
        BASE + 60,
        face("Exile Copy Trap", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        &TRAP_AB,
    );
    let shapeshifter = card(
        BASE + 61,
        creature_face("Temp Mimic", "{2}", 1, 1),
        KeywordSet::HASTE,
        &TEMP_COPY_AB,
    );
    let giant = card(
        BASE + 62,
        creature_face("Big Giant", "{4}{G}", 5, 6),
        KeywordSet::EMPTY,
        &[],
    );

    let mut engine = bench(
        7,
        vec![trap, shapeshifter, giant],
        [
            Seat::with(&[BASE + 61, BASE + 62]),
            Seat::default().holding(&[BASE + 60]),
        ],
    );
    to_main(&mut engine, me());
    let mimic_id = the(&engine, ZoneLocation::Battlefield, BASE + 61);
    let giant_id = the(&engine, ZoneLocation::Battlefield, BASE + 62);

    // Turn the 1/1 mimic into a temporary Layer 1 copy of the 5/6 giant until EOT
    activate(&mut engine, me(), mimic_id, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![giant_id],
                players: vec![],
            },
        )
        .expect("copy giant");
    settle(&mut engine, me());
    assert_eq!(
        engine
            .state()
            .object(mimic_id)
            .unwrap()
            .characteristics()
            .power,
        Some(5)
    );

    // Attack with the mimic (now copying the 5/6 giant)
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(mimic_id, Defender::Player(them()))],
            },
        )
        .expect("attack with mimic");

    // Pass priority to defender in DeclareAttackers so defender can cast Exile Copy Trap
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
    );
    let trap_id = the(&engine, ZoneLocation::Hand(them()), BASE + 60);
    engine
        .apply(them(), PlayerAction::CastSpell { card: trap_id })
        .expect("cast trap");
    engine
        .apply(
            them(),
            PlayerAction::ChooseTargets {
                objects: vec![mimic_id],
                players: vec![],
            },
        )
        .expect("target attacking mimic");
    settle(&mut engine, me());

    assert_eq!(
        engine.state().object(mimic_id).unwrap().zone,
        Zone::Exile,
        "attacking mimic must be exiled"
    );
    let tokens: Vec<_> = engine
        .state()
        .battlefield_seen()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| !o.is_card() && o.controller == them())
        })
        .collect();
    assert_eq!(tokens.len(), 1, "defender must get one token copy");
    let tok = engine.state().object(tokens[0]).unwrap();
    assert_eq!(
        (tok.characteristics().power, tok.characteristics().toughness),
        (Some(5), Some(6)),
        "token copy must copy the exiled mimic's battlefield Layer 1 copy values (5/6), not its exiled base (1/1)"
    );
}

#[test]
fn take_extra_turn_grants_turn_to_targeted_player() {
    static TARGET_EXTRA: [AbilityDef; 1] = [spell!(
        &[Effect::TakeExtraTurn],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )];

    let warp = card(
        BASE + 70,
        face("Target Warp", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        &TARGET_EXTRA,
    );
    let mut engine = bench(
        8,
        vec![warp],
        [Seat::default().holding(&[BASE + 70]), Seat::default()],
    );
    to_main(&mut engine, me());
    let spell_id = the(&engine, ZoneLocation::Hand(me()), BASE + 70);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell_id })
        .expect("cast target warp");
    engine
        .apply(me(), PlayerAction::ChoosePlayer(them()))
        .expect("target opponent");
    settle(&mut engine, me());

    assert_eq!(
        engine.state().extra_turns.front().copied(),
        Some(them()),
        "targeted player (opponent) must receive the extra turn, not the spell's controller"
    );
}

#[test]
fn self_resuspending_spell_ticks_down_and_recasts_per_cr_702_62b() {
    static RESUSPEND_AB: [AbilityDef; 2] = [
        AbilityDef::Suspend {
            counters: 2,
            cost: baylee_core::mana::ManaCost::ZERO,
        },
        spell!(
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(2),
                    target: TargetSpec::AnyPlayer
                },
                Effect::ExileSourceWithCounters {
                    kind: baylee_cards_dsl::CounterKind::Time,
                    n: 2
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
        ),
    ];

    let arc = card(
        BASE + 80,
        face("Resuspend Arc", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        &RESUSPEND_AB,
    );
    let mut engine = bench_at(
        0,
        9,
        vec![arc],
        [Seat::default().holding(&[BASE + 80]), Seat::default()],
    );
    to_main(&mut engine, me());
    let arc_id = the(&engine, ZoneLocation::Hand(me()), BASE + 80);

    // Cast normally from hand (NOT via PlayerAction::Suspend -> no Rider::Suspend).
    engine
        .apply(me(), PlayerAction::CastSpell { card: arc_id })
        .expect("cast resuspend arc");
    engine
        .apply(me(), PlayerAction::ChoosePlayer(them()))
        .expect("target opponent");
    settle(&mut engine, me());

    assert_eq!(life(&engine, them()), 18, "first cast deals 2 damage");
    assert_eq!(engine.state().object(arc_id).unwrap().zone, Zone::Exile);
    assert_eq!(
        engine
            .state()
            .object(arc_id)
            .unwrap()
            .counters
            .get(baylee_cards_dsl::CounterKind::Time),
        2
    );

    // Next own upkeep (turn 3): 2 -> 1 time counter.
    walk_until(&mut engine, |e| {
        e.state().turn.number >= 3 && holds_priority_in(e, me(), crate::turn::Step::Main)
    });
    assert_eq!(
        engine
            .state()
            .object(arc_id)
            .unwrap()
            .counters
            .get(baylee_cards_dsl::CounterKind::Time),
        1,
        "upkeep must remove a time counter from card in exile with printed Suspend"
    );

    // Following own upkeep (turn 5): 1 -> 0 time counters -> free cast from exile!
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChoosePlayer { player, .. } if *player == me()),
    );
    engine
        .apply(me(), PlayerAction::ChoosePlayer(them()))
        .expect("choose target for free recast from suspend");
    settle(&mut engine, me());

    assert_eq!(
        life(&engine, them()),
        16,
        "recast from suspend deals another 2 damage"
    );
    assert_eq!(engine.state().object(arc_id).unwrap().zone, Zone::Exile);
    assert_eq!(
        engine
            .state()
            .object(arc_id)
            .unwrap()
            .counters
            .get(baylee_cards_dsl::CounterKind::Time),
        2,
        "recast exiles itself again with 2 fresh time counters"
    );
}
