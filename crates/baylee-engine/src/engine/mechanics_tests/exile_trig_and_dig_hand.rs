//! Mechanics tests for:
//! 1. `Trigger::ExiledFromBattlefield(_)` and `Trigger::DiesOrExiled(_)`
//!    looking back in time (`CR 603.10a`) — self-exile, simultaneous mass-exile,
//!    last-known power/counters, and Aura `departure_hit`.
//! 2. `PeekRestDest::Hand` in `Effect::PeekAndReveal` — optional exile+plot
//!    with rest to hand (*Make Your Own Luck*), pick-any permanents to
//!    battlefield with rest to hand (*Genesis Ultimatum*), and reveal-all lands
//!    auto-resolve (*Nissa, Nature's Artisan*).

use super::*;
use crate::object::Rider;
use crate::zone::Zone;
use baylee_cards_dsl::{
    AbilityDef, Amount, CounterKind, Duration, Effect, Filter, KeywordSet, MoveSubject,
    PeekPickDest, PeekRestDest, PlayerRel, TargetReq, TargetSpec, Trigger, spell, triggered,
};

const WATCHER_SELF_EXILE: u32 = 98_100;
const WATCHER_ARTIFACT_EXILE: u32 = 98_101;
const WATCHER_DIES_OR_EXILED: u32 = 98_102;
const POWER_GATE_EXILE: u32 = 98_103;
const GHOSTFORM_AURA: u32 = 98_104;
const ARTIFACT_DUMMY: u32 = 98_105;
const EXILE_TARGET_SPELL: u32 = 98_106;
const EXILE_ALL_SPELL: u32 = 98_107;
const DESTROY_TARGET_SPELL: u32 = 98_108;
const BOUNCE_TARGET_SPELL: u32 = 98_109;
const MAKE_YOUR_OWN_LUCK_SPELL: u32 = 98_110;
const ULTIMATUM_SPELL: u32 = 98_111;
const NISSA_DIG_SPELL: u32 = 98_112;
const BIG_BEAST: u32 = 98_113;
const SMALL_BEAR: u32 = 98_114;
const FILLER_INSTANT: u32 = 98_115;
const FILLER_LAND: u32 = 98_116;

