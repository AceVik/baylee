/// A chair answered as a seat would answer it (`--house-as-seat`): its seat,
/// its house and its own deck list, from which it answers what a seat holds
/// (`baylee_ai::noted::answer_as_seated`).
type Seated = (
    PlayerId,
    baylee_ai::HeuristicAgent,
    baylee_ai::intelligence::DeckIntel,
);

/// How many times the engine may refuse the answers to one pending (the same
/// decision, no action accepted in between) before the game ends as abnormal
/// (`refusal_cap`, counted as an answer cap). Without it a pending the engine
/// keeps refusing, with the house fallback refused as well, is retried for
/// ever and holds a whole block (#599).
const REFUSAL_CAP: u32 = 16;

/// Counts the refusals of one pending: those that find the session at the
/// same decision since the last refusal. An accepted action moves the
/// decision on, so the next refusal starts a new count.
#[derive(Debug, Default)]
struct RefusalStreak {
    at: Option<(u64, u32)>,
}

impl RefusalStreak {
    /// Notes a refusal with the session at `decision_seq`; the count of
    /// refusals of this pending so far.
    fn refused(&mut self, decision_seq: u64) -> u32 {
        let count = match self.at {
            Some((seq, count)) if seq == decision_seq => count + 1,
            _ => 1,
        };
        self.at = Some((decision_seq, count));
        count
    }
}

/// The outcome of a game ended by the refusal cap: an `answer_cap` (every
/// reader counts it as one) that says why in `reason`.
fn refusal_cap_outcome(seat: PlayerId, refusals: u32, error: &str) -> Value {
    json!({"kind": "answer_cap", "reason": "refusal_cap", "seat": seat.get(),
        "refusals": refusals, "error": error})
}

fn is_net_seat(seat: usize, focal_seat: usize, teams: &[Option<u8>]) -> bool {
    if seat == focal_seat {
        return true;
    }
    if let Some(Some(tf)) = teams.get(focal_seat)
        && let Some(Some(ts)) = teams.get(seat)
    {
        return tf == ts;
    }
    false
}

/// Whether `focal_seat` is the first seat of its team (`--one-deal-per-game`):
/// the focal seats of one team replay one game, and this one plays it. A seat
/// without a team is a side of its own.
fn leads_its_side(focal_seat: usize, teams: &[Option<u8>]) -> bool {
    match teams.get(focal_seat).copied().flatten() {
        Some(team) => !teams[..focal_seat].contains(&Some(team)),
        None => true,
    }
}

/// One line of `--value-log`: the value heads at a decision of the seat under
/// test and where the game stands. `settled` is the search's kind of leaf as
/// far as a view can say: the seat's own main phase, nothing on the stack, no
/// cast, no payment, no floating mana (`netplay4::search`).
fn value_line(
    deal: u64,
    focal: usize,
    view: &baylee_view::PlayerView,
    pending: &Pending,
    answer: &baylee_train::netplay4::Answer4,
    fallback: bool,
    observed: Option<f32>,
) -> Value {
    let me = view.decision_player.unwrap_or(view.seat);
    let seat = view.seat(me);
    let other = view.seats.iter().find(|seat| seat.player != me);
    let own_main = view.active == me
        && matches!(
            view.phase,
            baylee_view::Phase::FirstMain | baylee_view::Phase::SecondMain
        );
    let pool = seat.map_or(0, |seat| seat.mana_pool.total());
    let settled = own_main
        && matches!(pending, Pending::Priority { .. })
        && view.stack.is_empty()
        && view.casting.is_none()
        && view.owed.is_none()
        && pool == 0;
    let own_board = view
        .battlefield
        .iter()
        .filter(|object| object.controller == me)
        .count();
    json!({"d": deal, "focal": focal, "turn": view.turn, "active": view.active == me,
        "phase": format!("{:?}", view.phase), "step": format!("{:?}", view.step),
        "stack": view.stack.len(), "settled": settled,
        "kind": baylee_train::features4::PendingKind4::of(pending),
        "src": answer.provenance.source, "fb": fallback,
        "v": answer.value, "ov": observed,
        "life": seat.map(|seat| seat.life), "opp_life": other.map(|seat| seat.life),
        "hand": view.hand.len(), "opp_hand": other.map(|seat| seat.hand_count),
        "board": own_board, "opp_board": view.battlefield.len() - own_board})
}

