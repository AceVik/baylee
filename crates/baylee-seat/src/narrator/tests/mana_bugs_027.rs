//! End-to-end regression tests for 0.2.7 LLM mana-planning, auto-payment,
//! mana-restriction, and pool-retention bug reports.

use super::carbon::{picked, send};
use super::carbon_b4::{asked_with_note, told};
use super::*;
use crate::wake::tests::played::position;
use baylee_core::mana::ManaColor;
use baylee_core::preset::{DeckEntry, FormatId, GamePreset, SeatController};
use baylee_engine::choice::{ChoicePrompt, Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_view::{Phase, Step};

fn deck_entry(name: &str) -> DeckEntry {
    DeckEntry {
        card: baylee_cards::decks::by_name(name)
            .unwrap_or_else(|| panic!("{name} is not in the pool")),
        print: baylee_core::ids::PrintRef::new(0),
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    }
}

fn commander_position(
    mine: &[&str],
    hand: &[&str],
    commanders: &[&str],
    theirs: &[&str],
) -> Session {
    let mut preset: GamePreset =
        baylee_cards::decks::probe_preset(41, deck_entry("Forest").card).unwrap();
    preset.format = FormatId::Commander;
    preset.house_rules.starting_player = Some(0);
    for seat in &mut preset.seats {
        seat.controller = SeatController::Human { user_id: 0 };
        seat.starting_hand = Some(Vec::new());
        seat.starting_battlefield.clear();
        seat.commanders.clear();
    }
    preset.seats[0].starting_hand = Some(hand.iter().map(|n| deck_entry(n)).collect());
    preset.seats[0].starting_battlefield = mine.iter().map(|n| deck_entry(n)).collect();
    preset.seats[0].commanders = commanders.iter().map(|n| deck_entry(n)).collect();
    preset.seats[1].starting_battlefield = theirs.iter().map(|n| deck_entry(n)).collect();
    let mut session = Session::new(&preset).unwrap();
    for _ in 0..100 {
        let pending = session.pending().clone();
        let player = pending.asked().expect("playable");
        if matches!(pending, Pending::Priority { player: p, .. } if p == ME)
            && session.observe_view(ME).phase == Phase::FirstMain
        {
            return session;
        }
        let action = match pending {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            _ => panic!("unexpected setup prompt while reaching seat 0 first main"),
        };
        session.act_slice(player, action, 0).unwrap();
    }
    panic!("did not reach seat 0 first main");
}

fn pass_until(session: &mut Session, mut stop: impl FnMut(&Session) -> bool) {
    for _ in 0..240 {
        if stop(session) {
            return;
        }
        let pending = session.pending().clone();
        let player = pending.asked().expect("game remains playable");
        let action = match pending {
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            Pending::ChooseBlockers { .. } => PlayerAction::DeclareBlockers {
                blockers: Vec::new(),
            },
            Pending::ChooseCards {
                min, ref options, ..
            } => PlayerAction::ChooseObjects {
                objects: options.iter().take(usize::from(min)).copied().collect(),
            },
            Pending::YesNo { .. } => PlayerAction::YesNo(false),
            _ => panic!("unexpected prompt in pass_until"),
        };
        session.act_slice(player, action, 0).unwrap();
    }
    panic!("pass_until hit iteration limit");
}

fn drain_stack(session: &mut Session) {
    for _ in 0..64 {
        if session.observe_view(ME).stack.is_empty()
            && matches!(session.pending(), Pending::Priority { player, .. } if *player == ME)
        {
            return;
        }
        let pending = session.pending().clone();
        let player = pending.asked().expect("playable");
        match pending {
            Pending::Priority { .. } => {
                session
                    .act_slice(player, PlayerAction::PassPriority, 0)
                    .unwrap();
            }
            Pending::YesNo { .. } => {
                session
                    .act_slice(player, PlayerAction::YesNo(true), 0)
                    .unwrap();
            }
            _ => panic!("unexpected prompt while draining stack"),
        }
    }
    panic!("drain_stack hit iteration limit");
}

/// Cluster 1 (9 Firebending reports): Firebending Student mana stays until end
/// of combat (CR 702.189a), NOT until end of turn. Verify view split, narrator
/// wording (combat-only, mixed with ordinary mana, mixed with until-end-of-turn
/// Brazen Collector mana), persistence through combat steps, and expiry upon
/// leaving combat.
#[test]
fn firebending_student_mana_labels_until_end_of_combat_and_empties_after_combat() {
    let (mut session, _, _) = position(&["Firebending Student", "Forest"], &["Shock"], &[]);
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && matches!(s.pending(), Pending::ChooseAttackers { player, .. } if *player == ME)
    });
    let student = session
        .observe_view(ME)
        .battlefield
        .iter()
        .find(|o| o.name == "Firebending Student")
        .expect("Firebending Student")
        .id;
    session
        .act_slice(
            ME,
            PlayerAction::DeclareAttackers {
                attackers: vec![(student, baylee_core::ids::Defender::Player(THEM))],
            },
            0,
        )
        .unwrap();
    drain_stack(&mut session);

    let req = asked_with_note(&session);
    let pool = &req.view.seats[0].mana_pool;
    assert_eq!(pool.red, 1);
    assert_eq!(pool.until_end_of_combat[ManaColor::Red.index()], 1);
    assert_eq!(pool.until_end_of_turn[ManaColor::Red.index()], 0);
    let text = told(&req);
    assert!(
        text.contains("(stays until end of combat)"),
        "Firebending pool must be labeled stays until end of combat:\n{text}"
    );
    assert!(
        text.contains(
            "stays in your pool until end of combat and empties when the combat phase ends"
        ),
        "priority pool note must state combat-phase expiration:\n{text}"
    );
    assert!(
        !text.contains("until end of turn"),
        "Firebending-only mana must never be labeled until end of turn:\n{text}"
    );

    // Tap Forest for ordinary {G} alongside combat-scoped {R}.
    let forest = req
        .view
        .battlefield
        .iter()
        .find(|o| o.name == "Forest")
        .expect("Forest")
        .id;
    session
        .act_slice(ME, PlayerAction::ActivateManaAbility { source: forest }, 0)
        .unwrap();
    let req_mixed = asked_with_note(&session);
    let text_mixed = told(&req_mixed);
    assert!(
        text_mixed.contains("({R} stays until end of combat)")
            && text_mixed.contains("ordinary unspent mana empties at the end of this step"),
        "mixed ordinary + firebending pool must distinguish both:\n{text_mixed}"
    );

    // Advance into CombatDamage: ordinary {G} empties at step end while {R} stays.
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.step == Step::CombatDamage
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });
    let damage_view = session.observe_view(ME);
    assert_eq!(damage_view.seats[0].mana_pool.green, 0);
    assert_eq!(damage_view.seats[0].mana_pool.red, 1);
    assert_eq!(
        damage_view.seats[0].mana_pool.until_end_of_combat[ManaColor::Red.index()],
        1
    );

    // Advance to SecondMain: Firebending mana expires when combat ends (CR 702.189a).
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.phase == Phase::SecondMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });
    let main2_pool = session.observe_view(ME).seats[0].mana_pool;
    assert_eq!(main2_pool.red, 0);
    assert_eq!(main2_pool.until_end_of_combat[ManaColor::Red.index()], 0);
}

