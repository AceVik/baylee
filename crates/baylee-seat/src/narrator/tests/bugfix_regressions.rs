//! End-to-end session regression tests for confirmed seat/narrator bugs:
//! C35, C40, C45q85, C46, C57, C58, C59, C61, C68, C72, C73.

use super::carbon::{picked, send};
use super::carbon_b4::{asked_with_note, told};
use super::*;
use crate::wake::tests::played::position;
use baylee_core::mana::ManaColor;
use baylee_core::preset::{DeckEntry, FormatId, GamePreset, SeatController};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_view::{Phase, Step};

fn pick_containing(request: &Request, needle: &str) -> Act {
    let wake = Narrator::new(&request.context).wake(request, &[], None);
    let opt = wake
        .menu
        .offered()
        .iter()
        .find(|o| o.text.contains(needle))
        .unwrap_or_else(|| panic!("no option containing {needle:?}: {:?}", wake.menu.offered()));
    wake.menu
        .resolve(&Decision {
            ask: Some("q12".into()),
            pick: vec![opt.id.clone()],
            ..Default::default()
        })
        .expect("option resolves")
        .act
}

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
            other => panic!("unexpected setup prompt: {other:?}"),
        };
        session.act_slice(player, action, 0).unwrap();
    }
    panic!("did not reach seat 0 first main");
}

fn pass_until(session: &mut Session, mut stop: impl FnMut(&Session) -> bool) {
    for _ in 0..200 {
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
            Pending::DiscardChoice { player: p, count } => {
                let objects = session
                    .observe_view(p)
                    .hand
                    .iter()
                    .take(count as usize)
                    .map(|c| c.id)
                    .collect();
                PlayerAction::ChooseObjects { objects }
            }
            other => panic!("unexpected pending while advancing: {other:?}"),
        };
        session.act_slice(player, action, 0).unwrap();
    }
    panic!("did not reach target state");
}

fn drain_stack_in_main(session: &mut Session) {
    pass_until(session, |s| {
        let v = s.observe_view(ME);
        matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
            && v.stack.is_empty()
    });
}

/// C35: Kinnan + Basalt Monolith can tap Basalt Monolith standalone AND loop
/// past 3{C} to accumulate >= 5{C} in the same main phase without a mod-4 reset.
#[test]
fn kinnan_basalt_monolith_loops_past_three_colorless_to_five_or_more() {
    let (mut session, view, _) = position(
        &[
            "Kinnan, Bonder Prodigy",
            "Basalt Monolith",
            "Staff of Domination",
        ],
        &["Darksteel Colossus"],
        &[],
    );
    let basalt = view
        .battlefield
        .iter()
        .find(|o| o.name == "Basalt Monolith")
        .expect("Basalt Monolith")
        .id;

    // 1. Standalone mana tap option must be offered at Priority.
    let req0 = asked_with_note(&session);
    let text0 = told(&req0);
    assert!(
        text0.contains(&format!("Basalt Monolith {}", tag(basalt))) && text0.contains("{C}{C}{C}"),
        "expected standalone Basalt Monolith mana ability at priority:\n{text0}"
    );

    // 2. Alternate standalone tap (+4{C} with Kinnan) and `{3}: Untap` (-3{C})
    //    past the old mod-4 ceiling (3{C}) all the way to >= 5{C}.
    for _ in 0..5 {
        let req = asked_with_note(&session);
        send(&mut session, pick_containing(&req, "Add {C}{C}{C}"));
        drain_stack_in_main(&mut session);
        if session.observe_view(ME).seats[0].mana_pool.colorless >= 5 {
            break;
        }
        let req = asked_with_note(&session);
        send(&mut session, pick_containing(&req, "Untap this artifact"));
        drain_stack_in_main(&mut session);
    }
    let after_manual = session.observe_view(ME).seats[0].mana_pool.colorless;
    assert!(
        after_manual >= 5,
        "expected >= 5{{C}} via standalone tap + untap, got {after_manual}"
    );

    // 3. Also verify repeated tap-paid `{3}: Untap (taps Basalt Monolith)` works
    //    even with >= 3{C} already floating (no mod-4 pool drain!).
    //    Untap Basalt first if currently tapped.
    if session
        .observe_view(ME)
        .object(basalt)
        .unwrap()
        .status
        .is_tapped()
    {
        let req = asked_with_note(&session);
        send(&mut session, pick_containing(&req, "Untap this artifact"));
        drain_stack_in_main(&mut session);
    }
    let before_loop = session.observe_view(ME).seats[0].mana_pool.colorless;
    for expected in (before_loop + 1)..=11 {
        let req = asked_with_note(&session);
        let text = told(&req);
        assert!(
            text.contains("Untap this artifact") && text.contains("taps Basalt Monolith"),
            "expected tap-paid untap option even with floating mana:\n{text}"
        );
        send(
            &mut session,
            pick_containing(&req, "Untap this artifact.\" (taps Basalt Monolith"),
        );
        drain_stack_in_main(&mut session);
        assert_eq!(
            session.observe_view(ME).seats[0].mana_pool.colorless,
            expected,
            "each tap-paid untap cycle must net +1{{C}} with no mod-4 reset"
        );
    }

    // 4. With as much floating as the most the seat could spend (Darksteel
    //    Colossus's {11}), the loop is offered no more: it gains without end,
    //    and a model offered it took it until the table stopped it, thirteen
    //    colourless floating (report 01a24792).
    let req = asked_with_note(&session);
    let text = told(&req);
    assert!(
        !text.contains("Untap this artifact.\" (taps Basalt Monolith")
            && !text.contains("\"{T}: Add {C}{C}{C}.\""),
        "no loop past the mana anything could spend:\n{text}"
    );
}

