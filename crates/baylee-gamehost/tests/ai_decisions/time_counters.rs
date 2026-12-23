#[allow(clippy::wildcard_imports)] // shared integration fixture vocabulary
use super::*;

/// Pass through a real turn, declining combat, until the named main phase.
/// Time Bomb's upkeep never asks for targets: an unexpected question fails.
fn time_bomb_main(engine: &mut Engine<RegistryLookup>, active: PlayerId, turn: u32) -> PlayerView {
    for seq in 0..200 {
        let pending = engine.pending();
        let seat = pending_player(pending).expect("the fixture stays live");
        let view = asked_view(engine.state(), seat, seq, pending);
        if view.turn == turn
            && view.active == active
            && view.phase == baylee_view::Phase::FirstMain
            && view.stack.is_empty()
        {
            return view;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            Pending::ChooseBlockers { .. } => PlayerAction::DeclareBlockers { blockers: vec![] },
            other => panic!("Time Bomb should need no target or choice: {other:?}"),
        };
        engine
            .apply(seat, action)
            .expect("a legal pass through the turn");
    }
    panic!("Time Bomb never reached turn {turn}'s main phase");
}

fn time_on_bomb(view: &PlayerView, bomb: ObjectId) -> u16 {
    view.object(bomb)
        .expect("Time Bomb is still on the battlefield")
        .counters
        .iter()
        .find(|c| c.kind == baylee_view::CounterKind::Time)
        .map_or(0, |c| c.count)
}

/// #166's second named arrival counts up, without a target, on its own
/// upkeeps only. Sacrifice clears its counters before resolution, so both
/// damage sentences must read the departed source's last battlefield state.
#[test]
fn time_bomb_counts_its_own_upkeeps_and_uses_sacrificed_source_counters_for_damage() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    for counters in 1_u16..=2 {
        let mut preset = position(
            &[],
            &["Time Bomb", "Forest", "Llanowar Elves", "Hill Giant"],
        );
        preset.seats[0].starting_life = Some(20);
        preset.seats[1].starting_life = Some(20);
        preset.seats[1].starting_battlefield = ["Grizzly Bears", "Hill Giant"].map(entry).to_vec();
        let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
        let mut view = time_bomb_main(&mut engine, me, 1);
        let bomb = untapped(&view, "Time Bomb")[0];
        assert_eq!(time_on_bomb(&view, bomb), 1, "first upkeep adds one");
        if counters == 2 {
            view = time_bomb_main(&mut engine, them, 2);
            assert_eq!(time_on_bomb(&view, bomb), 1, "opponent upkeep adds nothing");
            view = time_bomb_main(&mut engine, me, 3);
            assert_eq!(time_on_bomb(&view, bomb), 2, "second own upkeep adds one");
        }
        float(&mut engine, &untapped(&view, "Forest")[..1]);
        let Pending::Priority { legal, .. } = engine.pending() else {
            panic!("mana activation must leave priority");
        };
        assert!(
            legal.abilities.contains(&(bomb, 1)),
            "the paid activation is offered"
        );
        engine
            .apply(
                me,
                PlayerAction::ActivateAbility {
                    source: bomb,
                    ability_index: 1,
                },
            )
            .expect("one mana, tap and sacrifice pay for the sweep");
        let paid = asked_view(engine.state(), me, 0, engine.pending());
        assert!(
            paid.battlefield.iter().all(|o| o.id != bomb),
            "sacrificed as a cost"
        );
        let departed = paid.graveyards[0]
            .iter()
            .find(|o| o.name == "Time Bomb")
            .expect("Time Bomb is already in the graveyard");
        assert!(
            departed.counters.is_empty(),
            "the new zone has no counters to read"
        );
        assert_eq!(paid.stack.len(), 1, "the sweep has not resolved yet");
        assert!(
            paid.stack[0].targets.is_empty(),
            "the sweep targets nothing"
        );
        assert!(
            paid.seats.iter().all(|s| s.life == 20),
            "costs deal no damage"
        );

        settle(&mut engine, &[]);
        let resolved = asked_view(engine.state(), me, 0, engine.pending());
        assert!(
            resolved
                .seats
                .iter()
                .all(|s| s.life == 20 - i32::from(counters)),
            "each player takes the departed source's {counters} damage"
        );
        assert!(
            resolved.graveyards[0]
                .iter()
                .any(|o| o.name == "Llanowar Elves"),
            "the controller's creature also takes damage"
        );
        assert_eq!(
            resolved.graveyards[1]
                .iter()
                .any(|o| o.name == "Grizzly Bears"),
            counters == 2,
            "lethal damage follows the accumulated count"
        );
        let giants: Vec<_> = resolved
            .battlefield
            .iter()
            .filter(|o| o.name == "Hill Giant")
            .collect();
        assert_eq!(
            giants.len(),
            2,
            "nonlethal damage leaves a creature on each side"
        );
        assert!(
            giants.iter().all(|o| o.damage == counters),
            "each surviving creature takes damage"
        );
        assert!(
            resolved.battlefield.iter().any(|o| o.name == "Forest"),
            "lands are unaffected"
        );
    }
}