fn exile_target_spell_card() -> &'static CardDef {
    static AB: &[AbilityDef] = &[spell!(
        &[Effect::exile(TargetSpec::Object(&Filter::Any))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
    )];
    card(
        EXILE_TARGET_SPELL,
        face("Exile Target", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        AB,
    )
}

fn exile_all_spell_card() -> &'static CardDef {
    static AB: &[AbilityDef] = &[spell!(&[Effect::ExileAll {
        filter: &Filter::Any,
        linked: false,
    }])];
    card(
        EXILE_ALL_SPELL,
        face("Mass Exile", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        AB,
    )
}

fn destroy_target_spell_card() -> &'static CardDef {
    static AB: &[AbilityDef] = &[spell!(
        &[Effect::destroy(TargetSpec::Object(&Filter::Any))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
    )];
    card(
        DESTROY_TARGET_SPELL,
        face("Destroy Target", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        AB,
    )
}

fn bounce_target_spell_card() -> &'static CardDef {
    static AB: &[AbilityDef] = &[spell!(
        &[Effect::bounce(TargetSpec::Object(&Filter::Any))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
    )];
    card(
        BOUNCE_TARGET_SPELL,
        face("Bounce Target", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        AB,
    )
}

fn cast_from_hand(engine: &mut Bench, seat: PlayerId, idx: u32) -> ObjectId {
    let found = objects(engine, ZoneLocation::Hand(seat), idx);
    assert!(!found.is_empty(), "expected card {idx} in {seat:?}'s hand");
    let id = found[0];
    let (player, legal) = offer(engine);
    assert_eq!(player, seat);
    assert!(
        legal.castable.contains(&id),
        "expected {idx} ({id:?}) in legal spells: {:?}",
        legal.castable
    );
    engine
        .apply(seat, PlayerAction::CastSpell { card: id })
        .expect("cast spell");
    id
}

fn choose_one_target(engine: &mut Bench, seat: PlayerId, target: ObjectId) {
    let Pending::ChooseTargets {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(player, seat);
    assert!(options.contains(&target), "{target:?} not in {options:?}");
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("choose target");
}

fn pass_until_choose_cards(engine: &mut Bench) {
    for _ in 0..20 {
        if matches!(engine.pending(), Pending::ChooseCards { .. }) {
            return;
        }
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!(
                "expected Priority or ChooseCards, got {:?}",
                engine.pending()
            );
        };
        engine
            .apply(player, PlayerAction::PassPriority)
            .expect("pass priority");
    }
    panic!("did not reach ChooseCards: {:?}", engine.pending());
}

fn stack_library_top(engine: &mut Bench, seat: PlayerId, bottom_to_top: &[u32]) {
    for &idx in bottom_to_top {
        let found = objects(engine, ZoneLocation::Hand(seat), idx);
        assert!(!found.is_empty(), "expected {idx} in hand to stack");
        let id = found[0];
        engine
            .state
            .move_object(
                id,
                ZoneLocation::Library(seat),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
    }
}

/// `Trigger::ExiledFromBattlefield` looks back (`CR 603.10a`) so both self-exile
/// and simultaneous mass-exile fire for the departing permanent and its peers.
#[test]
fn exiled_from_battlefield_looks_back_on_self_and_mass_exile() {
    static SELF_EXILE_AB: &[AbilityDef] = &[triggered!(
        Trigger::ExiledFromBattlefield(&Filter::This),
        &[Effect::GainLife {
            amount: Amount::Fixed(3),
        }]
    )];
    static ART_EXILE_AB: &[AbilityDef] = &[triggered!(
        Trigger::ExiledFromBattlefield(&Filter::ARTIFACT),
        &[Effect::GainLife {
            amount: Amount::Fixed(2),
        }]
    )];

    let cards = vec![
        card(
            WATCHER_SELF_EXILE,
            creature_face("Self Exile Watcher", "{0}", 2, 2),
            KeywordSet::EMPTY,
            SELF_EXILE_AB,
        ),
        card(
            WATCHER_ARTIFACT_EXILE,
            face("Artifact Exile Watcher", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            ART_EXILE_AB,
        ),
        card(
            ARTIFACT_DUMMY,
            face("Relic", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
        exile_target_spell_card(),
        exile_all_spell_card(),
    ];

    let mut engine = bench(
        98_101,
        cards,
        [
            Seat::with(&[
                WATCHER_SELF_EXILE,
                WATCHER_ARTIFACT_EXILE,
                ARTIFACT_DUMMY,
                ARTIFACT_DUMMY,
            ])
            .holding(&[EXILE_TARGET_SPELL, EXILE_ALL_SPELL])
            .at(20),
            Seat::default().at(20),
        ],
    );
    to_main(&mut engine, me());

    let self_watcher = the(&engine, ZoneLocation::Battlefield, WATCHER_SELF_EXILE);
    let life_before = life(&engine, me());

    // 1. Self-exile fires `Trigger::ExiledFromBattlefield(&Filter::This)` (+3 life).
    cast_from_hand(&mut engine, me(), EXILE_TARGET_SPELL);
    choose_one_target(&mut engine, me(), self_watcher);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life_before + 3,
        "self-exile must look back and fire"
    );

    // 2. Simultaneous mass exile removes watcher + 2 peer artifacts -> 3 triggers (+6 life).
    cast_from_hand(&mut engine, me(), EXILE_ALL_SPELL);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life_before + 3 + 6,
        "simultaneous mass-exile must fire for watcher itself and both peer artifacts (3 * 2 = 6)"
    );
}

/// `Trigger::DiesOrExiled` checks last-known projected power and counters (`CR 603.10a`)
/// like *Syr Vondam, Sunstar Exemplar* (`Card.Self+powerGE4`).
#[test]
fn dies_or_exiled_looks_back_at_last_known_power_and_counters() {
    static SELF_GE4: Filter = Filter::And(&[Filter::This, Filter::PowerAtLeast(4)]);
    static AB: &[AbilityDef] = &[triggered!(
        Trigger::DiesOrExiled(&SELF_GE4),
        &[Effect::GainLife {
            amount: Amount::Fixed(5),
        }]
    )];

    let cards = vec![
        card(
            POWER_GATE_EXILE,
            creature_face("Exemplar", "{0}", 2, 2),
            KeywordSet::EMPTY,
            AB,
        ),
        exile_target_spell_card(),
        destroy_target_spell_card(),
    ];

    let mut engine = bench(
        98_102,
        cards,
        [
            Seat::with(&[POWER_GATE_EXILE, POWER_GATE_EXILE, POWER_GATE_EXILE])
                .holding(&[EXILE_TARGET_SPELL, EXILE_TARGET_SPELL, DESTROY_TARGET_SPELL])
                .at(20),
            Seat::default().at(20),
        ],
    );
    to_main(&mut engine, me());

    let all = objects(&engine, ZoneLocation::Battlefield, POWER_GATE_EXILE);
    assert_eq!(all.len(), 3);
    let (unbuffed, buffed_exile, buffed_die) = (all[0], all[1], all[2]);

    for id in [buffed_exile, buffed_die] {
        engine
            .state
            .object_mut(id)
            .unwrap()
            .counters
            .add(CounterKind::P1P1, 2);
    }
    engine.state.invalidate_projections();

    let life0 = life(&engine, me());

    // Exiling unbuffed 2/2 must NOT trigger.
    cast_from_hand(&mut engine, me(), EXILE_TARGET_SPELL);
    choose_one_target(&mut engine, me(), unbuffed);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life0,
        "unbuffed 2/2 exiled must not fire powerGE4 trigger"
    );

    // Exiling buffed 4/4 MUST trigger via last-known counters (+5 life).
    cast_from_hand(&mut engine, me(), EXILE_TARGET_SPELL);
    choose_one_target(&mut engine, me(), buffed_exile);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life0 + 5,
        "buffed 4/4 exiled must fire via LKI"
    );

    // Destroying buffed 4/4 MUST also trigger (+5 life).
    cast_from_hand(&mut engine, me(), DESTROY_TARGET_SPELL);
    choose_one_target(&mut engine, me(), buffed_die);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life0 + 10,
        "buffed 4/4 dying must also fire"
    );
}

/// `Trigger::DiesOrExiled` fires on graveyard and exile departures, and NOT on bounce.
#[test]
fn dies_or_exiled_fires_for_dies_and_exile_but_not_bounce() {
    static AB: &[AbilityDef] = &[triggered!(
        Trigger::DiesOrExiled(&Filter::ARTIFACT),
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }]
    )];

    let cards = vec![
        card(
            WATCHER_DIES_OR_EXILED,
            creature_face("Harbinger", "{0}", 1, 1),
            KeywordSet::EMPTY,
            AB,
        ),
        card(
            ARTIFACT_DUMMY,
            face("Relic", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
        destroy_target_spell_card(),
        exile_target_spell_card(),
        bounce_target_spell_card(),
    ];

    let mut engine = bench(
        98_103,
        cards,
        [
            Seat::with(&[
                WATCHER_DIES_OR_EXILED,
                ARTIFACT_DUMMY,
                ARTIFACT_DUMMY,
                ARTIFACT_DUMMY,
            ])
            .holding(&[
                BOUNCE_TARGET_SPELL,
                DESTROY_TARGET_SPELL,
                EXILE_TARGET_SPELL,
            ])
            .at(20),
            Seat::default().at(20),
        ],
    );
    to_main(&mut engine, me());

    let arts = objects(&engine, ZoneLocation::Battlefield, ARTIFACT_DUMMY);
    let life0 = life(&engine, me());

    // Bounce: must NOT trigger.
    cast_from_hand(&mut engine, me(), BOUNCE_TARGET_SPELL);
    choose_one_target(&mut engine, me(), arts[0]);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life0,
        "bounce to hand must not fire DiesOrExiled"
    );

    // Destroy -> graveyard: +1 life.
    cast_from_hand(&mut engine, me(), DESTROY_TARGET_SPELL);
    choose_one_target(&mut engine, me(), arts[1]);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life0 + 1,
        "dies must fire DiesOrExiled"
    );

    // Exile -> exile: +1 life.
    cast_from_hand(&mut engine, me(), EXILE_TARGET_SPELL);
    choose_one_target(&mut engine, me(), arts[2]);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        life0 + 2,
        "exile from battlefield must fire DiesOrExiled"
    );
}