/// Basalt Monolith without Kinnan: tapping it makes {C}{C}{C} and untapping
/// it costs {3}, so the loop makes nothing. Neither its tap on its own nor
/// the untap paid by tapping it is offered (reports 01a22292, 01a24792), and
/// paying {3} to untap it while it stands untapped is not either; a Sol Ring
/// and a Mind Stone are offered on their own (report 01a222f1).
#[test]
fn basalt_monolith_alone_offers_no_loop_and_rocks_are_offered_on_their_own() {
    let (session, _, _) = position(
        &[
            "Basalt Monolith",
            "Sol Ring",
            "Mind Stone",
            "Staff of Domination",
            "Island",
        ],
        &["Darksteel Colossus"],
        &[],
    );
    let req = asked_with_note(&session);
    let offered: Vec<String> = Narrator::new(&req.context)
        .menu(&req)
        .offered()
        .iter()
        .map(|o| o.text.clone())
        .collect();
    assert!(
        !offered
            .iter()
            .any(|o| o.starts_with("Activate Basalt Monolith")),
        "Basalt Monolith offers no loop and no untap while untapped: {offered:#?}"
    );
    for rock in ["Activate Sol Ring", "Activate Mind Stone"] {
        assert!(
            offered.iter().any(|o| o.starts_with(rock)),
            "{rock} on its own: {offered:#?}"
        );
    }
    assert!(
        !offered
            .iter()
            .any(|o| o.contains("Generate mana with Island")),
        "lands stay in the plans: {offered:#?}"
    );
}