/// Time Bomb is not a suspend clock and neither ability chooses targets.
/// The AI currently cannot price its counter-dependent sweep, even with the
/// mana floated and a board it would profitably clear. Pin that limitation
/// rather than claiming the new pool name makes clock targeting reachable.
#[test]
fn the_ai_declines_time_bombs_unread_sweep_even_with_mana_and_enemy_creatures() {
    let me = PlayerId::new(0);
    let mut preset = position(&[], &["Time Bomb", "Forest"]);
    preset.seats[1].starting_battlefield = vec![entry("Llanowar Elves"); 4];
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let view = time_bomb_main(&mut engine, me, 1);
    let bomb = untapped(&view, "Time Bomb")[0];
    assert_eq!(time_on_bomb(&view, bomb), 1);
    assert_eq!(view.battlefield_of(PlayerId::new(1)).count(), 4);
    float(&mut engine, &untapped(&view, "Forest"));
    let view = asked_view(engine.state(), me, 0, engine.pending());
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("the agent is asked at priority");
    };
    assert_eq!(
        legal.abilities,
        vec![(bomb, 1)],
        "the sweep is payable and the only activation"
    );
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let answer = agent.act_with_context(&view, engine.pending(), &engine.decision_context());
    assert_eq!(
        answer,
        PlayerAction::PassPriority,
        "the unsupported sweep is left alone"
    );
    engine.apply(me, answer).expect("the AI's answer is legal");
    assert_eq!(
        time_on_bomb(&asked_view(engine.state(), me, 0, engine.pending()), bomb),
        1
    );
}

fn time_counters_on(view: &PlayerView, id: ObjectId, kind: baylee_view::CounterKind) -> u16 {
    view.object(id)
        .expect("object is on battlefield")
        .counters
        .iter()
        .find(|c| c.kind == kind)
        .map_or(0, |c| c.count)
}

fn advance_to_step(
    engine: &mut Engine<RegistryLookup>,
    active: PlayerId,
    turn: u32,
    step: baylee_view::Step,
) -> PlayerView {
    for seq in 0..250 {
        let pending = engine.pending().clone();
        let seat = pending_player(&pending).expect("live game");
        let view = asked_view(engine.state(), seat, seq, &pending);
        if view.turn == turn && view.active == active && view.step == step && view.stack.is_empty()
        {
            return view;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers { attackers: vec![] },
            Pending::ChooseBlockers { .. } => PlayerAction::DeclareBlockers { blockers: vec![] },
            other => panic!("unexpected prompt for untargeted clock test: {other:?}"),
        };
        engine.apply(seat, action).expect("legal pass");
    }
    panic!("never reached turn {turn} step {step:?}");
}

#[test]
fn infinite_hourglass_counts_upkeep_pumps_all_creatures_and_allows_upkeep_removal() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut preset = position(
        &[],
        &[
            "Infinite Hourglass",
            "Grizzly Bears",
            "Forest",
            "Forest",
            "Forest",
        ],
    );
    preset.seats[1].starting_battlefield = vec![
        entry("Hill Giant"),
        entry("Forest"),
        entry("Forest"),
        entry("Forest"),
    ];
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();

    let main1 = advance_to_step(&mut engine, me, 1, baylee_view::Step::Main);
    let hourglass = untapped(&main1, "Infinite Hourglass")[0];
    let bears = untapped(&main1, "Grizzly Bears")[0];
    let giant = main1
        .battlefield_of(them)
        .find(|o| o.card.is_some_and(|c| c.index == entry("Hill Giant").card))
        .expect("Hill Giant on seat 1 battlefield")
        .id;
    assert_eq!(
        time_counters_on(&main1, hourglass, baylee_view::CounterKind::Time),
        1
    );
    assert_eq!(main1.object(bears).unwrap().power, Some(3));
    assert_eq!(main1.object(giant).unwrap().power, Some(4));
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected priority");
    };
    assert!(
        legal.abilities.iter().all(|(obj, _)| *obj != hourglass),
        "Infinite Hourglass may only be activated during an upkeep step"
    );

    let opp_upkeep = advance_to_step(&mut engine, them, 2, baylee_view::Step::Upkeep);
    assert_eq!(
        time_counters_on(&opp_upkeep, hourglass, baylee_view::CounterKind::Time),
        1,
        "opponent upkeep adds no time counter"
    );
    for forest in opp_upkeep
        .battlefield_of(them)
        .filter(|o| o.name == "Forest" && !o.status.contains(baylee_view::ObjectStatus::TAPPED))
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        engine
            .apply(them, PlayerAction::ActivateManaAbility { source: forest })
            .unwrap();
    }
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected opponent priority in upkeep");
    };
    let &(_, ability_index) = legal
        .abilities
        .iter()
        .find(|(obj, _)| *obj == hourglass)
        .expect("any player may activate counter removal during upkeep");
    engine
        .apply(
            them,
            PlayerAction::ActivateAbility {
                source: hourglass,
                ability_index,
            },
        )
        .unwrap();
    advance_to_step(&mut engine, them, 2, baylee_view::Step::Main);
    let after = asked_view(engine.state(), me, 0, engine.pending());
    assert_eq!(
        time_counters_on(&after, hourglass, baylee_view::CounterKind::Time),
        0
    );
    assert_eq!(after.object(bears).unwrap().power, Some(2));
    assert_eq!(after.object(giant).unwrap().power, Some(3));
}

#[test]
fn self_only_time_and_lore_counter_arrivals_never_target_clock_score() {
    probe_soultether_and_lavacore();
    probe_kes_and_scroll();
    probe_as_foretold_and_myth_realized();
    probe_cursed_recording_and_wilfred_mott();
    probe_the_moment_and_maelstrom_djinn();
}