/// Aura with `Trigger::DiesOrExiled(&Filter::AttachedToBySource)` (*Kaya's Ghostform*)
/// fires `departure_hit` when the enchanted creature dies OR is exiled.
#[test]
fn dies_or_exiled_attached_aura_triggers_on_both_dies_and_exile() {
    static AURA_AB: &[AbilityDef] = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::DiesOrExiled(&Filter::AttachedToBySource),
            &[Effect::MoveAndModify {
                subject: MoveSubject::Target(TargetSpec::EventObject),
                expected_origin: None,
                blink: false,
                owner_control: false,
                tapped: false,
                face: None,
                counters: None,
                modifiers: &[],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None,
            }]
        ),
    ];

    let aura_face = FaceDef {
        subtypes: &[baylee_core::generated::subtypes::enchantment::AURA],
        ..face("Ghostform", "{0}", TypeSet::ENCHANTMENT)
    };
    let cards = vec![
        card(GHOSTFORM_AURA, aura_face, KeywordSet::EMPTY, AURA_AB),
        card(
            SMALL_BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        exile_target_spell_card(),
        destroy_target_spell_card(),
    ];

    let mut engine = bench(
        98_104,
        cards,
        [
            Seat::with(&[SMALL_BEAR])
                .holding(&[
                    GHOSTFORM_AURA,
                    GHOSTFORM_AURA,
                    EXILE_TARGET_SPELL,
                    DESTROY_TARGET_SPELL,
                ])
                .at(20),
            Seat::default().at(20),
        ],
    );
    to_main(&mut engine, me());

    // Enchant bear with Ghostform, then EXILE bear -> bear returns to battlefield!
    let bear = the(&engine, ZoneLocation::Battlefield, SMALL_BEAR);
    cast_from_hand(&mut engine, me(), GHOSTFORM_AURA);
    choose_one_target(&mut engine, me(), bear);
    settle(&mut engine, me());

    cast_from_hand(&mut engine, me(), EXILE_TARGET_SPELL);
    choose_one_target(&mut engine, me(), bear);
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, SMALL_BEAR).len(),
        1,
        "Ghostform must return enchanted creature when exiled"
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(me()))
            .is_empty()
    );

    // Enchant returned bear again, then DESTROY bear -> bear returns to battlefield!
    let bear2 = the(&engine, ZoneLocation::Battlefield, SMALL_BEAR);
    cast_from_hand(&mut engine, me(), GHOSTFORM_AURA);
    choose_one_target(&mut engine, me(), bear2);
    settle(&mut engine, me());

    cast_from_hand(&mut engine, me(), DESTROY_TARGET_SPELL);
    choose_one_target(&mut engine, me(), bear2);
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, SMALL_BEAR).len(),
        1,
        "Ghostform must also return enchanted creature when destroyed"
    );
}