/// C57: Kinnan + Birds of Paradise enchanted by Freed from the Real exposes
/// Birds' standalone mana ability and nets > 2 mana in a single main phase.
#[test]
fn kinnan_birds_of_paradise_freed_from_the_real_nets_mana_past_two() {
    let (mut session, view, _) = position(
        &[
            "Kinnan, Bonder Prodigy",
            "Birds of Paradise",
            "Island",
            "Island",
            "Island",
        ],
        &["Freed from the Real"],
        &[],
    );
    let birds = view
        .battlefield
        .iter()
        .find(|o| o.name == "Birds of Paradise")
        .expect("Birds")
        .id;
    let freed = view
        .hand
        .iter()
        .find(|c| c.name == "Freed from the Real")
        .expect("Freed from the Real")
        .id;

    // Cast Freed from the Real enchanting Birds of Paradise.
    let req = asked_with_note(&session);
    send(
        &mut session,
        picked(&req, &format!("Cast Freed from the Real {}", tag(freed))),
    );
    session
        .act_slice(
            ME,
            PlayerAction::ChooseTargets {
                objects: vec![birds],
                players: Vec::new(),
            },
            0,
        )
        .expect("target Birds");
    drain_stack_in_main(&mut session);

    // Advance to seat 0's next turn so Birds of Paradise has no summoning sickness.
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && v.phase == Phase::FirstMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });

    // Standalone Birds mana ability is offered at Priority.
    let req = asked_with_note(&session);
    let text = told(&req);
    assert!(
        text.contains(&format!("Birds of Paradise {}", tag(birds))),
        "expected standalone Birds of Paradise mana option with Freed attached:\n{text}"
    );

    // Loop: tap Birds for {U} (+Kinnan {U} = {U}{U}), untap with Freed (-{U}), repeat -> >= 3{U}!
    for target_blue in 1..=3 {
        let req = asked_with_note(&session);
        send(
            &mut session,
            pick_containing(&req, &format!("Birds of Paradise {}", tag(birds))),
        );
        if matches!(session.pending(), Pending::ChooseColor { .. }) {
            session
                .act_slice(ME, PlayerAction::ChooseColor(ManaColor::Blue), 0)
                .unwrap();
        }
        drain_stack_in_main(&mut session);
        let req = asked_with_note(&session);
        send(
            &mut session,
            pick_containing(&req, "Untap enchanted creature"),
        );
        drain_stack_in_main(&mut session);
        assert_eq!(
            session.observe_view(ME).seats[0].mana_pool.blue,
            target_blue
        );
    }
    assert!(session.observe_view(ME).seats[0].mana_pool.blue >= 3);
}

/// C40: Isochron Scepter (imprinted Dramatic Reversal) and Dramatic Reversal in
/// hand expose standalone mana abilities on Elvish Mystic and Arcane Signet.
#[test]
#[allow(clippy::too_many_lines)]
fn isochron_scepter_and_dramatic_reversal_offer_standalone_nonland_mana() {
    // 1. Dramatic Reversal in hand with Elvish Mystic + Arcane Signet on board.
    let (mut session, _, _) = position(
        &["Elvish Mystic", "Arcane Signet", "Island"],
        &["Dramatic Reversal"],
        &[],
    );
    // Advance one full turn cycle so Elvish Mystic is unsick.
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && v.phase == Phase::FirstMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });
    let req = asked_with_note(&session);
    let text = told(&req);
    assert!(
        text.contains("Activate Elvish Mystic"),
        "expected standalone Elvish Mystic with Dramatic Reversal in hand:\n{text}"
    );
    assert!(
        text.contains("Activate Arcane Signet"),
        "expected standalone Arcane Signet with Dramatic Reversal in hand:\n{text}"
    );

    // 2. Isochron Scepter with Dramatic Reversal imprinted on battlefield.
    let (mut session, view, _) = position(
        &["Elvish Mystic", "Arcane Signet", "Island", "Island"],
        &["Isochron Scepter", "Dramatic Reversal"],
        &[],
    );
    let scepter = view
        .hand
        .iter()
        .find(|c| c.name == "Isochron Scepter")
        .expect("Isochron Scepter")
        .id;
    let reversal = view
        .hand
        .iter()
        .find(|c| c.name == "Dramatic Reversal")
        .expect("Dramatic Reversal")
        .id;
    let req = asked_with_note(&session);
    send(
        &mut session,
        picked(&req, &format!("Cast Isochron Scepter {}", tag(scepter))),
    );
    // Resolve ETB Imprint trigger and exile Dramatic Reversal.
    for _ in 0..20 {
        let pending = session.pending().clone();
        let player = pending.asked().expect("playable");
        match pending {
            Pending::Priority { .. } => {
                if session.observe_view(ME).stack.is_empty()
                    && session
                        .observe_view(ME)
                        .exile
                        .iter()
                        .flatten()
                        .any(|o| o.id == reversal)
                {
                    break;
                }
                session
                    .act_slice(player, PlayerAction::PassPriority, 0)
                    .unwrap();
            }
            Pending::YesNo { .. } => {
                session
                    .act_slice(player, PlayerAction::YesNo(true), 0)
                    .unwrap();
            }
            Pending::ChooseCards { options, .. } => {
                assert!(options.contains(&reversal));
                session
                    .act_slice(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: vec![reversal],
                        },
                        0,
                    )
                    .unwrap();
            }
            other => panic!("unexpected imprint prompt: {other:?}"),
        }
    }
    // Advance to seat 0's next turn so Elvish Mystic and Scepter are untapped and unsick.
    let t = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > t
            && v.active == ME
            && v.phase == Phase::FirstMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });
    let req = asked_with_note(&session);
    let text = told(&req);
    assert!(
        text.contains("Activate Elvish Mystic"),
        "expected standalone Elvish Mystic with Scepter+Reversal:\n{text}"
    );
    assert!(
        text.contains("Activate Arcane Signet"),
        "expected standalone Arcane Signet with Scepter+Reversal:\n{text}"
    );
}