#[test]
fn firebending_and_brazen_collector_dual_retention_pool_labels_both() {
    // Dual-retention pool: Firebending Student ({R} until end of combat) +
    // Brazen Collector ({R} until end of turn) both attack together.
    let (mut dual, _, _) = position(
        &["Firebending Student", "Brazen Collector"],
        &["Shock"],
        &[],
    );
    let t0 = dual.observe_view(ME).turn;
    pass_until(&mut dual, |s| {
        let v = s.observe_view(ME);
        v.turn > t0
            && v.active == ME
            && matches!(s.pending(), Pending::ChooseAttackers { player, .. } if *player == ME)
    });
    let bf = dual.observe_view(ME).battlefield;
    let fs = bf
        .iter()
        .find(|o| o.name == "Firebending Student")
        .unwrap()
        .id;
    let bc = bf.iter().find(|o| o.name == "Brazen Collector").unwrap().id;
    dual.act_slice(
        ME,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (fs, baylee_core::ids::Defender::Player(THEM)),
                (bc, baylee_core::ids::Defender::Player(THEM)),
            ],
        },
        0,
    )
    .unwrap();
    drain_stack(&mut dual);
    let dual_req = asked_with_note(&dual);
    let dual_pool = &dual_req.view.seats[0].mana_pool;
    assert_eq!(dual_pool.red, 2);
    assert_eq!(dual_pool.until_end_of_turn[ManaColor::Red.index()], 1);
    assert_eq!(dual_pool.until_end_of_combat[ManaColor::Red.index()], 1);
    let dual_text = told(&dual_req);
    assert!(
        dual_text.contains("({R} stays until end of turn, {R} stays until end of combat)"),
        "dual pool must distinguish both retention durations:\n{dual_text}"
    );
}

