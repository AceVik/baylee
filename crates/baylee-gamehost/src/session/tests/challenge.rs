use super::*;
use crate::record::{self, Line, Source};
use baylee_engine::choice::PriorityHold;

fn setup() -> GamePreset {
    let mut preset = test_preset();
    preset.house_rules.challenge_policy_seed = Some(9_001);
    preset.house_rules.starting_player = Some(0);
    preset.house_rules.decision_timeout_secs = 0;
    preset.house_rules.reconnect_window_secs = 0;
    preset.house_rules.time_extension_votes = false;
    preset.seats[0].starting_life = Some(4);
    let entry = |name| DeckEntry {
        card: baylee_cards::decks::by_name(name).expect("tested card"),
        print: PrintRef::new(0),
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    };
    preset.seats[1].controller = SeatController::Ai(AIProfile {
        foresight: 0,
        ..AIProfile::CASUAL
    });
    preset.seats[1].starting_battlefield = vec![entry("Mountain"); 4];
    preset.seats[1].starting_hand = Some(vec![
        entry("Shock"),
        entry("Lightning Bolt"),
        entry("Shock"),
        entry("Mountain"),
    ]);
    preset
}

fn recorded(preset: &GamePreset) -> Session {
    let mut session = Session::new_recorded(preset, baylee_build::short()).unwrap();
    session.describe(uuid::Uuid::now_v7().to_string(), vec![]);
    session.discard_frames();
    session
}

fn house_inputs(bytes: &[u8]) -> Vec<PlayerAction> {
    std::str::from_utf8(bytes)
        .unwrap()
        .lines()
        .filter_map(|line| match serde_json::from_str::<Line>(line).unwrap() {
            Line::Input {
                by: Source::House,
                action,
                ..
            } => Some(action),
            _ => None,
        })
        .collect()
}

#[test]
fn fixed_challenge_survives_new_ids_ui_settings_and_process_resumption() {
    let preset = setup();
    let mut plain = recorded(&preset);
    let mut changed = recorded(&preset);
    let human = PlayerId::new(0);
    let player = HeuristicAgent::new(AIProfile::STEADY).with_seed(17);
    let mut original = Vec::new();
    let mut interrupted = Vec::new();
    let mut resumed = false;
    for step in 0..256 {
        plain.pump_at_most(32);
        changed.pump_at_most(32);
        // The engine's full hash also counts accepted setting inputs. Compare
        // the actual table here; each full hash is verified against its own replay below.
        assert_eq!(
            record::seen(plain.engine.state()),
            record::seen(changed.engine.state()),
            "step {step}"
        );
        original.extend(plain.take_record());
        interrupted.extend(changed.take_record());
        if matches!(plain.engine.pending(), Pending::GameOver(_)) {
            assert!(resumed, "the resumption was exercised before the end");
            assert!(house_inputs(&original).len() > 3);
            assert_eq!(house_inputs(&original), house_inputs(&interrupted));
            assert_eq!(
                record::replay(&original).unwrap().engine.snapshot_hash(),
                plain.snapshot_hash()
            );
            assert_eq!(
                record::replay(&interrupted).unwrap().engine.snapshot_hash(),
                changed.snapshot_hash()
            );
            return;
        }
        let Some((pending, view)) = plain.table().view_for(human) else {
            continue;
        };
        // Repeatedly choosing the already-active UI setting changes transport seq,
        // but must never change the policy's noise or restart its internal memory.
        changed
            .act_slice(
                human,
                PlayerAction::SetPriorityHold(PriorityHold::Always),
                0,
            )
            .unwrap();
        assert_eq!(
            plain.table().observe_view(PlayerId::new(1)).seq,
            changed.table().observe_view(PlayerId::new(1)).seq
        );
        let action = player.act(&view, &pending);
        plain.act_slice(human, action.clone(), 0).unwrap();
        changed.act_slice(human, action, 0).unwrap();
        interrupted.extend(changed.take_record());
        changed =
            Session::resume_recorded(&interrupted).expect("fixed opponent verifies on restart");
        changed.describe(uuid::Uuid::now_v7().to_string(), vec![]);
        changed.discard_frames();
        resumed = true;
    }
    panic!("bounded test game did not end");
}