fn probe_soultether_and_lavacore() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let p1 = position(
        &["Soultether Golem", "Llanowar Elves"],
        &["Forest", "Forest", "Forest", "Forest"],
    );
    let mut e1 = Engine::new(&p1, RegistryLookup).unwrap();
    let v1 = advance_to_step(&mut e1, me, 1, baylee_view::Step::Main);
    float(&mut e1, &untapped(&v1, "Forest")[..3]);
    let golem_card = v1
        .hand
        .iter()
        .find(|c| c.name == "Soultether Golem")
        .unwrap()
        .id;
    let elf_card = v1
        .hand
        .iter()
        .find(|c| c.name == "Llanowar Elves")
        .unwrap()
        .id;
    e1.apply(me, PlayerAction::CastSpell { card: golem_card })
        .unwrap();
    settle(&mut e1, &[]);
    let v1 = asked_view(e1.state(), me, 0, e1.pending());
    let golem = untapped(&v1, "Soultether Golem")[0];
    assert_eq!(
        time_counters_on(&v1, golem, baylee_view::CounterKind::Time),
        1
    );
    float(&mut e1, &untapped(&v1, "Forest")[..1]);
    e1.apply(me, PlayerAction::CastSpell { card: elf_card })
        .unwrap();
    settle(&mut e1, &[]);
    let v1 = asked_view(e1.state(), me, 0, e1.pending());
    assert_eq!(
        time_counters_on(&v1, golem, baylee_view::CounterKind::Time),
        2
    );

    let p2 = position(
        &["Lavacore Elemental"],
        &["Grizzly Bears", "Mountain", "Forest", "Forest"],
    );
    let mut e2 = Engine::new(&p2, RegistryLookup).unwrap();
    let v2 = advance_to_step(&mut e2, me, 1, baylee_view::Step::Main);
    for forest_or_mtn in untapped(&v2, "Forest")
        .into_iter()
        .chain(untapped(&v2, "Mountain"))
    {
        e2.apply(
            me,
            PlayerAction::ActivateManaAbility {
                source: forest_or_mtn,
            },
        )
        .unwrap();
    }
    e2.apply(
        me,
        PlayerAction::CastSpell {
            card: v2.hand[0].id,
        },
    )
    .unwrap();
    settle(&mut e2, &[]);
    let v2 = advance_to_step(&mut e2, me, 1, baylee_view::Step::DeclareAttackers);
    let bears = untapped(&v2, "Grizzly Bears")[0];
    e2.apply(
        me,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bears, baylee_core::ids::Defender::Player(them))],
        },
    )
    .unwrap();
    let v2 = advance_to_step(&mut e2, me, 1, baylee_view::Step::End);
    let elem = v2
        .battlefield_of(me)
        .find(|o| {
            o.card
                .is_some_and(|c| c.index == entry("Lavacore Elemental").card)
        })
        .unwrap()
        .id;
    assert_eq!(
        time_counters_on(&v2, elem, baylee_view::CounterKind::Time),
        2
    );
}

fn probe_kes_and_scroll() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let p3 = position(&[], &["Kes, Evolving Telepath"]);
    let mut e3 = Engine::new(&p3, RegistryLookup).unwrap();
    let v3 = advance_to_step(&mut e3, me, 1, baylee_view::Step::Main);
    let hand_before = v3.hand.len();
    let v3_opp = advance_to_step(&mut e3, them, 2, baylee_view::Step::Main);
    let kes = v3_opp
        .battlefield_of(me)
        .find(|o| {
            o.card
                .is_some_and(|c| c.index == entry("Kes, Evolving Telepath").card)
        })
        .unwrap()
        .id;
    assert_eq!(
        time_counters_on(&v3_opp, kes, baylee_view::CounterKind::Time),
        1
    );
    let hand_after = asked_view(e3.state(), me, 0, e3.pending()).hand.len();
    assert_eq!(hand_after, hand_before + 1);

    let p4 = position(
        &["Scroll of the Masters", "Sol Ring"],
        &[
            "Grizzly Bears",
            "Forest",
            "Forest",
            "Forest",
            "Forest",
            "Forest",
            "Forest",
        ],
    );
    let mut e4 = Engine::new(&p4, RegistryLookup).unwrap();
    let v4 = advance_to_step(&mut e4, me, 1, baylee_view::Step::Main);
    float(&mut e4, &untapped(&v4, "Forest")[..3]);
    let scroll_card = v4
        .hand
        .iter()
        .find(|c| c.name == "Scroll of the Masters")
        .unwrap()
        .id;
    let ring_card = v4.hand.iter().find(|c| c.name == "Sol Ring").unwrap().id;
    e4.apply(me, PlayerAction::CastSpell { card: scroll_card })
        .unwrap();
    settle(&mut e4, &[]);
    e4.apply(me, PlayerAction::CastSpell { card: ring_card })
        .unwrap();
    settle(&mut e4, &[]);
    let v4 = asked_view(e4.state(), me, 0, e4.pending());
    let scroll = untapped(&v4, "Scroll of the Masters")[0];
    let bears = untapped(&v4, "Grizzly Bears")[0];
    assert_eq!(
        time_counters_on(&v4, scroll, baylee_view::CounterKind::Lore),
        1
    );
    float(&mut e4, &untapped(&v4, "Forest")[..3]);
    e4.apply(
        me,
        PlayerAction::ActivateAbility {
            source: scroll,
            ability_index: 1,
        },
    )
    .unwrap();
    e4.apply(
        me,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    settle(&mut e4, &[]);
    let v4 = asked_view(e4.state(), me, 0, e4.pending());
    assert_eq!(v4.object(bears).unwrap().power, Some(3));
}