/// Cluster 2a (01a2309b, 01a22f4a): Marwyn, the Nurturer's dynamic
/// `Amount::SourcePower` mana enables Ezuri, Renegade Leader's `{2}{G}{G}{G}`
/// overrun activation when all lands are tapped.
#[test]
fn marwyn_dynamic_power_mana_enables_ezuri_overrun_activation() {
    let (mut session, _, _) = position(
        &[
            "Marwyn, the Nurturer",
            "Ezuri, Renegade Leader",
            "Forest",
            "Forest",
        ],
        &["Giant Growth", "Giant Growth"],
        &[],
    );
    // Advance one turn so Marwyn is unsick.
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && v.phase == Phase::FirstMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });

    // Buff Marwyn twice with Giant Growth (tapping both Forests -> 7/7 Marwyn, 0 untapped lands).
    for _ in 0..2 {
        let req = asked_with_note(&session);
        let marwyn = req
            .view
            .battlefield
            .iter()
            .find(|o| o.name == "Marwyn, the Nurturer")
            .unwrap()
            .id;
        send(&mut session, picked(&req, "Cast Giant Growth"));
        if matches!(session.pending(), Pending::ChooseTargets { .. }) {
            session
                .act_slice(
                    ME,
                    PlayerAction::ChooseTargets {
                        objects: vec![marwyn],
                        players: Vec::new(),
                    },
                    0,
                )
                .unwrap();
        }
        drain_stack(&mut session);
    }

    let req = asked_with_note(&session);
    let marwyn_obj = req
        .view
        .battlefield
        .iter()
        .find(|o| o.name == "Marwyn, the Nurturer")
        .unwrap();
    assert_eq!(marwyn_obj.power, Some(7));
    let text = told(&req);
    assert!(
        text.contains("Activate Ezuri, Renegade Leader") && text.contains("Marwyn, the Nurturer"),
        "7-power Marwyn must enable Ezuri overrun activation in priority menu:\n{text}"
    );
    send(
        &mut session,
        picked(&req, "Activate Ezuri, Renegade Leader"),
    );
    assert!(
        session
            .observe_view(ME)
            .stack
            .iter()
            .any(|o| o.name == "Ezuri, Renegade Leader"),
        "Ezuri overrun ability must be placed on the stack using Marwyn mana"
    );
    assert_eq!(
        session.observe_view(ME).seats[0].mana_pool.green,
        2,
        "tapping 7-power Marwyn for {{2}}{{G}}{{G}}{{G}} leaves {{G}}{{G}} floating"
    );
}