/// C68 q34 / C72 q53: With Arbor Elf + 2 Forests, tapping a Forest standalone
/// is offered so the seat can float {G}, untap the Forest with Arbor Elf, and
/// cast a 3-mana green creature.
#[test]
fn arbor_elf_and_two_forests_casts_three_mana_spell_via_standalone_forest_tap() {
    let (mut session, _, _) =
        position(&["Arbor Elf", "Forest", "Forest"], &["Yavimaya Elder"], &[]);
    // Advance one turn cycle so Arbor Elf is unsick.
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && v.phase == Phase::FirstMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });

    // Step 1: Tap a Forest standalone to float {G}.
    let req1 = asked_with_note(&session);
    let text1 = told(&req1);
    assert!(
        text1.contains("Generate mana with Forest"),
        "expected standalone Forest mana option with unsick Arbor Elf:\n{text1}"
    );
    let tapped_forest = match picked(&req1, "Generate mana with Forest") {
        Act::Now(PlayerAction::ActivateManaAbility { source }) => {
            session
                .act_slice(ME, PlayerAction::ActivateManaAbility { source }, 0)
                .unwrap();
            source
        }
        other => panic!("expected ActivateManaAbility, got {other:?}"),
    };
    assert_eq!(session.observe_view(ME).seats[0].mana_pool.green, 1);

    // Step 2: Activate Arbor Elf targeting that tapped Forest.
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
    drain_stack_in_main(&mut session);

    // Step 3: Now Yavimaya Elder ({1}{G}{G}) is offered and castable!
    let req3 = asked_with_note(&session);
    let text3 = told(&req3);
    assert!(
        text3.contains("Cast Yavimaya Elder"),
        "expected 3-mana Yavimaya Elder castable off 2 Forests + Arbor Elf:\n{text3}"
    );
    send(&mut session, picked(&req3, "Cast Yavimaya Elder"));
    assert!(
        session
            .observe_view(ME)
            .stack
            .iter()
            .any(|o| o.name == "Yavimaya Elder")
    );
}

/// C45 q85: Tolarian Academy's standalone mana ability is offered when Black
/// Lotus is on the battlefield, allowing floating {U}{U} before sacrificing
/// Black Lotus for 3 mana (5 total mana).
#[test]
fn tolarian_academy_standalone_tap_before_black_lotus_makes_five_mana() {
    let (mut session, _, _) = position(&["Tolarian Academy", "Black Lotus", "Sol Ring"], &[], &[]);
    let req = asked_with_note(&session);
    let text = told(&req);
    assert!(
        text.contains("Activate Tolarian Academy"),
        "expected standalone Tolarian Academy with Black Lotus on board:\n{text}"
    );
    send(&mut session, picked(&req, "Activate Tolarian Academy"));
    assert_eq!(session.observe_view(ME).seats[0].mana_pool.blue, 2);

    let req2 = asked_with_note(&session);
    send(&mut session, picked(&req2, "Activate Black Lotus"));
    session
        .act_slice(ME, PlayerAction::ChooseColor(ManaColor::Red), 0)
        .unwrap();
    let pool = session.observe_view(ME).seats[0].mana_pool;
    assert_eq!((pool.blue, pool.red, pool.total()), (2, 3, 5));
}