fn probe_as_foretold_and_myth_realized() {
    let me = PlayerId::new(0);
    // As Foretold adds a self-only time counter on upkeep (no targeting) and
    // lets its controller cast a spell with mana value <= 1 for {0}.
    let p5 = position(&["Sol Ring"], &["As Foretold"]);
    let mut e5 = Engine::new(&p5, RegistryLookup).unwrap();
    let v5 = advance_to_step(&mut e5, me, 1, baylee_view::Step::Main);
    let foretold = untapped(&v5, "As Foretold")[0];
    assert_eq!(
        time_counters_on(&v5, foretold, baylee_view::CounterKind::Time),
        1
    );
    let ring_card = v5.hand.iter().find(|c| c.name == "Sol Ring").unwrap().id;
    e5.apply(me, PlayerAction::CastSpell { card: ring_card })
        .unwrap();
    settle(&mut e5, &[]);
    let v5_after = asked_view(e5.state(), me, 0, e5.pending());
    assert!(
        v5_after.battlefield_of(me).any(|o| o.name == "Sol Ring"),
        "As Foretold's self-only time counter pays for a 1-MV spell without targeting"
    );

    // Myth Realized puts self-only lore counters on itself via both its
    // noncreature spell trigger and its {2}{W} activation (no targeting).
    let p6 = position(
        &["Sol Ring"],
        &["Myth Realized", "Plains", "Plains", "Plains", "Plains"],
    );
    let mut e6 = Engine::new(&p6, RegistryLookup).unwrap();
    let v6 = advance_to_step(&mut e6, me, 1, baylee_view::Step::Main);
    float(&mut e6, &untapped(&v6, "Plains")[..1]);
    let ring6 = v6.hand.iter().find(|c| c.name == "Sol Ring").unwrap().id;
    e6.apply(me, PlayerAction::CastSpell { card: ring6 })
        .unwrap();
    settle(&mut e6, &[]);
    let v6 = asked_view(e6.state(), me, 0, e6.pending());
    let myth = untapped(&v6, "Myth Realized")[0];
    assert_eq!(
        time_counters_on(&v6, myth, baylee_view::CounterKind::Lore),
        1
    );
    float(&mut e6, &untapped(&v6, "Plains")[..3]);
    e6.apply(
        me,
        PlayerAction::ActivateAbility {
            source: myth,
            ability_index: 1,
        },
    )
    .unwrap();
    settle(&mut e6, &[]);
    let v6 = asked_view(e6.state(), me, 0, e6.pending());
    assert_eq!(
        time_counters_on(&v6, myth, baylee_view::CounterKind::Lore),
        2
    );
}

fn probe_cursed_recording_and_wilfred_mott() {
    let me = PlayerId::new(0);
    // Cursed Recording adds a self-only time counter when its controller casts
    // an instant or sorcery spell (no target).
    let p7 = position(&["Dark Ritual"], &["Cursed Recording", "Swamp"]);
    let mut e7 = Engine::new(&p7, RegistryLookup).unwrap();
    let v7 = advance_to_step(&mut e7, me, 1, baylee_view::Step::Main);
    let recording = untapped(&v7, "Cursed Recording")[0];
    assert_eq!(
        time_counters_on(&v7, recording, baylee_view::CounterKind::Time),
        0
    );
    float(&mut e7, &untapped(&v7, "Swamp")[..1]);
    let ritual = v7.hand.iter().find(|c| c.name == "Dark Ritual").unwrap().id;
    e7.apply(me, PlayerAction::CastSpell { card: ritual })
        .unwrap();
    settle(&mut e7, &[]);
    let v7_after = asked_view(e7.state(), me, 0, e7.pending());
    assert_eq!(
        time_counters_on(&v7_after, recording, baylee_view::CounterKind::Time),
        1,
        "Cursed Recording puts a self-only time counter without targeting"
    );

    // Wilfred Mott adds a self-only time counter on upkeep and peeks without
    // targeting (`min_pick: 0`).
    let p8 = position(&[], &["Wilfred Mott"]);
    let mut e8 = Engine::new(&p8, RegistryLookup).unwrap();
    let v8 = 'main: {
        for seq in 0..250 {
            let pending = e8.pending().clone();
            let seat = pending_player(&pending).expect("live game");
            let view = asked_view(e8.state(), seat, seq, &pending);
            if view.turn == 1
                && view.active == me
                && view.step == baylee_view::Step::Main
                && view.stack.is_empty()
            {
                break 'main view;
            }
            let action = match pending {
                Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
                Pending::Priority { .. } => PlayerAction::PassPriority,
                Pending::ChooseAttackers { .. } => {
                    PlayerAction::DeclareAttackers { attackers: vec![] }
                }
                Pending::ChooseBlockers { .. } => {
                    PlayerAction::DeclareBlockers { blockers: vec![] }
                }
                Pending::ChooseCards { .. } => PlayerAction::ChooseObjects { objects: vec![] },
                other => panic!("unexpected prompt for Wilfred Mott: {other:?}"),
            };
            e8.apply(seat, action).expect("legal pass");
        }
        panic!("Wilfred Mott never reached turn 1 main");
    };
    let wilfred = untapped(&v8, "Wilfred Mott")[0];
    assert_eq!(
        time_counters_on(&v8, wilfred, baylee_view::CounterKind::Time),
        1,
        "Wilfred Mott puts a self-only time counter on upkeep without targeting"
    );
}

fn adapt_and_infect_turn(
    engine: &mut Engine<RegistryLookup>,
    active: PlayerId,
    defender: PlayerId,
    turn: u32,
) {
    let view = advance_to_step(engine, active, turn, baylee_view::Step::Main);
    let myr = view
        .battlefield_of(active)
        .find(|o| o.name == "Knighted Myr")
        .expect("Knighted Myr on active side")
        .id;
    for plains in view
        .battlefield_of(active)
        .filter(|o| o.name == "Plains" && !o.status.contains(baylee_view::ObjectStatus::TAPPED))
        .take(3)
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        engine
            .apply(active, PlayerAction::ActivateManaAbility { source: plains })
            .unwrap();
    }
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected priority for Adapt");
    };
    let &(_, ability_index) = legal
        .abilities
        .iter()
        .find(|(obj, _)| *obj == myr)
        .expect("Adapt 1 ability legal");
    engine
        .apply(
            active,
            PlayerAction::ActivateAbility {
                source: myr,
                ability_index,
            },
        )
        .unwrap();
    let atk_view = advance_to_step(engine, active, turn, baylee_view::Step::DeclareAttackers);
    let stinger = atk_view
        .battlefield_of(active)
        .find(|o| o.name == "Plague Stinger")
        .expect("Plague Stinger on active side")
        .id;
    engine
        .apply(
            active,
            PlayerAction::DeclareAttackers {
                attackers: vec![(stinger, baylee_core::ids::Defender::Player(defender))],
            },
        )
        .unwrap();
    advance_to_step(engine, active, turn, baylee_view::Step::End);
}