/// Cluster 2b (01a22a5a): Commander-zone Ezuri, Renegade Leader ({1}{G}{G})
/// with unsick Arbor Elf and 2 Forests via standalone Forest tap + untap.
#[test]
fn arbor_elf_and_two_forests_casts_commander_ezuri() {
    let mut session = commander_position(
        &["Arbor Elf", "Forest", "Forest"],
        &[],
        &["Ezuri, Renegade Leader"],
        &[],
    );
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && v.phase == Phase::FirstMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });

    let req1 = asked_with_note(&session);
    let text1 = told(&req1);
    assert!(
        text1.contains("Generate mana with Forest"),
        "expected standalone Forest tap option with unsick Arbor Elf:\n{text1}"
    );
    let tapped_forest = match picked(&req1, "Generate mana with Forest") {
        Act::Now(PlayerAction::ActivateManaAbility { source }) => {
            session
                .act_slice(ME, PlayerAction::ActivateManaAbility { source }, 0)
                .unwrap();
            source
        }
        _ => panic!("expected ActivateManaAbility for Forest"),
    };

    let req2 = asked_with_note(&session);
    send(&mut session, picked(&req2, "Activate Arbor Elf"));
    session
        .act_slice(
            ME,
            PlayerAction::ChooseTargets {
                objects: vec![tapped_forest],
                players: Vec::new(),
            },
            0,
        )
        .unwrap();
    drain_stack(&mut session);

    let req3 = asked_with_note(&session);
    let text3 = told(&req3);
    assert!(
        text3.contains("Cast your commander Ezuri, Renegade Leader"),
        "Commander Ezuri must be castable off 2 Forests + Arbor Elf:\n{text3}"
    );
    send(
        &mut session,
        picked(&req3, "Cast your commander Ezuri, Renegade Leader"),
    );
    assert!(
        session
            .observe_view(ME)
            .stack
            .iter()
            .any(|o| o.name == "Ezuri, Renegade Leader"),
        "Commander Ezuri must land on the stack"
    );
}

/// Cluster 2c (01a22a80): Craterhoof Behemoth ({5}{G}{G}{G}) with floating {G},
/// Kinnan, Tropical Island, Talisman of Curiosity, Basalt Monolith, and Minamo.
#[test]
fn kinnan_talisman_basalt_monolith_and_floating_green_casts_craterhoof_behemoth() {
    let (mut session, view, _) = position(
        &[
            "Kinnan, Bonder Prodigy",
            "Tropical Island",
            "Talisman of Curiosity",
            "Basalt Monolith",
            "Minamo, School at Water's Edge",
            "Forest",
        ],
        &["Craterhoof Behemoth"],
        &[],
    );
    // Float {G} from Forest so remaining board matches 01a22a80 exactly.
    let forest = view
        .battlefield
        .iter()
        .find(|o| o.name == "Forest")
        .unwrap()
        .id;
    session
        .act_slice(ME, PlayerAction::ActivateManaAbility { source: forest }, 0)
        .unwrap();

    let req = asked_with_note(&session);
    assert_eq!(req.view.seats[0].mana_pool.green, 1);
    let text = told(&req);
    assert!(
        text.contains("Cast Craterhoof Behemoth"),
        "Craterhoof Behemoth must be offered with floating {{G}} + Kinnan + Talisman + Basalt + Tropical + Minamo:\n{text}"
    );
    send(&mut session, picked(&req, "Cast Craterhoof Behemoth"));
    assert!(
        session
            .observe_view(ME)
            .stack
            .iter()
            .any(|o| o.name == "Craterhoof Behemoth"),
        "Craterhoof Behemoth must land on the stack"
    );
}