/// Ordinary boards without untap/sacrifice synergies must not bloat Priority
/// menus with standalone zero-cost mana taps.
#[test]
fn ordinary_lands_do_not_offer_standalone_mana_abilities() {
    let (session, _, _) = position(&["Forest", "Forest", "Mountain"], &["Grizzly Bears"], &[]);
    let req = asked_with_note(&session);
    let text = told(&req);
    assert!(
        !text.contains("Generate mana with Forest")
            && !text.contains("Generate mana with Mountain"),
        "ordinary board must not offer standalone land taps:\n{text}"
    );
}

/// C46: Burst Lightning with {R} already floating and 4 untapped Mountains
/// offers BOTH the pool-paid base cast AND the kicked {4}{R} option tapping 4 Mountains.
#[test]
fn burst_lightning_offers_kicker_when_red_mana_floats_with_four_mountains() {
    let (mut session, view, _) = position(
        &["Mountain", "Mountain", "Mountain", "Mountain", "Mountain"],
        &["Burst Lightning"],
        &[],
    );
    let first_mountain = view
        .battlefield
        .iter()
        .find(|o| o.name == "Mountain")
        .expect("Mountain")
        .id;
    session
        .act_slice(
            ME,
            PlayerAction::ActivateManaAbility {
                source: first_mountain,
            },
            0,
        )
        .unwrap();
    assert_eq!(session.observe_view(ME).seats[0].mana_pool.red, 1);

    let req = asked_with_note(&session);
    let Pending::Priority { legal, .. } = &req.pending else {
        panic!("expected Priority");
    };
    let reaches = crate::wake::reachable(&req.view, legal);
    assert!(
        reaches
            .iter()
            .any(|r| r.way == Some(crate::wake::Way::Kicker) && r.plan.steps.len() == 4),
        "expected kicked Burst Lightning reach tapping 4 Mountains: {reaches:?}"
    );
    let text = told(&req);
    assert!(
        text.contains("Cast Burst Lightning") && text.contains("paid from your pool"),
        "expected pool-paid base Burst Lightning:\n{text}"
    );
    assert!(
        text.contains("with its kicker for {4}{R}") && text.contains("taps "),
        "expected kicked Burst Lightning option:\n{text}"
    );
}

/// C59 / C68 q126: Yeva, Nature's Herald lets seat 0 cast green creatures from
/// hand and the command zone during the opponent's turn and during Declare
/// Blockers, while non-green creatures remain excluded.
#[test]
fn yeva_grants_flash_to_green_creatures_in_hand_and_command_zone() {
    let mut session = commander_position(
        &[
            "Yeva, Nature's Herald",
            "Forest",
            "Forest",
            "Forest",
            "Forest",
            "Forest",
            "Plains",
            "Plains",
            "Plains",
            "Plains",
            "Plains",
        ],
        &["Elder Gargaroth", "Serra Angel"],
        &["Toski, Bearer of Secrets"],
        &["Grizzly Bears"],
    );

    // Advance to P2's Declare Attackers -> P2 attacks with Grizzly Bears ->
    // seat 0 declares no blockers -> Priority in Declare Blockers on P2's turn!
    let mut reached_blockers = false;
    for _ in 0..200 {
        let v = session.observe_view(ME);
        let pending = session.pending().clone();
        if v.active == THEM
            && v.step == Step::DeclareBlockers
            && matches!(pending, Pending::Priority { player, .. } if player == ME)
        {
            reached_blockers = true;
            break;
        }
        let player = pending.asked().expect("playable");
        let action = match pending {
            Pending::Priority { .. } => PlayerAction::PassPriority,
            Pending::ChooseAttackers { attackers, .. }
                if player == THEM && !attackers.is_empty() =>
            {
                PlayerAction::DeclareAttackers {
                    attackers: vec![(attackers[0], baylee_core::ids::Defender::Player(ME))],
                }
            }
            Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
                attackers: Vec::new(),
            },
            Pending::ChooseBlockers { .. } => PlayerAction::DeclareBlockers {
                blockers: Vec::new(),
            },
            Pending::DiscardChoice { player: p, count } => {
                let objects = session
                    .observe_view(p)
                    .hand
                    .iter()
                    .take(count as usize)
                    .map(|c| c.id)
                    .collect();
                PlayerAction::ChooseObjects { objects }
            }
            other => panic!("unexpected pending: {other:?}"),
        };
        session.act_slice(player, action, 0).unwrap();
    }
    assert!(reached_blockers, "did not reach P2's Declare Blockers");

    let req = asked_with_note(&session);
    let text = told(&req);
    assert!(
        text.contains("Cast Elder Gargaroth"),
        "green creature in hand must be offered during Declare Blockers under Yeva:\n{text}"
    );
    assert!(
        text.contains("Cast your commander Toski, Bearer of Secrets"),
        "green commander in command zone must be offered during Declare Blockers under Yeva:\n{text}"
    );
    assert!(
        !text.contains("Cast Serra Angel"),
        "non-green creature must NOT be offered at instant speed under Yeva:\n{text}"
    );

    // Also advance to P2's End step and verify again on opponent's turn outside combat.
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.active == THEM
            && v.step == Step::End
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });
    let req_end = asked_with_note(&session);
    let text_end = told(&req_end);
    assert!(
        text_end.contains("Cast Elder Gargaroth")
            && text_end.contains("Cast your commander Toski, Bearer of Secrets")
            && !text_end.contains("Cast Serra Angel"),
        "expected green creatures offered and Serra Angel excluded at P2 end step:\n{text_end}"
    );
}