#[test]
fn proliferate_treats_poison_as_hostile_and_plus_one_counters_as_friendly() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut preset = position(
        &["Experimental Augury"],
        &[
            "Plague Stinger",
            "Knighted Myr",
            "Plains",
            "Plains",
            "Plains",
            "Island",
            "Island",
        ],
    );
    preset.seats[1].starting_battlefield = vec![
        entry("Plague Stinger"),
        entry("Knighted Myr"),
        entry("Plains"),
        entry("Plains"),
        entry("Plains"),
    ];
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    adapt_and_infect_turn(&mut engine, me, them, 1);
    adapt_and_infect_turn(&mut engine, them, me, 2);

    let main3 = advance_to_step(&mut engine, me, 3, baylee_view::Step::Main);
    let my_myr = find_named_on_side(&main3, me, "Knighted Myr");
    let their_myr = find_named_on_side(&main3, them, "Knighted Myr");
    assert_eq!(main3.seats[0].poison, 1);
    assert_eq!(main3.seats[1].poison, 1);
    assert_eq!(p1p1_on(&main3, my_myr), 1);
    assert_eq!(p1p1_on(&main3, their_myr), 1);

    for island in main3
        .battlefield_of(me)
        .filter(|o| o.name == "Island" && !o.status.contains(baylee_view::ObjectStatus::TAPPED))
        .take(2)
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source: island })
            .unwrap();
    }
    let augury = main3
        .hand
        .iter()
        .find(|c| c.name == "Experimental Augury")
        .unwrap()
        .id;
    engine
        .apply(me, PlayerAction::CastSpell { card: augury })
        .unwrap();

    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    for seq in 0..50 {
        let pending = engine.pending().clone();
        let seat = pending_player(&pending).expect("live game");
        let view = asked_view(engine.state(), seat, seq, &pending);
        if matches!(pending, Pending::Priority { .. }) && view.stack.is_empty() {
            break;
        }
        let action = match pending {
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => agent.act_with_context(&view, &pending, &engine.decision_context()),
        };
        engine.apply(seat, action).unwrap();
    }

    let after = asked_view(engine.state(), me, 0, engine.pending());
    assert!(after.stack.is_empty(), "Experimental Augury must resolve");
    assert_eq!(
        p1p1_on(&after, my_myr),
        2,
        "friendly +1/+1 counter proliferated"
    );
    assert_eq!(
        p1p1_on(&after, their_myr),
        1,
        "opposing +1/+1 counter untouched"
    );
    assert_eq!(
        after.seats[1].poison, 2,
        "hostile poison counter proliferated"
    );
    assert_eq!(after.seats[0].poison, 1, "own poison counter avoided");
}

fn find_named_on_side(view: &PlayerView, side: PlayerId, name: &str) -> ObjectId {
    view.battlefield_of(side)
        .find(|o| o.name == name)
        .expect("expected permanent")
        .id
}

fn p1p1_on(view: &PlayerView, id: ObjectId) -> u16 {
    time_counters_on(
        view,
        id,
        baylee_view::CounterKind::Plus {
            power: 1,
            toughness: 1,
        },
    )
}

/// A real modal attack trigger offers any number of own Sagas. The AI should
/// advance both non-final Sagas, omit an own final-chapter target it cannot
/// price, and never be offered an opponent's Saga or a non-Saga.
#[test]
#[allow(clippy::too_many_lines)]
fn chong_and_lily_choose_multiple_nonfinal_sagas() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut preset = position(
        &[],
        &[
            "Chong and Lily, Nomads",
            "The First Iroan Games",
            "The First Iroan Games",
            "History of Benalia",
            "Forest",
        ],
    );
    preset.seats[1].starting_battlefield = vec![entry("The First Iroan Games")];
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let mut at_attackers = false;
    for seq in 0..250 {
        let pending = engine.pending().clone();
        let seat = pending_player(&pending).expect("game stays live");
        if matches!(pending, Pending::ChooseAttackers { .. }) && seat == me {
            at_attackers = true;
            break;
        }
        let view = asked_view(engine.state(), seat, seq, &pending);
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => agent.act_with_context(&view, &pending, &engine.decision_context()),
        };
        engine.apply(seat, action).unwrap();
    }
    assert!(at_attackers);
    let view = asked_view(engine.state(), me, 0, engine.pending());
    let chong = find_named_on_side(&view, me, "Chong and Lily, Nomads");
    let mut advancing: Vec<_> = view
        .battlefield_of(me)
        .filter(|object| object.name == "The First Iroan Games")
        .map(|object| object.id)
        .collect();
    advancing.sort_unstable();
    assert_eq!(advancing.len(), 2);
    let final_saga = find_named_on_side(&view, me, "History of Benalia");
    let enemy_saga = find_named_on_side(&view, them, "The First Iroan Games");
    let forest = find_named_on_side(&view, me, "Forest");
    for &saga in advancing.iter().chain([&final_saga]) {
        assert_eq!(
            time_counters_on(&view, saga, baylee_view::CounterKind::Lore),
            2
        );
    }
    engine
        .apply(
            me,
            PlayerAction::DeclareAttackers {
                attackers: vec![(chong, baylee_core::ids::Defender::Player(them))],
            },
        )
        .unwrap();

    let mut chose_mode = false;
    let mut chosen = None;
    for seq in 0..100 {
        let pending = engine.pending().clone();
        let seat = pending_player(&pending).expect("game stays live");
        let view = asked_view(engine.state(), seat, seq, &pending);
        if chosen.is_some() && matches!(pending, Pending::Priority { .. }) && view.stack.is_empty()
        {
            break;
        }
        let action = match &pending {
            Pending::ChooseCastMode { object, .. } if *object == chong => {
                let answer = agent.act_with_context(&view, &pending, &engine.decision_context());
                assert_eq!(answer, PlayerAction::ChooseMode(0));
                chose_mode = true;
                answer
            }
            Pending::ChooseTargets {
                options, min, max, ..
            } if chose_mode && chosen.is_none() => {
                assert_eq!(*min, 0);
                assert!(*max >= 2);
                assert!(advancing.iter().all(|id| options.contains(id)));
                assert!(options.contains(&final_saga));
                assert!(!options.contains(&enemy_saga) && !options.contains(&forest));
                let context = engine.decision_context();
                assert_eq!(context.source, Some(chong));
                assert_eq!(context.mode, Some(0));
                let answer = agent.act_with_context(&view, &pending, &context);
                let PlayerAction::ChooseTargets {
                    ref objects,
                    ref players,
                } = answer
                else {
                    panic!("expected target answer: {answer:?}");
                };
                assert!(players.is_empty());
                let mut selected = objects.clone();
                selected.sort_unstable();
                chosen = Some(selected);
                answer
            }
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => agent.act_with_context(&view, &pending, &engine.decision_context()),
        };
        engine.apply(seat, action).unwrap();
    }
    assert!(chose_mode);
    assert_eq!(chosen, Some(advancing.clone()));
    let after = asked_view(engine.state(), me, 0, engine.pending());
    for saga in advancing {
        assert_eq!(
            time_counters_on(&after, saga, baylee_view::CounterKind::Lore),
            3
        );
    }
    assert_eq!(
        time_counters_on(&after, final_saga, baylee_view::CounterKind::Lore),
        2
    );
    assert_eq!(
        time_counters_on(&after, enemy_saga, baylee_view::CounterKind::Lore),
        1
    );
}