/// Cluster 3 (01a22e8b): Mishra's Workshop must NEVER pay for Walking Ballista's
/// `{4}` activated ability (artifact spells only, CR 106.6); under Blood Moon
/// (CR 305.7), Mishra's Workshop becomes a basic Mountain with no abilities,
/// board display notes `(now Mountain, lost other abilities)`, and `{4}` is legal.
#[test]
fn mishras_workshop_blocked_for_ballista_without_blood_moon_and_legal_with_blood_moon() {
    // Without Blood Moon: 3 Islands + Mishra's Workshop cannot pay Ballista {4}.
    let (session_no_bm, _, _) = position(
        &[
            "Mishra's Workshop",
            "Island",
            "Island",
            "Island",
            "Glorious Anthem",
            "Walking Ballista",
        ],
        &[],
        &[],
    );
    let req_no_bm = asked_with_note(&session_no_bm);
    let text_no_bm = told(&req_no_bm);
    assert!(
        !text_no_bm.contains("Activate Walking Ballista"),
        "Mishra's Workshop mana must not be offered for Walking Ballista's activated ability:\n{text_no_bm}"
    );

    // With Blood Moon: Mishra's Workshop is a Mountain ({T}: Add {R}), so 3 Islands + Workshop pays {4}.
    let (mut session_bm, _, _) = position(
        &[
            "Blood Moon",
            "Mishra's Workshop",
            "Island",
            "Island",
            "Island",
            "Glorious Anthem",
            "Walking Ballista",
        ],
        &[],
        &[],
    );
    let req_bm = asked_with_note(&session_bm);
    let text_bm = told(&req_bm);
    assert!(
        text_bm.contains("Mishra's Workshop")
            && text_bm.contains("(now Mountain, lost other abilities)"),
        "Blood Moon'd Mishra's Workshop should show altered subtype/ability note:\n{text_bm}"
    );
    assert!(
        text_bm.contains("Activate Walking Ballista"),
        "under Blood Moon, Mishra's Workshop as Mountain + 3 Islands legally pays Ballista {{4}}:\n{text_bm}"
    );
    send(
        &mut session_bm,
        picked(&req_bm, "Activate Walking Ballista"),
    );
    assert!(
        session_bm
            .observe_view(ME)
            .stack
            .iter()
            .any(|o| o.name == "Walking Ballista"),
        "Walking Ballista ability must activate cleanly under Blood Moon"
    );
}

/// Cluster 4 (01a2307c): An untapped Mana Vault is offered, whereas a truly
/// tapped Mana Vault (after declining its upkeep untap payment) is shown as
/// `(tapped)` and never offered as a mana source.
#[test]
fn tapped_mana_vault_not_offered_as_mana_source() {
    let (mut session, _, _) = position(&["Mountain"], &["Mana Vault", "Mind Stone"], &[]);
    let req_cast = asked_with_note(&session);
    send(&mut session, picked(&req_cast, "Cast Mana Vault"));
    drain_stack(&mut session);

    let req_untapped = asked_with_note(&session);
    let text_untapped = told(&req_untapped);
    assert!(
        text_untapped.contains("Cast Mind Stone"),
        "untapped Mana Vault must pay for Mind Stone:\n{text_untapped}"
    );

    // Tap Mana Vault for {C}{C}{C}.
    let vault = req_untapped
        .view
        .battlefield
        .iter()
        .find(|o| o.name == "Mana Vault")
        .unwrap()
        .id;
    session
        .act_slice(
            ME,
            PlayerAction::ActivateAbility {
                source: vault,
                ability_index: 1,
            },
            0,
        )
        .unwrap();

    // Advance to seat 0's next FirstMain, declining Mana Vault's upkeep {4} untap trigger.
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && v.phase == Phase::FirstMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });

    let req_tapped = asked_with_note(&session);
    let text_tapped = told(&req_tapped);
    assert!(
        text_tapped.contains("Mana Vault · Artifact · tapped"),
        "tapped Mana Vault must be displayed as tapped:\n{text_tapped}"
    );
    assert!(
        !text_tapped.contains("Cast Mind Stone")
            && !text_tapped.contains("Generate mana with Mana Vault")
            && !text_tapped.contains("Activate Mana Vault"),
        "tapped Mana Vault must never be offered as a mana source:\n{text_tapped}"
    );
}