/// `PeekRestDest::Hand` on *Make Your Own Luck*: look at top 3, optionally exile
/// a nonland card (which becomes plotted via `if_picked`), put the rest into hand.
#[test]
#[allow(clippy::too_many_lines)]
fn peek_rest_dest_hand_make_your_own_luck_plots_chosen_and_hands_rest() {
    static LUCK_AB: &[AbilityDef] = &[spell!(&[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(3),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::NONLAND,
        min_pick: 0,
        max_pick: 1,
        picked: PeekPickDest::Exile,
        rest: PeekRestDest::Hand,
        if_picked: &[Effect::Plot {
            target: TargetSpec::EventObject,
        }],
    }])];

    let cards = vec![
        card(
            MAKE_YOUR_OWN_LUCK_SPELL,
            face("Make Your Own Luck", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            LUCK_AB,
        ),
        card(
            BIG_BEAST,
            creature_face("Big Beast", "{4}{G}", 5, 5),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            FILLER_INSTANT,
            face("Filler Instant", "{1}{U}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            FILLER_LAND,
            land_face("Filler Land"),
            KeywordSet::EMPTY,
            &[],
        ),
    ];

    // Case A: Choose Big Beast to exile & plot; Filler Land + Filler Instant go to hand.
    let mut engine = bench(
        98_105,
        cards.clone(),
        [
            Seat::default()
                .holding(&[
                    MAKE_YOUR_OWN_LUCK_SPELL,
                    BIG_BEAST,
                    FILLER_INSTANT,
                    FILLER_LAND,
                ])
                .at(20),
            Seat::default().at(20),
        ],
    );
    to_main(&mut engine, me());
    stack_library_top(&mut engine, me(), &[FILLER_LAND, FILLER_INSTANT, BIG_BEAST]);

    cast_from_hand(&mut engine, me(), MAKE_YOUR_OWN_LUCK_SPELL);
    pass_until_choose_cards(&mut engine);

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards");
    };
    assert_eq!(player, me());
    assert_eq!((min, max), (0, 1));
    assert_eq!(
        options.len(),
        2,
        "only the 2 nonland cards are eligible to exile/plot"
    );
    let beast_id = options
        .iter()
        .copied()
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index.get() == BIG_BEAST))
        })
        .expect("Big Beast offered");
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![beast_id],
            },
        )
        .expect("pick Big Beast to plot");
    settle(&mut engine, me());

    assert_eq!(engine.state().object(beast_id).unwrap().zone, Zone::Exile);
    assert!(
        engine
            .state()
            .object(beast_id)
            .unwrap()
            .riders
            .contains(&Rider::Plotted),
        "exiled card must become plotted"
    );
    assert_eq!(
        objects(&engine, ZoneLocation::Hand(me()), FILLER_INSTANT).len(),
        1,
        "unchosen nonland goes to hand"
    );
    assert_eq!(
        objects(&engine, ZoneLocation::Hand(me()), FILLER_LAND).len(),
        1,
        "unmatched land goes to hand"
    );

    // On a later turn, Big Beast is castable from exile without paying its mana cost!
    let turn0 = engine.state().turn.number;
    walk_until(&mut engine, |e| {
        e.state().turn.number > turn0 && holds_priority_in(e, me(), crate::turn::Step::Main)
    });
    let (_, legal) = offer(&engine);
    assert!(
        legal.castable.contains(&beast_id),
        "plotted card must be castable for free on a later turn: {:?}",
        legal.castable
    );
    engine
        .apply(me(), PlayerAction::CastSpell { card: beast_id })
        .expect("cast plotted card");
    settle(&mut engine, me());
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, BIG_BEAST).len(),
        1,
        "plotted Big Beast resolved onto battlefield"
    );

    // Case B: Decline to exile -> all 3 cards go to hand, nothing exiled.
    let mut engine2 = bench(
        98_106,
        cards,
        [
            Seat::default()
                .holding(&[
                    MAKE_YOUR_OWN_LUCK_SPELL,
                    BIG_BEAST,
                    FILLER_INSTANT,
                    FILLER_LAND,
                ])
                .at(20),
            Seat::default().at(20),
        ],
    );
    to_main(&mut engine2, me());
    stack_library_top(
        &mut engine2,
        me(),
        &[FILLER_LAND, FILLER_INSTANT, BIG_BEAST],
    );
    cast_from_hand(&mut engine2, me(), MAKE_YOUR_OWN_LUCK_SPELL);
    pass_until_choose_cards(&mut engine2);
    engine2
        .apply(me(), PlayerAction::ChooseObjects { objects: vec![] })
        .expect("decline optional exile");
    settle(&mut engine2, me());
    assert!(
        engine2
            .state()
            .zones
            .list(ZoneLocation::Exile(me()))
            .is_empty()
    );
    assert_eq!(
        objects(&engine2, ZoneLocation::Hand(me()), BIG_BEAST).len(),
        1
    );
    assert_eq!(
        objects(&engine2, ZoneLocation::Hand(me()), FILLER_INSTANT).len(),
        1
    );
    assert_eq!(
        objects(&engine2, ZoneLocation::Hand(me()), FILLER_LAND).len(),
        1
    );
}