/// #166's first targeted lore-counter arrival (`Keldon Warcaller`) plus the
/// two self-only clock arrivals (`Mind Unbound`, `Hourglass of the Lost`):
/// - When `Keldon Warcaller` attacks with a friendly non-final Saga
///   (`History of Benalia` at 1 lore counter), `HeuristicAgent::EXPERT`
///   chooses that Saga through `tactics::clock_score`, advancing it to chapter
///   II.
/// - `Mind Unbound` adds a lore counter on its own upkeep and draws equal to
///   its lore count without ever asking for a target.
/// - `Hourglass of the Lost` adds `{W}` and puts a time counter on itself as
///   a mana ability without targeting.
#[test]
#[allow(clippy::too_many_lines)]
fn keldon_warcaller_advances_friendly_saga_and_mind_unbound_and_hourglass_are_self_only() {
    let (me, _them) = (PlayerId::new(0), PlayerId::new(1));
    let preset = position(
        &[],
        &[
            "Keldon Warcaller",
            "History of Benalia",
            "Mind Unbound",
            "Hourglass of the Lost",
        ],
    );
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let main = advance_to_step(&mut engine, me, 1, baylee_view::Step::Main);

    let mind = find_named_on_side(&main, me, "Mind Unbound");
    assert_eq!(
        time_counters_on(&main, mind, baylee_view::CounterKind::Lore),
        1,
        "Mind Unbound ticks its own lore counter on upkeep without targeting"
    );

    let hourglass = find_named_on_side(&main, me, "Hourglass of the Lost");
    engine
        .apply(
            me,
            PlayerAction::ActivateAbility {
                source: hourglass,
                ability_index: 0,
            },
        )
        .unwrap();
    let after_mana = asked_view(engine.state(), me, 0, engine.pending());
    assert_eq!(
        time_counters_on(&after_mana, hourglass, baylee_view::CounterKind::Time),
        1,
        "Hourglass of the Lost puts a time counter on itself as a mana ability"
    );

    let saga = find_named_on_side(&after_mana, me, "History of Benalia");
    let warcaller = find_named_on_side(&after_mana, me, "Keldon Warcaller");
    let before_lore = time_counters_on(&after_mana, saga, baylee_view::CounterKind::Lore);
    assert!(
        before_lore < 3,
        "History of Benalia must be non-final before Warcaller attacks"
    );

    let mut in_attackers = false;
    for seq in 0..40 {
        let pending = engine.pending().clone();
        let seat = pending_player(&pending).expect("live game");
        if matches!(pending, Pending::ChooseAttackers { .. }) && seat == me {
            in_attackers = true;
            break;
        }
        let action = match pending {
            Pending::Priority { .. } => PlayerAction::PassPriority,
            other => panic!("unexpected prompt before attackers: {other:?}"),
        };
        let _ = asked_view(engine.state(), seat, seq, &pending);
        engine.apply(seat, action).unwrap();
    }
    assert!(in_attackers, "must reach DeclareAttackers");
    engine
        .apply(
            me,
            PlayerAction::DeclareAttackers {
                attackers: vec![(
                    warcaller,
                    baylee_core::ids::Defender::Player(PlayerId::new(1)),
                )],
            },
        )
        .unwrap();

    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let mut chosen_objects = None;
    for seq in 0..40 {
        let pending = engine.pending().clone();
        let seat = pending_player(&pending).expect("live game");
        let view = asked_view(engine.state(), seat, seq, &pending);
        if matches!(pending, Pending::ChooseTargets { .. }) && seat == me {
            let action = agent.act_with_context(&view, &pending, &engine.decision_context());
            if let PlayerAction::ChooseTargets { ref objects, .. } = action {
                chosen_objects = Some(objects.clone());
            }
            engine.apply(seat, action).unwrap();
            continue;
        }
        if matches!(pending, Pending::Priority { .. }) && view.stack.is_empty() {
            break;
        }
        let action = match pending {
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseBlockers { .. } => PlayerAction::DeclareBlockers { blockers: vec![] },
            _ => agent.act_with_context(&view, &pending, &engine.decision_context()),
        };
        engine.apply(seat, action).unwrap();
    }
    assert_eq!(
        chosen_objects,
        Some(vec![saga]),
        "AI must target the friendly non-final Saga to advance its lore counter"
    );
    // History of Benalia started at lore 2 (1 ETB + 1 precombat main), so advancing it
    // triggers Chapter III and then sacrifices the Saga as a state-based action.
    assert_eq!(before_lore, 2);
    let after = asked_view(engine.state(), me, 0, engine.pending());
    assert!(
        after.battlefield.iter().all(|o| o.id != saga)
            && after.graveyards[0].iter().any(|o| o.id == saga),
        "History of Benalia completed Chapter III and moved to the graveyard"
    );
}