/// Cluster 5a (01a22e12): Tinker with sole artifact Black Lotus, Ancient Tomb,
/// and Underground Sea must tap the lands (never Black Lotus in primary or
/// alternate payment options) and sacrifice Black Lotus cleanly to Tinker.
#[test]
fn tinker_preserves_sole_black_lotus_and_taps_lands_instead() {
    let (mut session, _, _) = position(
        &["Black Lotus", "Ancient Tomb", "Underground Sea"],
        &["Tinker"],
        &[],
    );
    let req = asked_with_note(&session);
    let text = told(&req);
    let tinker_lines: Vec<&str> = text.lines().filter(|l| l.contains("Cast Tinker")).collect();
    assert!(
        !tinker_lines.is_empty(),
        "Tinker must be offered using Ancient Tomb + Underground Sea:\n{text}"
    );
    assert!(
        tinker_lines.iter().all(|l| !l.contains("Black Lotus")),
        "no Tinker payment option may sacrifice sole artifact Black Lotus:\n{text}"
    );

    send(&mut session, picked(&req, "Cast Tinker"));
    // Engine should now ask which artifact to sacrifice, with Black Lotus still on board.
    let Pending::ChooseCards {
        prompt: ChoicePrompt::CostSacrifice,
        options,
        ..
    } = session.pending().clone()
    else {
        panic!("expected Sacrifice choice after tapping lands for Tinker");
    };
    let lotus = session
        .observe_view(ME)
        .battlefield
        .iter()
        .find(|o| o.name == "Black Lotus")
        .expect("Black Lotus must still be on battlefield to sacrifice for Tinker")
        .id;
    assert!(options.contains(&lotus));
    session
        .act_slice(
            ME,
            PlayerAction::ChooseObjects {
                objects: vec![lotus],
            },
            0,
        )
        .unwrap();
    assert!(
        session
            .observe_view(ME)
            .stack
            .iter()
            .any(|o| o.name == "Tinker"),
        "Tinker must land cleanly on the stack after sacrificing Black Lotus"
    );
}

/// Cluster 5b: Tinker is NOT offered when the sole artifact is the only mana
/// source, IS offered when a second artifact remains to sacrifice, and handles
/// multi-Lotus-Petal exhaustion cleanly.
#[test]
fn tinker_sole_artifact_unavailable_and_multi_artifact_cases() {
    // Lone Black Lotus -> Tinker must NOT be offered.
    let (solo_session, _, _) = position(&["Black Lotus"], &["Tinker"], &[]);
    let solo_text = told(&asked_with_note(&solo_session));
    assert!(
        !solo_text.contains("Cast Tinker"),
        "Tinker must not be offered when sole Black Lotus is the only mana source:\n{solo_text}"
    );

    // Black Lotus + tapped Mox Sapphire -> Black Lotus pays {2}{U}, Mox Sapphire is sacrificed.
    let (mut two_art, view_two, _) = position(&["Black Lotus", "Mox Sapphire"], &["Tinker"], &[]);
    let mox = view_two
        .battlefield
        .iter()
        .find(|o| o.name == "Mox Sapphire")
        .unwrap()
        .id;
    two_art
        .act_slice(
            ME,
            PlayerAction::ActivateAbility {
                source: mox,
                ability_index: 0,
            },
            0,
        )
        .unwrap();
    let two_text = told(&asked_with_note(&two_art));
    assert!(
        two_text.contains("Cast Tinker"),
        "Tinker must be offered when Mox Sapphire remains to sacrifice:\n{two_text}"
    );

    // Two Lotus Petals + Island -> cannot pay {2}{U} and still leave an artifact.
    let (petals_only, _, _) = position(&["Lotus Petal", "Lotus Petal", "Island"], &["Tinker"], &[]);
    let petals_text = told(&asked_with_note(&petals_only));
    assert!(
        !petals_text.contains("Cast Tinker"),
        "two Lotus Petals + Island cannot pay Tinker and leave an artifact:\n{petals_text}"
    );

    // Two Lotus Petals + Ancient Tomb + Island -> valid plan leaving at least 1 Petal.
    let (petals_tomb, _, _) = position(
        &["Lotus Petal", "Lotus Petal", "Ancient Tomb", "Island"],
        &["Tinker"],
        &[],
    );
    let petals_tomb_text = told(&asked_with_note(&petals_tomb));
    assert!(
        petals_tomb_text.contains("Cast Tinker"),
        "two Lotus Petals + Ancient Tomb + Island must offer Tinker:\n{petals_tomb_text}"
    );
}