/// C73: With Mountain + Ancient Tomb on the battlefield and Sol Ring +
/// Siege-Gang Commander in hand, Priority offers BOTH tapping Mountain AND
/// tapping Ancient Tomb to cast Sol Ring so red mana can be preserved.
#[test]
fn ancient_tomb_alternative_offered_for_sol_ring_preserving_mountain() {
    let (session, _, _) = position(
        &["Mountain", "Ancient Tomb"],
        &["Sol Ring", "Siege-Gang Commander"],
        &[],
    );
    let req = asked_with_note(&session);
    let text = told(&req);
    let sol_lines: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("Cast Sol Ring"))
        .collect();
    assert!(
        sol_lines.iter().any(|l| l.contains("taps Mountain")),
        "expected default Mountain tap plan for Sol Ring:\n{text}"
    );
    assert!(
        sol_lines.iter().any(|l| l.contains("taps Ancient Tomb")),
        "expected alternate Ancient Tomb tap plan for Sol Ring to preserve red:\n{text}"
    );
}

/// C61: With Delighted Halfling + Forest + Tropical Island untapped and
/// legendary Kinnan in the command zone, Priority offers a cast option tapping
/// Delighted Halfling for legendary-uncounterable mana.
#[test]
fn delighted_halfling_uncounterable_option_offered_for_legendary_kinnan() {
    let mut session = commander_position(
        &["Delighted Halfling", "Forest", "Tropical Island"],
        &[],
        &["Kinnan, Bonder Prodigy"],
        &[],
    );
    // Advance one full turn cycle so Delighted Halfling has no summoning sickness.
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && v.phase == Phase::FirstMain
            && matches!(s.pending(), Pending::Priority { player, .. } if *player == ME)
    });

    let req = asked_with_note(&session);
    let text = told(&req);
    let kinnan_lines: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("Kinnan, Bonder Prodigy") && l.contains("Cast "))
        .collect();
    assert!(
        kinnan_lines
            .iter()
            .any(|l| l.contains("Delighted Halfling")),
        "expected an option casting Kinnan with Delighted Halfling:\n{text}"
    );
    // Execute the Delighted Halfling option and verify Kinnan lands on the stack!
    send(&mut session, pick_containing(&req, "Delighted Halfling"));
    assert!(
        session
            .observe_view(ME)
            .stack
            .iter()
            .any(|o| o.name == "Kinnan, Bonder Prodigy"),
        "Kinnan should be cast using Delighted Halfling's legendary mana ability"
    );
}