fn probe_the_moment_and_maelstrom_djinn() {
    let me = PlayerId::new(0);
    // The Moment adds a self-only time counter on its controller's upkeep.
    let preset = position(&[], &["The Moment"]);
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let main = advance_to_step(&mut engine, me, 1, baylee_view::Step::Main);
    let moment = untapped(&main, "The Moment")[0];
    assert_eq!(
        time_counters_on(&main, moment, baylee_view::CounterKind::Time),
        1
    );

    // Maelstrom Djinn puts both of its time counters on itself as it is
    // turned face up.
    let preset = position(&["Maelstrom Djinn"], &["Island"; 6]);
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let main = advance_to_step(&mut engine, me, 1, baylee_view::Step::Main);
    let djinn = main.hand[0].id;
    float(&mut engine, &untapped(&main, "Island"));
    engine
        .apply(me, PlayerAction::CastSpell { card: djinn })
        .unwrap();
    settle(&mut engine, &[]);
    engine
        .apply(
            me,
            PlayerAction::ActivateAbility {
                source: djinn,
                ability_index: baylee_engine::choice::TURN_FACE_UP,
            },
        )
        .unwrap();
    settle(&mut engine, &[]);
    let up = asked_view(engine.state(), me, 0, engine.pending());
    assert_eq!(
        time_counters_on(&up, djinn, baylee_view::CounterKind::Time),
        2
    );
}

/// "Put a lore counter on target Saga you control": the agent names the Saga
/// with chapters to come, not the one the counter would finish, and an
/// opponent's Saga is never offered.
#[test]
fn clash_of_the_eikons_advances_a_saga_short_of_its_last_chapter() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut preset = position(
        &["Clash of the Eikons"],
        &["The First Iroan Games", "History of Benalia", "Forest"],
    );
    preset.seats[1].starting_battlefield = vec![entry("The First Iroan Games")];
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let mut main = None;
    for seq in 0..250 {
        let pending = engine.pending().clone();
        let seat = pending_player(&pending).expect("live game");
        let view = asked_view(engine.state(), seat, seq, &pending);
        let quiet = view.stack.is_empty() && matches!(pending, Pending::Priority { .. });
        if quiet && seat == me && view.active == me && view.step == baylee_view::Step::Main {
            main = Some(view);
            break;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => agent.act_with_context(&view, &pending, &engine.decision_context()),
        };
        engine.apply(seat, action).unwrap();
    }
    let main = main.expect("a quiet main phase");
    let games = find_named_on_side(&main, me, "The First Iroan Games");
    let history = find_named_on_side(&main, me, "History of Benalia");
    let theirs = find_named_on_side(&main, them, "The First Iroan Games");
    let lore = |view: &PlayerView, id| time_counters_on(view, id, baylee_view::CounterKind::Lore);
    let before = lore(&main, games);
    assert_eq!((before, lore(&main, history)), (2, 2));

    float(&mut engine, &untapped(&main, "Forest"));
    let clash = main.hand[0].id;
    engine
        .apply(me, PlayerAction::CastSpell { card: clash })
        .unwrap();
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("the modes, got {:?}", engine.pending());
    };
    let advance = options
        .iter()
        .find(|o| matches!(o.kind, baylee_engine::choice::CastModeKind::Modes(0b100)))
        .expect("the third mode on its own");
    engine
        .apply(
            me,
            PlayerAction::ChooseMode(usize::try_from(advance.index).unwrap()),
        )
        .unwrap();
    let pending = engine.pending().clone();
    let Pending::ChooseTargets { options, .. } = &pending else {
        panic!("the Saga, got {pending:?}");
    };
    assert!(options.contains(&games) && options.contains(&history));
    assert!(!options.contains(&theirs), "a Saga you control");
    let view = asked_view(engine.state(), me, 0, &pending);
    let answer = agent.act_with_context(&view, &pending, &engine.decision_context());
    let PlayerAction::ChooseTargets { objects, .. } = &answer else {
        panic!("a target, got {answer:?}");
    };
    assert_eq!(
        objects,
        &[games],
        "the last chapter would end the other one"
    );
    engine.apply(me, answer).unwrap();
    for _ in 0..8 {
        if engine.state().object(clash).unwrap().zone == baylee_engine::zone::Zone::Graveyard {
            break;
        }
        let seat = pending_player(engine.pending()).unwrap();
        engine.apply(seat, PlayerAction::PassPriority).unwrap();
    }
    let after = asked_view(engine.state(), me, 0, engine.pending());
    assert_eq!(lore(&after, games), before + 1);
}

/// Plays seat 0 to its own quiet main phase, the agent answering what the
/// Sagas ask on the way.
fn main_with_sagas(
    engine: &mut Engine<RegistryLookup>,
    agent: &HeuristicAgent,
    me: PlayerId,
) -> PlayerView {
    for seq in 0..250 {
        let pending = engine.pending().clone();
        let seat = pending_player(&pending).expect("live game");
        let view = asked_view(engine.state(), seat, seq, &pending);
        let quiet = view.stack.is_empty() && matches!(pending, Pending::Priority { .. });
        if quiet && seat == me && view.active == me && view.step == baylee_view::Step::Main {
            return view;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => agent.act_with_context(&view, &pending, &engine.decision_context()),
        };
        engine.apply(seat, action).unwrap();
    }
    panic!("no quiet main phase");
}