/// The per-decision logs of the seat under test: `--value-log` and
/// `--decision-trace`; the baseline game keeps neither.
#[derive(Clone, Copy, Default)]
struct DecisionLogs<'a> {
    value: Option<&'a Mutex<BufWriter<File>>>,
    trace: Option<&'a Mutex<BufWriter<File>>>,
    offline_deadline: bool,
    ranked_format: Option<baylee_core::preset::FormatId>,
    strict_raw: bool,
}

/// One line of `--decision-trace` ([`baylee_train_ops::divergence::TraceLine`]):
/// the decision, its answer, and the margin of the logits the net read.
fn trace_line(
    deal: u64,
    n: u32,
    seq: u64,
    view: &baylee_view::PlayerView,
    pending: &Pending,
    answer: &baylee_train::netplay4::Answer4,
    menu: Option<&Value>,
) -> anyhow::Result<String> {
    let margin = menu.and_then(baylee_train_ops::divergence::menu_margin);
    let options = menu.map(|menu| {
        ["options", "pairs"]
            .iter()
            .filter_map(|key| menu[*key].as_array())
            .map(Vec::len)
            .sum::<usize>()
    });
    let word = |value: Value| value.as_str().map_or_default(str::to_owned);
    let line = baylee_train_ops::divergence::TraceLine {
        i: deal,
        n,
        seq,
        turn: view.turn,
        seat: view.seat.get(),
        kind: word(json!(baylee_train::features4::PendingKind4::of(pending))),
        head: menu.and_then(|menu| u8::try_from(menu["head"].as_u64()?).ok()),
        source: word(json!(answer.provenance.source)),
        action: json!(answer.action),
        margin: margin.map(|(margin, ..)| margin),
        margin_kind: margin.map(|(_, kind, ..)| kind.to_owned()),
        options: options.and_then(|count| u32::try_from(count).ok()),
    };
    Ok(serde_json::to_string(&line)?)
}

type TableOutcome = (
    f32,
    bool,
    u64,
    u64,
    u64,
    u64,
    Vec<f64>,
    Vec<u8>,
    Value,
    Vec<RolloutStepSidecar4>,
    Vec<Value>,
);