/// C58: Brazen Collector's attack trigger adds persistent {R} until end of turn;
/// `ManaPoolView::until_end_of_turn` tracks it and the narrator does NOT claim
/// it empties at the end of the step, while ordinary mana still prints the
/// CR 500.5 step-end reminder.
#[test]
fn brazen_collector_persistent_mana_display_vs_ordinary_mana() {
    let (mut session, _, _) = position(&["Brazen Collector", "Forest"], &["Shock"], &[]);
    // Advance one turn cycle so Brazen Collector can attack without summoning sickness.
    let start_turn = session.observe_view(ME).turn;
    pass_until(&mut session, |s| {
        let v = s.observe_view(ME);
        v.turn > start_turn
            && v.active == ME
            && matches!(s.pending(), Pending::ChooseAttackers { player, .. } if *player == ME)
    });
    let collector = session
        .observe_view(ME)
        .battlefield
        .iter()
        .find(|o| o.name == "Brazen Collector")
        .expect("Brazen Collector")
        .id;
    session
        .act_slice(
            ME,
            PlayerAction::DeclareAttackers {
                attackers: vec![(collector, baylee_core::ids::Defender::Player(THEM))],
            },
            0,
        )
        .unwrap();
    // Resolve Brazen Collector's attack trigger (adds {R} until end of turn).
    drain_stack_in_main(&mut session);

    let req = asked_with_note(&session);
    assert_eq!(req.view.seats[0].mana_pool.red, 1);
    assert_eq!(
        req.view.seats[0].mana_pool.until_end_of_turn[ManaColor::Red.index()],
        1,
        "gamehost view must expose Brazen Collector's persistent {{R}}"
    );
    let text = told(&req);
    assert!(
        text.contains("stays until end of turn")
            && text.contains("does not empty at the end of this step"),
        "persistent {{R}} must be described as staying until end of turn:\n{text}"
    );
    assert!(
        !text.contains("unspent mana empties at the end of this step"),
        "persistent-only pool must not claim mana empties at step end:\n{text}"
    );

    // Tap Forest for ordinary {G} alongside persistent {R} -> mixed note.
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
        text_mixed.contains("{R} stays until end of turn")
            && text_mixed.contains("ordinary unspent mana empties at the end of this step"),
        "mixed pool should distinguish persistent {{R}} from ordinary {{G}}:\n{text_mixed}"
    );

    // Ordinary-only pool still prints the standard CR 500.5 step-end reminder.
    let (mut plain_session, plain_view, _) = position(&["Forest"], &["Giant Growth"], &[]);
    let f = plain_view
        .battlefield
        .iter()
        .find(|o| o.name == "Forest")
        .unwrap()
        .id;
    plain_session
        .act_slice(ME, PlayerAction::ActivateManaAbility { source: f }, 0)
        .unwrap();
    let plain_req = asked_with_note(&plain_session);
    let plain_text = told(&plain_req);
    assert!(
        plain_text.contains("unspent mana empties at the end of this step (CR 500.5)"),
        "ordinary floating mana must keep CR 500.5 step-end reminder:\n{plain_text}"
    );
}

/// Owner, 09.12.2026: which mana stays up is the caster's call. Over two
/// Forests and two Islands, a green two-drop is offered both ways: tapping
/// both Forests, which keeps {U}{U} up (for a Counterspell in hand, or the
/// bluff of one), and tapping a Forest and an Island. Before, the seat saw
/// one way to tap and took it.
#[test]
fn a_cast_is_offered_keeping_either_colour_up() {
    for hand in [
        &["Grizzly Bears"][..],
        &["Grizzly Bears", "Counterspell"][..],
    ] {
        let (session, _, _) = position(&["Forest", "Forest", "Island", "Island"], hand, &[]);
        let text = told(&asked_with_note(&session));
        let bears: Vec<&str> = text
            .lines()
            .filter(|l| l.contains("Cast Grizzly Bears"))
            .collect();
        assert!(
            bears
                .iter()
                .any(|l| l.matches("Forest").count() == 2 && !l.contains("Island")),
            "a cast that keeps both Islands up ({hand:?}):\n{text}"
        );
        assert!(
            bears
                .iter()
                .any(|l| l.contains("Forest") && l.contains("Island")),
            "a cast that keeps a Forest up ({hand:?}):\n{text}"
        );
    }
}