/// Satsuki, the Living Lore: "{T}: Put a lore counter on each Saga you
/// control." Nothing is aimed, so `clock_score` is never asked, and the worth
/// of a lore counter is unread (`counters` in `baylee-ai`'s `worth`): the
/// agent leaves the ability alone. That is the limit Time Bomb's sweep has,
/// and it never ends a Saga of its own by mistake. Played by hand, the
/// ability counts on the Saga of its controller and on no other.
#[test]
fn the_ai_leaves_satsukis_unread_lore_counters_alone_and_they_reach_own_sagas_only() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let lore = |view: &PlayerView, id| time_counters_on(view, id, baylee_view::CounterKind::Lore);
    let mut preset = position(&[], &["Satsuki, the Living Lore", "The First Iroan Games"]);
    preset.seats[1].starting_battlefield = vec![entry("The First Iroan Games")];
    let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
    let main = main_with_sagas(&mut engine, &agent, me);
    let satsuki = find_named_on_side(&main, me, "Satsuki, the Living Lore");
    let mine = find_named_on_side(&main, me, "The First Iroan Games");
    let theirs = find_named_on_side(&main, them, "The First Iroan Games");
    let tap = PlayerAction::ActivateAbility {
        source: satsuki,
        ability_index: 0,
    };
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!("a quiet main phase")
    };
    assert!(legal.abilities.contains(&(satsuki, 0)), "it is offered");
    assert_ne!(
        agent.act_with_context(&main, engine.pending(), &engine.decision_context()),
        tap,
        "once a lore counter has a worth, assert that the agent takes it for \
         a Saga with a chapter ahead and declines it for the last one"
    );

    let (before, facing) = (lore(&main, mine), lore(&main, theirs));
    engine.apply(me, tap).unwrap();
    for _ in 0..2 {
        let seat = pending_player(engine.pending()).unwrap();
        engine.apply(seat, PlayerAction::PassPriority).unwrap();
    }
    let after = asked_view(engine.state(), me, 0, engine.pending());
    assert_eq!(lore(&after, mine), before + 1);
    assert_eq!(lore(&after, theirs), facing, "each Saga you control");
}

/// Pardic Dragon: "Whenever an opponent casts a spell, if this card is
/// suspended, that player may put a time counter on this card." Curse of the
/// Cabal: "At the beginning of each player's upkeep, if this card is suspended,
/// that player may sacrifice a permanent of their choice. If the player does,
/// put two time counters on this card." Nothing is targeted, so `clock_score`
/// is not asked. The agent declines an optional effect another controller
/// offers (`optional::may_branch`), which is legal and its limit here; a yes
/// given by hand puts the counters on the card in exile.
#[test]
fn suspended_cards_that_count_on_themselves_ask_a_player_and_no_target() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    for (name, land, lands, counted) in [
        ("Pardic Dragon", "Mountain", 2, 3),
        ("Curse of the Cabal", "Swamp", 4, 4),
    ] {
        let mut preset = position(&[name], &vec![land; lands]);
        preset.seats[1].starting_hand = Some(vec![entry("Llanowar Elves")]);
        preset.seats[1].starting_battlefield = vec![entry("Forest")];
        let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
        let main = advance_to_step(&mut engine, me, 1, baylee_view::Step::Main);
        let card = main.hand[0].id;
        float(&mut engine, &untapped(&main, land));
        engine.apply(me, PlayerAction::Suspend { card }).unwrap();
        let clock = |engine: &Engine<RegistryLookup>| {
            asked_view(engine.state(), them, 0, engine.pending())
                .exile
                .iter()
                .flatten()
                .find(|object| object.id == card)
                .expect("suspended in exile")
                .counters
                .iter()
                .find(|c| c.kind == baylee_view::CounterKind::Time)
                .map_or(0, |c| c.count)
        };
        assert_eq!(clock(&engine), 2, "{name}");
        if name == "Pardic Dragon" {
            let main = advance_to_step(&mut engine, them, 2, baylee_view::Step::Main);
            let (elves, forest) = (
                main.hand[0].id,
                main.battlefield_of(them).next().unwrap().id,
            );
            engine
                .apply(them, PlayerAction::ActivateManaAbility { source: forest })
                .unwrap();
            engine
                .apply(them, PlayerAction::CastSpell { card: elves })
                .unwrap();
        }
        for _ in 0..60 {
            let pending = engine.pending().clone();
            let action = match pending {
                Pending::YesNo { .. } => break,
                Pending::ChooseAttackers { .. } => {
                    PlayerAction::DeclareAttackers { attackers: vec![] }
                }
                _ => PlayerAction::PassPriority,
            };
            let seat = pending_player(&pending).unwrap();
            assert!(engine.apply(seat, action).is_ok(), "{name}: {pending:?}");
        }
        assert_eq!(pending_player(engine.pending()), Some(them), "{name}");
        let view = asked_view(engine.state(), them, 0, engine.pending());
        assert_eq!(
            agent.act_with_context(&view, engine.pending(), &engine.decision_context()),
            PlayerAction::YesNo(false),
            "{name}: once the agent reads another controller's offer, it takes \
             the Dragon's counter"
        );
        engine.apply(them, PlayerAction::YesNo(true)).unwrap();
        if let Pending::ChooseCards {
            player, options, ..
        } = engine.pending().clone()
        {
            engine
                .apply(
                    player,
                    PlayerAction::ChooseObjects {
                        objects: options[..1].to_vec(),
                    },
                )
                .unwrap();
        }
        assert_eq!(clock(&engine), counted, "{name}");
    }
}