#[test]
fn manual_and_actual_automatic_passes_keep_the_same_opponent_and_resume() {
    let play = |automatic: bool| {
        let mut session = recorded(&setup());
        let human = PlayerId::new(0);
        let mut record = Vec::new();
        let mut passes = 0;
        for _ in 0..256 {
            session.pump_at_most(32);
            record.extend(session.take_record());
            if matches!(session.pending(), Pending::GameOver(_)) {
                assert!(passes > 0, "real priority passing was exercised");
                return (session, record, passes);
            }
            let Some((pending, _)) = session.table().view_for(human) else {
                continue;
            };
            let action = if matches!(pending, Pending::Priority { .. }) {
                passes += 1;
                if automatic {
                    PlayerAction::SetPriorityHold(PriorityHold::UntilEndOfTurn {
                        turn: session.engine.state().turn.number,
                    })
                } else {
                    PlayerAction::PassPriority
                }
            } else {
                session.house_action(human).unwrap()
            };
            let human_seq = session.table().observe_view(human).seq;
            let opponent_seq = session.challenge_decisions;
            session.act_slice(human, action, 0).unwrap();
            assert!(session.table().observe_view(human).seq > human_seq);
            assert_eq!(
                session.challenge_decisions, opponent_seq,
                "a human answer cannot reroll the opponent"
            );
            record.extend(session.take_record());
            // In particular, F6 has now advanced gameplay, unlike repeating Always.
            let mut resumed = Session::resume_recorded(&record)
                .expect("the accepted automation input and fixed opponent resume");
            assert_eq!(resumed.snapshot_hash(), session.snapshot_hash());
            assert_eq!(resumed.challenge_decisions, session.challenge_decisions);
            resumed.describe(uuid::Uuid::now_v7().to_string(), vec![]);
            resumed.discard_frames();
            session = resumed;
        }
        panic!("bounded passive-human fixture did not finish");
    };
    let (manual, manual_record, manual_passes) = play(false);
    let (automatic, automatic_record, automatic_passes) = play(true);
    assert!(
        manual_passes > automatic_passes,
        "F6 actually skipped manual passes"
    );
    assert_eq!(
        house_inputs(&manual_record),
        house_inputs(&automatic_record)
    );
    assert_eq!(
        record::seen(manual.engine.state()),
        record::seen(automatic.engine.state())
    );
}

#[test]
fn a_challenge_never_times_out_replaces_a_human_or_gives_away_its_policy() {
    let mut session = recorded(&setup());
    assert!(session.is_challenge());
    assert!(!session.stand_in(PlayerId::new(0)));
    assert!(!session.take_over(PlayerId::new(1)));
    assert!(session.answer_by_clock(PlayerId::new(0), 0).is_none());
    session.set_fair_scouting(false);
    assert!(session.fair_scouting());
    let public = serde_json::to_string(&session.game_static(PlayerId::new(0))).unwrap();
    assert!(!public.contains("challenge_policy_seed"));
    assert!(!public.contains("9001"));
    assert!(
        session.record_pending() > 0,
        "private record retains the configuration"
    );
}

#[test]
fn a_human_cannot_race_the_frozen_opponents_simultaneous_opening() {
    let mut session = recorded(&setup());
    assert!(session.needs_pump());
    let hash = session.snapshot_hash();
    assert!(
        session
            .act_slice(PlayerId::new(0), PlayerAction::MulliganKeep, 0)
            .is_err()
    );
    assert_eq!(hash, session.snapshot_hash());
    session.pump_at_most(128);
    assert!(!session.needs_pump());
    assert!(
        session
            .act_slice(PlayerId::new(0), PlayerAction::MulliganKeep, 0)
            .is_ok()
    );
}

#[test]
fn conceding_during_a_frozen_opponent_decision_is_legal_and_replayable() {
    let mut session = recorded(&setup());
    assert!(session.needs_pump());
    session
        .act_slice(PlayerId::new(0), PlayerAction::Concede, 0)
        .unwrap();
    let Pending::GameOver(result) = session.pending() else {
        panic!("concession ends the duel without waiting for the opponent");
    };
    assert_eq!(
        result.winner,
        Some(baylee_engine::win::Victor::Player(PlayerId::new(1)))
    );
    let record = session.take_record();
    let restored = Session::resume_recorded(&record).unwrap();
    assert_eq!(restored.snapshot_hash(), session.snapshot_hash());
    assert!(house_inputs(&record).is_empty());
}

#[test]
fn unsafe_challenge_execution_modes_are_refused_before_the_first_hand() {
    let preset = setup();
    let mut changed = preset.clone();
    changed.house_rules.reconnect_window_secs = 1;
    assert!(Session::new(&changed).is_none());
    changed = preset.clone();
    changed.house_rules.decision_timeout_secs = 1;
    assert!(Session::new(&changed).is_none());
    changed = preset.clone();
    changed.house_rules.takebacks = true;
    assert!(Session::new(&changed).is_none());
    changed = preset.clone();
    changed.seats[0].team = Some(1);
    assert!(Session::new(&changed).is_none());
    changed = preset.clone();
    changed.seats[1].controller = SeatController::Open;
    assert!(Session::new(&changed).is_none());
    changed = preset;
    changed.seats[1].controller = SeatController::Ai(AIProfile::EXPERT);
    assert!(
        Session::new(&changed).is_none(),
        "adaptive search is not a frozen policy"
    );
}