/// Helper to cast `count` Shocks targeting THEM so `count` cards land in ME's graveyard.
fn fill_graveyard_with_shocks(session: &mut Session, count: usize) {
    for _ in 0..count {
        let req = asked_with_note(session);
        send(session, picked(&req, "Cast Shock"));
        if matches!(session.pending(), Pending::ChooseTargets { .. }) {
            session
                .act_slice(
                    ME,
                    PlayerAction::ChooseTargets {
                        objects: Vec::new(),
                        players: vec![THEM],
                    },
                    0,
                )
                .unwrap();
        }
        drain_stack(session);
    }
}

/// Cluster 6a (01a23104): Dig Through Time with 5 Islands and 3 graveyard cards
/// displays its full CR 601.2f cost `{6}{U}{U}` with delve explanation (not bare
/// `{3}{U}{U}`), explains delve cost + cancellation in the delve prompt, and
/// casts cleanly when exiling 3 cards.
#[test]
fn dig_through_time_reach_and_delve_prompt_explain_full_cost_and_exile_requirement() {
    let (mut session, _, _) = position(
        &[
            "Mountain", "Mountain", "Mountain", "Island", "Island", "Island", "Island", "Island",
        ],
        &["Shock", "Shock", "Shock", "Dig Through Time"],
        &[],
    );
    fill_graveyard_with_shocks(&mut session, 3);

    let req = asked_with_note(&session);
    let text = told(&req);
    let dig_line = text
        .lines()
        .find(|l| l.contains("Cast Dig Through Time"))
        .unwrap_or_else(|| panic!("expected Dig Through Time option:\n{text}"));
    assert!(
        dig_line.contains("{6}{U}{U}"),
        "Dig Through Time must display full {{6}}{{U}}{{U}} cost:\n{dig_line}"
    );
    assert!(
        dig_line.contains("plans {3}{U}{U} mana + exiling 3 cards from your graveyard with delve"),
        "Dig Through Time must explain planned mana + delve exiles:\n{dig_line}"
    );

    send(&mut session, picked(&req, "Cast Dig Through Time"));
    let Pending::ChooseCards {
        prompt: ChoicePrompt::Delve,
        options,
        ..
    } = session.pending().clone()
    else {
        panic!("expected ChoicePrompt::Delve when casting Dig Through Time");
    };
    let delve_req = asked_with_note(&session);
    let delve_text = told(&delve_req);
    assert!(
        delve_text.contains("spell cost {6}{U}{U}")
            && delve_text.contains("each exiled card pays {1}")
            && delve_text.contains("the cast is cancelled"),
        "delve prompt must explain spell cost, {{1}} reduction, and cancellation:\n{delve_text}"
    );

    session
        .act_slice(
            ME,
            PlayerAction::ChooseObjects {
                objects: options.into_iter().take(3).collect(),
            },
            0,
        )
        .unwrap();
    assert!(
        session
            .observe_view(ME)
            .stack
            .iter()
            .any(|o| o.name == "Dig Through Time"),
        "Dig Through Time must land on the stack after exiling 3 graveyard cards"
    );
}