/// `PeekRestDest::Hand` on *Genesis Ultimatum* (pick any permanents to battlefield,
/// rest to hand) and *Nissa, Nature's Artisan* (`reveal_all: true, min = max = u8::MAX`,
/// auto-resolving lands to battlefield and rest to hand).
#[test]
#[allow(clippy::too_many_lines)]
fn peek_rest_dest_hand_genesis_ultimatum_and_nissa_auto_resolve() {
    static PERM: Filter = Filter::HasType(
        TypeSet::ARTIFACT
            .union(TypeSet::BATTLE)
            .union(TypeSet::CREATURE)
            .union(TypeSet::ENCHANTMENT)
            .union(TypeSet::LAND)
            .union(TypeSet::PLANESWALKER),
    );
    static ULTIMATUM_AB: &[AbilityDef] = &[spell!(&[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(5),
        reveal_all: false,
        reveal_chosen: false,
        filter: &PERM,
        min_pick: 0,
        max_pick: u8::MAX,
        picked: PeekPickDest::Battlefield { tapped: false },
        rest: PeekRestDest::Hand,
        if_picked: &[],
    }])];
    static NISSA_AB: &[AbilityDef] = &[spell!(&[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(2),
        reveal_all: true,
        reveal_chosen: false,
        filter: &Filter::LAND,
        min_pick: u8::MAX,
        max_pick: u8::MAX,
        picked: PeekPickDest::Battlefield { tapped: false },
        rest: PeekRestDest::Hand,
        if_picked: &[],
    }])];

    let cards = vec![
        card(
            ULTIMATUM_SPELL,
            face("Ultimatum", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            ULTIMATUM_AB,
        ),
        card(
            NISSA_DIG_SPELL,
            face("Nissa Dig", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            NISSA_AB,
        ),
        card(
            BIG_BEAST,
            creature_face("Big Beast", "{4}{G}", 5, 5),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            SMALL_BEAR,
            creature_face("Small Bear", "{1}{G}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            FILLER_INSTANT,
            face("Filler Instant", "{1}{U}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            FILLER_LAND,
            land_face("Filler Land"),
            KeywordSet::EMPTY,
            &[],
        ),
    ];

    // 1. Genesis Ultimatum shape: pick Big Beast + Filler Land onto battlefield;
    //    leave Small Bear + 2 Filler Instants to go to hand.
    let mut engine = bench(
        98_107,
        cards.clone(),
        [
            Seat::default()
                .holding(&[
                    ULTIMATUM_SPELL,
                    BIG_BEAST,
                    SMALL_BEAR,
                    FILLER_LAND,
                    FILLER_INSTANT,
                    FILLER_INSTANT,
                ])
                .at(20),
            Seat::default().at(20),
        ],
    );
    to_main(&mut engine, me());
    stack_library_top(
        &mut engine,
        me(),
        &[
            FILLER_INSTANT,
            FILLER_INSTANT,
            FILLER_LAND,
            SMALL_BEAR,
            BIG_BEAST,
        ],
    );

    cast_from_hand(&mut engine, me(), ULTIMATUM_SPELL);
    pass_until_choose_cards(&mut engine);

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards");
    };
    assert_eq!((min, max), (0, 3), "3 permanents offered");
    let chosen: Vec<ObjectId> = options
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.card
                    .is_some_and(|c| matches!(c.index.get(), BIG_BEAST | FILLER_LAND))
            })
        })
        .collect();
    assert_eq!(chosen.len(), 2);
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects: chosen })
        .expect("put Big Beast + Land onto battlefield");
    settle(&mut engine, me());

    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, BIG_BEAST).len(),
        1
    );
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, FILLER_LAND).len(),
        1
    );
    assert_eq!(
        objects(&engine, ZoneLocation::Hand(me()), SMALL_BEAR).len(),
        1,
        "unchosen permanent goes to hand"
    );
    assert_eq!(
        objects(&engine, ZoneLocation::Hand(me()), FILLER_INSTANT).len(),
        2,
        "both nonpermanent cards go to hand"
    );

    // 2. Nissa shape: auto-resolves without prompting — 1 land to battlefield, 1 instant to hand.
    let mut engine2 = bench(
        98_108,
        cards,
        [
            Seat::default()
                .holding(&[NISSA_DIG_SPELL, FILLER_LAND, FILLER_INSTANT])
                .at(20),
            Seat::default().at(20),
        ],
    );
    to_main(&mut engine2, me());
    stack_library_top(&mut engine2, me(), &[FILLER_INSTANT, FILLER_LAND]);
    cast_from_hand(&mut engine2, me(), NISSA_DIG_SPELL);
    settle(&mut engine2, me());
    assert_eq!(
        objects(&engine2, ZoneLocation::Battlefield, FILLER_LAND).len(),
        1,
        "revealed land enters battlefield"
    );
    assert_eq!(
        objects(&engine2, ZoneLocation::Hand(me()), FILLER_INSTANT).len(),
        1,
        "revealed nonland goes to hand"
    );
}