#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "Ordered observation, action and recording loop"
)]
fn play_one_table(
    game_id: &str,
    deal_idx: u64,
    focal_seat: usize,
    seed: u64,
    policy_seed: u64,
    decks: &[&HouseDeck],
    profiles: &[AIProfile],
    teams_u8: &[u8],
    teams: &[Option<u8>],
    mut net: Option<&mut dyn EvaluationPlayer>,
    fair_scouting: bool,
    house_as_seat: bool,
    max_decisions: u64,
    record_steps: bool,
    mut shadow: Option<&mut shadow::ShadowGame>,
    research_encoder: Option<u32>,
    mut search: Option<&mut lookahead::GameSearch>,
    logs: DecisionLogs<'_>,
    mut teacher: Option<&mut house_teacher::GameTeacher<'_>>,
) -> anyhow::Result<TableOutcome> {
    let mut preset = table_for(seed, decks, profiles, teams_u8);
    if let Some(format) = logs.ranked_format {
        use baylee_core::preset::{FormatId, HouseRules, SeatController};
        preset.format = format;
        // Ranked rules, but played as the net has always seen them: the
        // table's changes from 06.12.2026 on (colorless first, the stack
        // hold, the rules revision) stay out of evaluation, so numbers
        // measured before and after compare.
        preset.house_rules = HouseRules {
            colorless_pays_generic_first: false,
            stack_hold_tracks_objects: false,
            rules_revision: 0,
            ..HouseRules::ranked()
        };
        let starting_life = if format == FormatId::Commander {
            40
        } else {
            20
        };
        for seat in &mut preset.seats {
            seat.controller = SeatController::Open;
            seat.starting_life = Some(starting_life);
        }
    }
    let n_seats = decks.len();
    if let Some(n) = net.as_deref_mut() {
        n.configure_seats(focal_seat, teams)?;
        // Independent policy RNG seed: never depends on deal shuffle `seed` (P0-7)
        let indep_policy_seed =
            policy_seed ^ deal_idx.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ ((n_seats as u64) << 48);
        n.reseed(indep_policy_seed);
        n.init_game(&preset);
        if let Some(search) = search.as_deref_mut() {
            search.begin(indep_policy_seed);
        }
    }

    let session = if record_steps {
        Session::new_recorded(&preset, baylee_build::short()).context("new_recorded")?
    } else {
        Session::new(&preset).context("Session::new")?
    };
    let mut session = foresight::Table::new(session, net.is_some());
    session.describe(
        game_id.to_owned(),
        (0..n_seats).map(|s| s.to_string()).collect(),
    );
    session.set_fair_scouting(fair_scouting);
    // Only a shadow's watching model reads what the table routes; the net
    // reads its views itself.
    if shadow.is_none() {
        session.discard_frames();
    }
    if let Some(n) = net.as_deref() {
        for s in 0..n_seats {
            if n.controls_seat(s, focal_seat, teams) {
                session.take_over(PlayerId::new(s as u8));
            }
        }
        // `run.json` says so (`TeamHands::RUN_KEY`), for convert4's replay.
        session.apply_team_hand_sharing();
    }
    let seated_houses: Vec<Seated> = match net.as_deref() {
        Some(n) if house_as_seat => (0..n_seats)
            .filter(|&s| !n.controls_seat(s, focal_seat, teams))
            .map(|s| {
                let pid = PlayerId::new(u8::try_from(s)?);
                session.take_over(pid);
                let spec = &preset.seats[s];
                let deck = baylee_ai::intelligence::DeckIntel::new(
                    spec.deck.iter().map(|e| e.card).collect(),
                    spec.commanders.iter().map(|e| e.card).collect(),
                );
                Ok((
                    pid,
                    house_seat::agent(game_id, pid, profiles[s], teams),
                    deck,
                ))
            })
            .collect::<anyhow::Result<_>>()?,
        _ => Vec::new(),
    };
    if let Some(shadow) = shadow.as_deref_mut() {
        let seat = PlayerId::new(u8::try_from(focal_seat)?);
        shadow.attach(&mut session, seat, &decks[focal_seat].deck)?;
    }

    let mut fallback_events = Vec::new();
    let mut net_answers = 0_u64;
    let mut trace_n = 0_u32;
    let mut fallbacks = 0_u64;
    let mut refused = 0_u64;
    let mut refusal_streak = RefusalStreak::default();
    let mut stalls = 0_u64;
    let mut latencies = Vec::new();
    let mut rollout_sidecar: Vec<RolloutStepSidecar4> = Vec::new();
    let mut research_samples = Vec::new();
    let mut visit_counts = vec![std::collections::BTreeMap::<u64, u8>::new(); n_seats];

    macro_rules! research_stop {
        ($seat:expr, $guard:expr, $reason:expr, $hash:expr, $proposal:expr) => {{
            let snapshot = session.snapshot_hash();
            let record = session.take_record();
            let outcome = failure_terminal::stop(
                &record,
                &rollout_sidecar,
                &research_samples,
                research_encoder.context("research encoder")?,
                focal_seat,
                $seat,
                $guard,
                $reason,
                $hash,
                $proposal,
                snapshot,
            )?;
            return Ok((
                0.0,
                $reason == "answer_cap",
                net_answers,
                fallbacks,
                refused,
                stalls,
                latencies,
                record,
                outcome,
                rollout_sidecar,
                fallback_events,
            ));
        }};
    }

    macro_rules! strict_stop {
        ($seat:expr, $reason:expr, $diagnostic:expr) => {{
            let outcome = json!({"kind":"strict_abort", "seat":$seat.get(), "reason":$reason,
                "decision_seq":session.decision_seq(), "diagnostic":$diagnostic});
            return Ok((
                0.0, false, net_answers, fallbacks, refused, stalls, latencies,
                session.take_record(), outcome, rollout_sidecar, fallback_events,
            ));
        }};
    }

    let mut leaf_trace = foresight::LeafTrace::default();
    loop {
        if let Pending::GameOver(result) = session.pending() {
            let winners: Vec<u8> = session
                .winning_seats(*result)
                .into_iter()
                .map(PlayerId::get)
                .collect();
            if net.is_none() {
                leaf_trace.finish(&winners);
            }
            // One scale with the search's terminal leaves.
            let util = terminal_utility(focal_seat as u8, teams, &winners, n_seats);
            let mut outcome_json = match winners.as_slice() {
                [] => json!({"kind": "draw"}),
                [w] => json!({"kind": "won", "seat": w}),
                ws => json!({"kind": "team_won", "seats": ws}),
            };
            if research_encoder.is_some() {
                outcome_json = failure_terminal::natural(&outcome_json, util, &research_samples);
            }
            return Ok((
                util,
                false,
                net_answers,
                fallbacks,
                refused,
                stalls,
                latencies,
                session.take_record(),
                outcome_json,
                rollout_sidecar,
                fallback_events,
            ));
        }
        if session.decision_seq() >= max_decisions {
            if let Some(encoder) = research_encoder {
                let pid = session
                    .pending()
                    .asked()
                    .context("cap boundary has no acting seat")?;
                let hash = failure_terminal::boundary_view_hash(&session, pid, encoder)?;
                research_stop!(pid, false, "answer_cap", hash, None);
            }
            return Ok((
                0.5,
                true,
                net_answers,
                fallbacks,
                refused,
                stalls,
                latencies,
                session.take_record(),
                json!({"kind": "answer_cap"}),
                rollout_sidecar,
                fallback_events,
            ));
        }

        let offered = Instant::now();
        // Passively observe the table for all neural seats after opponent progression (P0-4)
        let payment_ctx = net
            .as_deref()
            .is_some_and(EvaluationPlayer::uses_payment_context);
        let announcement_ctx = net
            .as_deref()
            .is_some_and(EvaluationPlayer::uses_announcement_context);
        let uses_ctx = net.as_deref().is_some_and(EvaluationPlayer::uses_context);
        if let Some(n) = net.as_deref_mut() {
            for s in 0..n_seats {
                if n.controls_seat(s, focal_seat, teams) {
                    let pid = PlayerId::new(s as u8);
                    let obs_v = if announcement_ctx {
                        session.observe_view_with_announcement_context(pid)
                    } else if payment_ctx {
                        session.observe_view_with_payment_context(pid)
                    } else if uses_ctx {
                        session.observe_view_with_context(pid)
                    } else {
                        session.observe_view(pid)
                    };
                    let mut observation = n.observe(&obs_v);
                    if let Err(error) = &observation
                        && let Some(rule) =
                            error.downcast_ref::<baylee_train::netplay4::UnrepresentedRule>()
                    {
                        // The net cannot read this view: strict raw ends the
                        // game; otherwise the recurrent state stays as it was
                        // and the decisions the view shapes fall back to the
                        // house (counted by the decision path).
                        if logs.strict_raw {
                            strict_stop!(pid, "unrepresented_rule", rule.to_string());
                        }
                        fallbacks += 1;
                        // No input is recorded for a skipped observation, so the
                        // event is not an accepted action: it carries no record
                        // offset for `diagnostics::bind_fallback_events` to bind.
                        fallback_events.push(json!({"decision_seq":session.decision_seq(),"seat":pid.get(),
                            "reason":"unrepresented_rule","detail":rule.to_string(),"phase":"observation","accepted":false}));
                        observation = Ok(());
                    }
                    if logs.strict_raw
                        && let Err(error) = &observation
                    {
                        strict_stop!(pid, "observation_error", error.to_string());
                    }
                    if research_encoder.is_some() {
                        observation.context(attempts::OBSERVATION_ERROR)?;
                    } else {
                        observation?;
                    }
                }
            }
        }

        // Observe every pre-action root. A multi-answer pump would skip states
        // that the record converter subsequently replays, breaking recurrent PPO.
        if session.needs_pump() {
            if net.is_none() {
                leaf_trace.note(&session, n_seats);
            }
            let routed = session.pump_at_most(1);
            if let Some(shadow) = shadow.as_deref_mut() {
                shadow.hear(routed);
            }
            continue;
        }
        // A seated house answers from what a seat holds: the view a socket is
        // sent, the note beside its question and its own deck list.
        if let Some((pid, (pending, view), agent, deck)) =
            seated_houses.iter().find_map(|(pid, agent, deck)| {
                Some((*pid, session.view_for_with_context(*pid)?, agent, deck))
            })
        {
            let note = session.question_note(pid);
            let action = baylee_ai::noted::answer_as_seated(
                agent,
                view,
                &pending,
                note.as_ref(),
                Some(deck),
            );
            session
                .act_slice(pid, action, 0)
                .map_err(|error| anyhow::anyhow!("seated house {pid:?} refused: {error:?}"))?;
            continue;
        }

        for (s, seat_visits) in visit_counts.iter_mut().enumerate() {
            if !net
                .as_deref()
                .is_some_and(|n| n.controls_seat(s, focal_seat, teams))
            {
                continue;
            }
            let pid = PlayerId::new(s as u8);
            let pending_view = if announcement_ctx {
                session.view_for_with_announcement_context(pid)
            } else if payment_ctx {
                session.view_for_with_payment_context(pid)
            } else if uses_ctx {
                session.view_for_with_context(pid)
            } else {
                session.view_for(pid)
            };
            let Some((pending, view)) = pending_view else {
                continue;
            };
            let vh = if announcement_ctx {
                baylee_train::features9::view_only_state_hash9(&view, &pending)
            } else if payment_ctx {
                baylee_train::features8::view_only_state_hash8(&view, &pending)
            } else {
                view_only_state_hash(&view, &pending)
            };
            let vc = seat_visits.entry(vh).or_insert(0);
            *vc = vc.saturating_add(1);
            if *vc > 4 {
                stalls += 1;
                if logs.strict_raw {
                    strict_stop!(
                        pid,
                        "outer_repeated_view",
                        json!({"visits": *vc, "view_hash":format!("{vh:016x}")})
                    );
                }
                if research_encoder.is_some() {
                    let proposal = session.house_action(pid);
                    research_stop!(pid, true, "outer_repeated_view", vh, proposal.as_ref());
                }
                fallbacks += 1;
                let act = session.house_action(pid).context("house fallback")?;
                let sequence = session.decision_seq();
                let record_offset = session.record_pending();
                let result = session.act_slice(pid, act.clone(), 0).map(|routed| {
                    if let Some(shadow) = shadow.as_deref_mut() {
                        shadow.hear(routed);
                    }
                });
                if let (Some(teacher), true) = (teacher.as_deref_mut(), result.is_ok()) {
                    teacher.played(pid, &act);
                }
                fallback_events.push(json!({"decision_seq":sequence,"record_byte_offset":record_offset,"seat":pid.get(),
                    "reason":"outer_repeated_view","view_hash":format!("{vh:016x}"),
                    "visits":*vc,"action":act,"accepted":result.is_ok()}));
                if result.is_ok() && record_steps {
                    rollout_sidecar.push(RolloutStepSidecar4 {
                        provenance: StepProvenance4 {
                            source: SourceKind4::House,
                            has_logprob: false,
                            ..StepProvenance4::default()
                        },
                        free_mask: Vec::new(),
                        pick_sequence: Vec::new(),
                        exploration: None,
                        single_idx: None,
                    });
                    if let Some(n) = net.as_deref_mut() {
                        n.distill_step(pid.get(), sequence, record_offset, false);
                    }
                }
                break;
            }

            if let Some(n) = net.as_deref_mut() {
                // `--distill-teacher`: the house answers the seat's question
                // first; the net labels its own answer with it.
                if let Some(teacher) = teacher.as_deref_mut()
                    && let Some(house) = teacher.answer(&mut session, pid, &view, &pending)?
                {
                    n.give_distill_answer(pid.get(), house);
                }
                let t0 = Instant::now();
                let searched = match search.as_deref_mut() {
                    Some(search) => search.answer(
                        n,
                        lookahead::Question {
                            table: &session,
                            view: &view,
                            pending: &pending,
                            teams,
                            offered,
                        },
                    )?,
                    None => None,
                };
                // The search's worlds showed the net a rule its model cannot
                // represent: refused there, the policy answers; strict raw
                // stops the game, as at the seat's own observation.
                if logs.strict_raw
                    && let Some(rule) = search
                        .as_deref()
                        .and_then(lookahead::GameSearch::unrepresented_last)
                {
                    strict_stop!(
                        pid,
                        "unrepresented_rule",
                        json!({"phase":"search","detail":rule.to_string()})
                    );
                }
                let answer = match searched {
                    Some(answer) => Ok(Some(answer)),
                    None if logs.strict_raw => match n.answer_strict_raw(&view, &pending, teams) {
                        Ok(answer) => Ok(Some(answer)),
                        Err(error) => strict_stop!(
                            pid,
                            "policy_cannot_answer",
                            json!({
                                "error":error.to_string(),
                                // What was refused and why, under the message runs count by.
                                "cause":error.chain().nth(1).map(ToString::to_string),
                                "fallback":n.fallback_diagnostic(),
                                "pending_kind":baylee_train::features4::PendingKind4::of(&pending),
                            })
                        ),
                    },
                    None => n.answer(&view, &pending, teams),
                };
                if research_encoder.is_some() && (answer.is_err() || matches!(answer, Ok(None))) {
                    research_stop!(pid, false, "unsupported_or_inference_error", vh, None);
                }
                let ans = match answer? {
                    Some(answer) => answer,
                    None => baylee_train::netplay4::Answer4 {
                        action: session
                            .house_action(pid)
                            .context("legacy unsupported choice")?,
                        value: 0.5,
                        provenance: StepProvenance4 {
                            source: SourceKind4::House,
                            has_logprob: false,
                            ..StepProvenance4::default()
                        },
                        target: baylee_train::features4::TeacherTarget4::default(),
                    },
                };
                // `--explore-rules`: only the learner's raw sampler explores.
                let exploration = n.take_exploration();
                anyhow::ensure!(
                    exploration.is_none() || ans.provenance.source == SourceKind4::Net,
                    "an exploration record on a {:?} answer",
                    ans.provenance.source
                );
                if research_encoder.is_some() && ans.provenance.source == SourceKind4::House {
                    let repeated = n.fallback_diagnostic().is_some_and(|diagnostic| {
                        diagnostic.reason == baylee_train::netplay4::FallbackReason4::RepeatedView
                    });
                    research_stop!(
                        pid,
                        repeated,
                        if repeated {
                            "internal_repeated_view"
                        } else {
                            "policy_fallback"
                        },
                        vh,
                        Some(&ans.action)
                    );
                }
                let dt_ms = t0.elapsed().as_secs_f64() * 1000.0;
                if let Some(log) = logs.value
                    && s == focal_seat
                {
                    let line = value_line(
                        deal_idx,
                        focal_seat,
                        &view,
                        &pending,
                        &ans,
                        n.fallback_diagnostic().is_some(),
                        n.observed_value(pid),
                    );
                    writeln!(log.lock().expect("value log lock"), "{line}")?;
                }
                // The menu is taken at every answer, so a forced or fallback
                // answer never inherits the last neural decision's logits.
                let menu = n.take_menu();
                if let Some(log) = logs.trace
                    && is_net_seat(s, focal_seat, teams)
                {
                    let line = trace_line(
                        deal_idx,
                        trace_n,
                        session.decision_seq(),
                        &view,
                        &pending,
                        &ans,
                        menu.as_ref(),
                    )?;
                    trace_n += 1;
                    writeln!(log.lock().expect("decision trace lock"), "{line}")?;
                }
                if ans.provenance.source == SourceKind4::Net {
                    // A searched decision's time is the search's
                    // (`searched_ms`), also where the policy's own answer
                    // is played under its own provenance.
                    let searched = search
                        .as_deref()
                        .is_some_and(lookahead::GameSearch::searched_last);
                    if !logs.offline_deadline && !searched {
                        latencies.push(dt_ms);
                    }
                    net_answers += 1;
                } else if ans.provenance.source == SourceKind4::House {
                    fallbacks += 1;
                }
                let proposal = if let Some(shadow) = shadow.as_deref_mut() {
                    if ans.provenance.source == SourceKind4::Net {
                        shadow.prepare(&mut session, pid, view.seq);
                        let (state, menu) = n
                            .policy_encoding(&view, &pending, teams)
                            .context("Shadow requires exact runtime encoding")?;
                        shadow.propose(
                            &view,
                            &pending,
                            &state,
                            &menu,
                            &ans,
                            teams,
                            session.decision_seq(),
                            session.record_pending(),
                        )?
                    } else {
                        shadow.exclude_non_neural();
                        None
                    }
                } else {
                    None
                };
                let recovery = if ans.provenance.source == SourceKind4::House {
                    Some(n.fallback_diagnostic().map_or_else(
                        || json!({"reason":"house_policy_answer"}),
                        |diagnostic| {
                            serde_json::to_value(diagnostic).expect("serializable diagnostic")
                        },
                    ))
                } else {
                    None
                };
                let sequence = session.decision_seq();
                let record_offset = session.record_pending();
                let attempted_action = ans.action.clone();
                let research_binding = research_encoder
                    .map(|encoder| {
                        failure_terminal::sample_binding(
                            &session,
                            pid,
                            encoder,
                            &attempted_action,
                            &RolloutStepSidecar4 {
                                provenance: ans.provenance,
                                free_mask: ans.target.free_mask.clone(),
                                pick_sequence: ans.target.pick_sequence.clone(),
                                exploration: None,
                                single_idx: None,
                            },
                        )
                    })
                    .transpose()?;
                let result = session.act_slice(pid, ans.action, 0).map(|routed| {
                    if let Some(shadow) = shadow.as_deref_mut() {
                        shadow.hear(routed);
                    }
                });
                if logs.offline_deadline {
                    latencies.push(offered.elapsed().as_secs_f64() * 1_000.0);
                }
                if let Some(probe) = search
                    .as_deref_mut()
                    .and_then(|search| search.deadline.as_mut())
                {
                    probe.applied(sequence, result.is_ok());
                }
                if let Some(diagnostic) = recovery {
                    fallback_events.push(json!({"decision_seq":sequence,"record_byte_offset":record_offset,"seat":pid.get(),
                        "diagnostic":diagnostic,"action":attempted_action,"accepted":result.is_ok()}));
                }
                if let Some(shadow) = shadow.as_deref_mut() {
                    shadow.executed(proposal, result.is_ok())?;
                }
                if result.is_ok() {
                    if let Some(teacher) = teacher.as_deref_mut() {
                        // What was played and `N` beside `H`, before the
                        // step takes the label.
                        teacher.observed(
                            pid,
                            &view,
                            &attempted_action,
                            n.distill_net_action(pid.get()).as_ref(),
                            ans.provenance.source == SourceKind4::Forced,
                        );
                        teacher.played(pid, &attempted_action);
                    }
                    if let Some(mut binding) = research_binding {
                        binding["post_snapshot_hash"] =
                            json!(format!("{:016x}", session.snapshot_hash()));
                        research_samples.push(binding);
                    }
                    if record_steps {
                        // A draw that keeps its probability with no mask is a
                        // single choice's: its index, for the converter to
                        // bind the recorded answer to (`RolloutStepSidecar4::single_idx`).
                        let single_idx =
                            (baylee_train_ops::admission::ProbabilityContract::COLLECTED
                                .certifies_mana_aliases()
                                && ans.provenance.has_logprob
                                && ans.target.multi_mask.is_empty())
                            .then_some(ans.target.single_idx);
                        rollout_sidecar.push(RolloutStepSidecar4 {
                            provenance: ans.provenance,
                            free_mask: ans.target.free_mask,
                            pick_sequence: ans.target.pick_sequence,
                            exploration,
                            single_idx,
                        });
                        n.distill_step(
                            pid.get(),
                            sequence,
                            record_offset,
                            ans.provenance.source == SourceKind4::Net,
                        );
                    }
                } else if let Err(error) = result {
                    refused += 1;
                    if let Some(search) = search.as_deref_mut() {
                        search.refused(sequence, ans.provenance.source);
                    }
                    fallback_events.push(json!({"decision_seq":sequence,"record_byte_offset":record_offset,"seat":pid.get(),
                        "reason":"engine_refusal","action":attempted_action,"accepted":false,
                        "error":error}));
                    eprintln!(
                        "[eval4] refused deal={deal_idx} seed={seed} seat={} action={attempted_action:?} pending={pending:?}: {error}",
                        pid.get(),
                    );
                    if research_encoder.is_some() {
                        research_stop!(pid, false, "engine_refusal", vh, None);
                    }
                    if logs.strict_raw {
                        strict_stop!(pid, "engine_refusal", error.clone());
                    }
                    let streak = refusal_streak.refused(session.decision_seq());
                    if streak >= REFUSAL_CAP {
                        eprintln!(
                            "[eval4] refusal cap deal={deal_idx} seed={seed} seat={}: {streak} refusals of one pending: {error}",
                            pid.get(),
                        );
                        return Ok((
                            0.5,
                            true,
                            net_answers,
                            fallbacks,
                            refused,
                            stalls,
                            latencies,
                            session.take_record(),
                            refusal_cap_outcome(pid, streak, &error),
                            rollout_sidecar,
                            fallback_events,
                        ));
                    }
                    let fb = session
                        .house_action(pid)
                        .context("house fallback after refusal")?;
                    let (fb_sequence, fb_offset) =
                        (session.decision_seq(), session.record_pending());
                    let routed = session.act_slice(pid, fb.clone(), 0);
                    let accepted = routed.is_ok();
                    if let (Some(teacher), true) = (teacher.as_deref_mut(), accepted) {
                        teacher.observed(pid, &view, &fb, None, false);
                        teacher.played(pid, &fb);
                    }
                    if let (Some(shadow), Ok(routed)) = (shadow.as_deref_mut(), routed) {
                        shadow.hear(routed);
                    }
                    if accepted && record_steps {
                        rollout_sidecar.push(RolloutStepSidecar4 {
                            provenance: StepProvenance4 {
                                source: SourceKind4::House,
                                has_logprob: false,
                                ..StepProvenance4::default()
                            },
                            free_mask: Vec::new(),
                            pick_sequence: Vec::new(),
                            exploration: None,
                            single_idx: None,
                        });
                        n.distill_step(pid.get(), fb_sequence, fb_offset, false);
                    }
                }
            }
            break;
        }
    }
}