/// A challenge whose house paid with a net pick that is not the planner's
/// resumes only when the table seats the same Mana-AI before the record is
/// replayed: the house's answers are recomputed on the way, and they are the
/// net's. (The host seats it in `resume_for_execution_prepared`.)
#[test]
fn a_challenge_paid_by_the_net_resumes_only_with_the_net_seated_first() {
    use baylee_ai::mana::{Engine, ManaSeat, Payment, model};
    let mut preset = setup();
    // Two classes that pay alike: the contrary net never plays the planner's.
    let land = |name| DeckEntry {
        card: baylee_cards::decks::by_name(name).expect("a land"),
        print: PrintRef::new(0),
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    };
    preset.seats[1].starting_battlefield = vec![
        land("Mountain"),
        land("Mountain"),
        land("Snow-Covered Mountain"),
        land("Snow-Covered Mountain"),
    ];
    let seat = || {
        ManaSeat::on(
            Engine::with(model::Model::unverified(&model::contrary(16))),
            Payment::Net,
            Some(0),
        )
    };
    let played = seat();
    let mut session = recorded(&preset);
    session.set_mana_seat(&played);
    let human = PlayerId::new(0);
    let mut record = Vec::new();
    for _ in 0..256 {
        session.pump_at_most(32);
        record.extend(session.take_record());
        if matches!(session.pending(), Pending::GameOver(_)) {
            break;
        }
        if session.table().view_for(human).is_none() {
            continue;
        }
        let action = session.house_action(human).unwrap();
        session.act_slice(human, action, 0).unwrap();
        record.extend(session.take_record());
    }
    assert!(matches!(session.pending(), Pending::GameOver(_)));
    let counts = session.mana_counts().expect("the Mana-AI is seated");
    assert!(
        counts.disagreements > 0 && counts.played_net > 0,
        "the house paid with a pick of the net's that is not the planner's: {counts:?}"
    );

    // The planner's payment against the recorded net's: the replay refuses.
    assert!(
        matches!(
            Session::resume_recorded(&record),
            Err(crate::record::ReplayError::Refused { .. })
        ),
        "the planner would pay differently from the record"
    );
    // The net seated before the replay: the record resumes, to the same game.
    let mut resumed = Session::resume_prepared(&record, |table: &mut Session| {
        table.set_mana_seat(&seat());
    })
    .expect("the same Mana-AI replays the same answers");
    assert_eq!(resumed.snapshot_hash(), session.snapshot_hash());
    // What the replay asked is not the table's to count again.
    assert!(
        resumed
            .mana_counts()
            .is_some_and(|counts| counts.decisions > 0)
    );
    resumed.forget_mana_counts();
    assert_eq!(
        resumed.mana_counts(),
        Some(baylee_ai::mana::Counts::default())
    );
}

/// Foresight cannot change a challenge's house answer, so a challenge played
/// with it on resumes on a table that has it off, which is how the host
/// resumes (`set_foresight` runs after the replay): the frozen opponent has
/// no foresight tier (`challenge::valid`), and a resume recomputes its answers
/// through `house_answer`, which no search reaches.
#[test]
fn a_challenge_played_with_foresight_on_resumes_with_it_off() {
    let preset = setup();
    let play = |foresight: bool| {
        let mut session = recorded(&preset);
        session.set_foresight(foresight);
        session.set_foresight_host(crate::session::foresight::HostForesight::default());
        let human = PlayerId::new(0);
        let mut record = Vec::new();
        for _ in 0..256 {
            session.pump_at_most(32);
            record.extend(session.take_record());
            if matches!(session.pending(), Pending::GameOver(_)) {
                break;
            }
            if session.table().view_for(human).is_none() {
                continue;
            }
            let action = session.house_action(human).unwrap();
            session.act_slice(human, action, 0).unwrap();
            record.extend(session.take_record());
        }
        assert!(matches!(session.pending(), Pending::GameOver(_)));
        assert_eq!(session.foresight_stats().searched, 0, "nothing searched");
        (record, session.snapshot_hash())
    };
    let (with, hash) = play(true);
    let (without, _) = play(false);
    assert_eq!(house_inputs(&with), house_inputs(&without));
    let resumed = Session::resume_recorded(&with).expect("resumes with foresight off");
    assert_eq!(resumed.snapshot_hash(), hash);
}