/// Cluster 6b (01a229c6-95e6): Dig Through Time in `legal.castable` with only
/// `{U}{U}{U}` floating + 5 graveyard cards must state that delve exiles are
/// required rather than saying bare `(paid from your pool)`.
#[test]
fn dig_through_time_castable_from_partial_pool_mentions_delve_exile_requirement() {
    let (mut session, _, _) = position(
        &[
            "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Island", "Island",
            "Island",
        ],
        &[
            "Shock",
            "Shock",
            "Shock",
            "Shock",
            "Shock",
            "Dig Through Time",
        ],
        &[],
    );
    fill_graveyard_with_shocks(&mut session, 5);
    let islands: Vec<ObjectId> = session
        .observe_view(ME)
        .battlefield
        .iter()
        .filter(|o| o.name == "Island")
        .map(|o| o.id)
        .collect();
    for island in islands {
        session
            .act_slice(ME, PlayerAction::ActivateManaAbility { source: island }, 0)
            .unwrap();
    }

    let req = asked_with_note(&session);
    let text = told(&req);
    let dig_line = text
        .lines()
        .find(|l| l.contains("Cast Dig Through Time"))
        .unwrap_or_else(|| panic!("expected castable Dig Through Time option:\n{text}"));
    assert!(
        dig_line.contains("{6}{U}{U}")
            && dig_line.contains(
                "paid from your pool + exiling at least 5 cards from your graveyard with delve"
            ),
        "partial-pool delve cast must disclose mandatory delve exiles:\n{dig_line}"
    );
}

/// Dig Through Time with five Islands, the Mountains spent on Shocks: the
/// reach taps all five for {3}{U}{U}, and the delve question asked for any number of cards, so
/// choosing none left {6}{U}{U} against five floating and the cast was
/// taken back (report 01a23104). The question says how many it needs.
#[test]
fn a_delve_question_after_every_land_is_tapped_says_how_many_cards_it_needs() {
    let (mut session, _, _) = position(
        &[
            "Mountain", "Mountain", "Mountain", "Island", "Island", "Island", "Island", "Island",
        ],
        &["Shock", "Shock", "Shock", "Dig Through Time"],
        &[],
    );
    fill_graveyard_with_shocks(&mut session, 3);
    let req = asked_with_note(&session);
    send(&mut session, picked(&req, "Cast Dig Through Time"));
    assert!(
        matches!(
            session.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Delve,
                ..
            }
        ),
        "the delve question, not {:?}",
        session.pending()
    );
    let delve_text = told(&asked_with_note(&session));
    assert!(
        delve_text.contains("exile at least 3"),
        "the delve question names the fewest cards that leave the cast payable:\n{delve_text}"
    );
}

/// Coruscation Mage's offspring {2} beside three Mountains: the Mage's
/// {1}{R} and the offspring are {3}{R} in all, more than three Mountains
/// make. The yes was taken and the cast taken back (report 01a239aa); the
/// question now says what the whole cast would cost.
#[test]
fn an_offspring_question_says_when_the_whole_cast_is_out_of_reach() {
    let (mut session, _, _) = position(
        &["Mountain", "Mountain", "Mountain"],
        &["Coruscation Mage"],
        &[],
    );
    let req = asked_with_note(&session);
    send(&mut session, picked(&req, "Cast Coruscation Mage"));
    let mut text = String::new();
    for _ in 0..4 {
        if let Pending::YesNo { .. } = session.pending() {
            text = told(&asked_with_note(&session));
            break;
        }
        drain_stack(&mut session);
    }
    assert!(
        text.contains("With it this cast costs {3}{R} in all"),
        "the offspring question names the whole price:\n{text}"
    );
}