#[cfg(test)]
mod one_deal_per_game_tests {
    use super::leads_its_side;

    #[test]
    fn a_team_plays_its_game_from_its_first_seat_only() {
        let teams = |t: &[u8]| t.iter().map(|&team| Some(team)).collect::<Vec<_>>();
        let leading = |teams: &[Option<u8>]| {
            (0..teams.len())
                .filter(|&seat| leads_its_side(seat, teams))
                .collect::<Vec<_>>()
        };
        // 2v2, 3v3 and 4v4 as eval4 seats them: two games a table.
        assert_eq!(leading(&teams(&[1, 2, 1, 2])), [0, 1]);
        assert_eq!(leading(&teams(&[1, 2, 1, 2, 1, 2])), [0, 1]);
        assert_eq!(leading(&teams(&[1, 2, 1, 2, 1, 2, 1, 2])), [0, 1]);
        assert_eq!(leading(&teams(&[1, 1, 2, 2])), [0, 2]);
        // Without teams every focal seat is a game of its own.
        assert_eq!(leading(&[None, None]), [0, 1]);
        assert_eq!(leading(&[None, None, None, None]), [0, 1, 2, 3]);
        assert_eq!(leading(&[]), Vec::<usize>::new());
    }
}

#[cfg(test)]
mod refusal_cap_tests {
    use super::{REFUSAL_CAP, RefusalStreak, refusal_cap_outcome};
    use baylee_core::ids::PlayerId;

    #[test]
    fn refusals_of_one_pending_count_up_to_the_cap() {
        let mut streak = RefusalStreak::default();
        let counts: Vec<u32> = (0..REFUSAL_CAP).map(|_| streak.refused(41)).collect();
        assert_eq!(counts, (1..=REFUSAL_CAP).collect::<Vec<_>>());
        assert!(counts.last().is_some_and(|&last| last >= REFUSAL_CAP));
    }

    #[test]
    fn an_accepted_action_starts_the_count_again() {
        let mut streak = RefusalStreak::default();
        for _ in 0..REFUSAL_CAP - 1 {
            streak.refused(7);
        }
        // The fallback was accepted: the session moved on to decision 8.
        assert_eq!(streak.refused(8), 1);
        assert_eq!(streak.refused(8), 2);
        // Back at an earlier decision count (a new game on the same streak): also new.
        assert_eq!(streak.refused(7), 1);
    }

    #[test]
    fn the_cap_outcome_is_an_answer_cap_with_its_own_reason() {
        let outcome = refusal_cap_outcome(PlayerId::new(1), 16, "illegal action for your seat");
        assert_eq!(outcome["kind"], "answer_cap");
        assert_eq!(outcome["reason"], "refusal_cap");
        assert_eq!(outcome["seat"], 1);
        assert_eq!(outcome["refusals"], 16);
    }
}
