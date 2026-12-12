use std::borrow::Cow;

use baylee_engine::choice::PlayerAction;
use baylee_gamehost::record::MindKind;

use super::{
    AuxTargets4, CoverageMatrix4, HeadKind4, Line, MAX_SEATS, Pending, PendingKind4, PlayerId,
    RECORD_VERSION, ReplaySummary, RolloutStepSidecar4, SeatKnowledge4, Session, Source,
    SourceKind4, Step4, StepProvenance4, Targets, TeacherTarget4, TeamHands,
    encode_candidates7_grouped, encode_state7, encode_teacher_action4,
};

const fn is_client_only_live_action(action: &PlayerAction) -> bool {
    matches!(
        action,
        PlayerAction::PayWindow { .. } | PlayerAction::Concede | PlayerAction::OfferDraw
    )
}

const fn is_trigger_order(pending: &Pending) -> bool {
    matches!(
        pending,
        Pending::Arrange {
            prompt: baylee_engine::choice::ArrangePrompt::TriggerOrder,
            ..
        }
    )
}

fn is_payable_cast(pending: &Pending, action: &PlayerAction) -> bool {
    matches!(
        (pending, action),
        (Pending::Priority { legal, .. }, PlayerAction::CastSpell { card })
            if legal.payable.contains(card)
    )
}

/// What a seat's latest `declared_mind` line says it is.
struct SeatMind {
    kind: MindKind,
    /// The exact model id the seat declared; empty when it declared none.
    model: String,
    /// The effort the seat declared; empty when it declared none.
    effort: String,
}

impl SeatMind {
    /// Whether live BC learns from this seat: a person or a language model,
    /// and with a model filter (`--live-bc-model`: ids or `model@effort`, any
    /// of them) only those declared models (at that effort).
    fn is_live_demonstrator(&self, models: &[String], tiers: bool) -> bool {
        match self.kind {
            // A person is a demonstrator at the ladder's top; the model filter names models only.
            MindKind::Human if tiers => true,
            MindKind::House | MindKind::Mcp | MindKind::Undeclared => tiers,
            MindKind::Human | MindKind::LlmApi | MindKind::LlmCli => {
                models.is_empty()
                    || models.iter().any(|filter| {
                        crate::pilot::filter_matches(filter, &self.model, &self.effort)
                    })
            }
            MindKind::Scripted => false,
        }
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Audited chronological observation and decision replay"
)]
#[allow(
    clippy::cast_precision_loss,
    clippy::too_many_arguments,
    reason = "Existing normalized auxiliary values and mode flags"
)]
pub(super) fn replay_frames_modes(
    record: &[u8],
    game_id: u32,
    include_passive_obs: bool,
    sidecar: Option<&[RolloutStepSidecar4]>,
    shadow: Option<&mut super::shadow_bc::ShadowBc4>,
    llm: Option<&mut super::llm_bc::LlmBc4>,
    live_bc: bool,
    encoder_version: u32,
    team_hands: TeamHands,
    asks: super::Asks4<'_>,
    emit: impl FnMut(Step4, i32) -> Result<(), String>,
) -> Result<ReplaySummary, String> {
    let replay = replay_feature_frames(
        record,
        game_id,
        include_passive_obs,
        sidecar,
        shadow,
        llm,
        live_bc,
        encoder_version,
        team_hands,
        // A cut record (`Asks4::value_prefix`) has no end to replay to.
        if asks.value_prefix {
            FeaturePurpose::Research { natural: false }
        } else {
            FeaturePurpose::Ordinary
        },
        asks,
        emit,
    )?;
    Ok(ReplaySummary {
        coverage: replay.coverage,
        unencoded_decisions: replay.unencoded_decisions,
        targets: if asks.value_prefix {
            Targets::unknown()
        } else {
            replay
                .targets
                .ok_or("ordinary replay lacks a verified natural terminal")?
        },
    })
}

#[allow(
    clippy::too_many_arguments,
    reason = "Explicit feature replay mode retains existing observation ordering"
)]
pub(super) fn replay_research_frames(
    record: &[u8],
    game_id: u32,
    sidecar: &[RolloutStepSidecar4],
    encoder: u32,
    natural: bool,
    emit: impl FnMut(Step4, i32) -> Result<(), String>,
) -> Result<super::streaming::FeatureReplaySummary, String> {
    replay_feature_frames(
        record,
        game_id,
        true,
        Some(sidecar),
        None,
        None,
        false,
        encoder,
        TeamHands::Unknown,
        FeaturePurpose::Research { natural },
        super::Asks4::default(),
        emit,
    )
}

#[derive(Clone, Copy)]
enum FeaturePurpose {
    Ordinary,
    Research { natural: bool },
}

#[allow(
    clippy::too_many_arguments,
    reason = "Chooses the engine variant the record was played on"
)]
fn replay_feature_frames(
    record: &[u8],
    game_id: u32,
    include_passive_obs: bool,
    sidecar: Option<&[RolloutStepSidecar4]>,
    shadow: Option<&mut super::shadow_bc::ShadowBc4>,
    llm: Option<&mut super::llm_bc::LlmBc4>,
    live_bc: bool,
    encoder_version: u32,
    team_hands: TeamHands,
    purpose: FeaturePurpose,
    asks: super::Asks4<'_>,
    emit: impl FnMut(Step4, i32) -> Result<(), String>,
) -> Result<super::streaming::FeatureReplaySummary, String> {
    use baylee_core::preset::LoopPolicy;
    use baylee_engine::engine::{DetectLoops, NoLoopDetection};
    match baylee_gamehost::record::loop_policy(record).map_err(|error| format!("{error:?}"))? {
        LoopPolicy::Off => replay_feature_frames_with::<NoLoopDetection>(
            record,
            game_id,
            include_passive_obs,
            sidecar,
            shadow,
            llm,
            live_bc,
            encoder_version,
            team_hands,
            purpose,
            asks,
            emit,
        ),
        LoopPolicy::RunOnceThenBreak | LoopPolicy::CompRulesDraw => {
            replay_feature_frames_with::<DetectLoops>(
                record,
                game_id,
                include_passive_obs,
                sidecar,
                shadow,
                llm,
                live_bc,
                encoder_version,
                team_hands,
                purpose,
                asks,
                emit,
            )
        }
    }
}

#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    reason = "Shared chronological feature replay; only explicit research prefix mode omits natural targets"
)]
fn replay_feature_frames_with<D: baylee_engine::engine::LoopDetection>(
    record: &[u8],
    game_id: u32,
    include_passive_obs: bool,
    sidecar: Option<&[RolloutStepSidecar4]>,
    mut shadow: Option<&mut super::shadow_bc::ShadowBc4>,
    mut llm: Option<&mut super::llm_bc::LlmBc4>,
    live_bc: bool,
    encoder_version: u32,
    team_hands: TeamHands,
    purpose: FeaturePurpose,
    asks: super::Asks4<'_>,
    mut emit: impl FnMut(Step4, i32) -> Result<(), String>,
) -> Result<super::streaming::FeatureReplaySummary, String> {
    if !matches!(encoder_version, 7..=11) {
        return Err("Unsupported encoder version".into());
    }
    if encoder_version == 9 && (shadow.is_some() || llm.is_some()) {
        return Err("Encoder9 shadow and LLM labels are not supported".into());
    }
    let roots = asks.roots;
    // Afterstates fork the table (`onnx`'s simulation) and encode as encoder 10.
    if roots.is_some_and(|roots| !roots.afterstates.is_empty())
        && (cfg!(not(feature = "onnx")) || encoder_version != 10)
    {
        return Err("Search afterstates need the onnx feature and encoder 10".into());
    }
    let mut lines = record
        .split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice::<Line>(l).map_err(|e| e.to_string()));

    let Some(first) = lines.next() else {
        return Err("empty record".to_owned());
    };
    let Line::Header {
        record: version,
        preset,
        ..
    } = first?
    else {
        return Err("first line is not a header".to_owned());
    };
    if version != RECORD_VERSION {
        return Err(format!(
            "record version {version} != expected {RECORD_VERSION}"
        ));
    }

    let seat_count = preset.seats.len().clamp(1, MAX_SEATS);
    let teams: Vec<Option<u8>> = preset.seats.iter().map(|s| s.team).collect();
    let cancelled_inputs = if matches!(purpose, FeaturePurpose::Ordinary)
        && !live_bc
        && !asks.value_only
        && shadow.is_none()
        && llm.is_none()
    {
        cancelled_cast_inputs::<D>(&preset, record)?
    } else {
        std::collections::BTreeSet::new()
    };

    let mut session = Session::<D>::with_detection(&preset)
        .ok_or_else(|| "preset failed to build session".to_owned())?;
    for s in 0..seat_count {
        session.take_over(PlayerId::new(s as u8));
    }
    team_hands.apply(&mut session, &preset)?;

    let mut knowledge: Vec<SeatKnowledge4> = (0..seat_count)
        .map(|s| SeatKnowledge4::from_preset(&preset, PlayerId::new(s as u8)))
        .collect();
    let mut seat_cursors = [0_u32; MAX_SEATS];

    let mut coverage = CoverageMatrix4::default();
    let mut unencoded_decisions = 0_u64;
    let mut winners: Option<Vec<u8>> = None;
    let mut final_turn: u32 = 1;
    let mut input_idx: usize = 0;
    let mut seat_minds: [Option<SeatMind>; MAX_SEATS] = std::array::from_fn(|_| None);

    for line in lines {
        match line? {
            Line::Header { .. } => return Err("second header in record".to_owned()),
            Line::Chair { .. } | Line::Connection { .. } | Line::Setting { .. } => {}
            Line::DeclaredMind { seat, mind, .. } => {
                if (seat as usize) < MAX_SEATS {
                    seat_minds[seat as usize] = Some(SeatMind {
                        kind: mind.kind,
                        model: mind.model,
                        effort: mind.effort,
                    });
                }
            }
            Line::Input {
                seat: seat_u8,
                by,
                action,
                n: input_n,
                ..
            } => {
                let seat = PlayerId::new(seat_u8);
                if action.is_automation_setting()
                    || (live_bc
                        && matches!(action, PlayerAction::Concede | PlayerAction::OfferDraw))
                {
                    let _ = session.act(seat, action);
                    final_turn = session.state().turn.number;
                    continue;
                }
                let cur_sidecar = if matches!(by, Source::Seat) {
                    let entry = sidecar.and_then(|sc| sc.get(input_idx));
                    if shadow.is_some() && entry.is_none() {
                        return Err("Missing original neural behavior provenance".into());
                    }
                    input_idx += 1;
                    entry
                } else {
                    None
                };

                let pending_view = if encoder_version == 9 {
                    session.view_for_with_announcement_context(seat)
                } else if encoder_version == 8 {
                    session.view_for_with_payment_context(seat)
                } else {
                    session.view_for_with_context(seat)
                };
                let (pending, view) =
                    pending_view.ok_or_else(|| format!("seat {seat:?} was not owed a question"))?;

                // Diagnostic decision-only conversion is not a recurrent training dataset.
                if !include_passive_obs {
                    if encoder_version == 9 {
                        knowledge[seat_u8 as usize].observe_with_announcement_context(&view);
                    } else if encoder_version == 8 {
                        knowledge[seat_u8 as usize].observe_with_payment_context(&view);
                    } else {
                        knowledge[seat_u8 as usize].observe(&view);
                    }
                }

                let p_kind = PendingKind4::of(&pending);
                let step_loss_weight = if cancelled_inputs.contains(&input_n) {
                    0.0_f32
                } else if live_bc {
                    // A seat that declared no mind at all is a Baylee net.
                    if matches!(by, Source::Seat)
                        && seat_minds[seat_u8 as usize].as_ref().map_or(asks.live_tiers, |mind| {
                            mind.is_live_demonstrator(asks.live_model, asks.live_tiers)
                        })
                    {
                        super::idle_pass::live_weight(&pending, &view, &action)
                    } else {
                        0.0_f32
                    }
                } else {
                    1.0_f32
                };

                // Every seat observes the pre-action state, including the acting seat.
                // Decisions consume this memory; they never update it again.
                if include_passive_obs {
                    for other_idx in 0..seat_count {
                        let other_v = if other_idx == seat_u8 as usize {
                            Cow::Borrowed(&view)
                        } else {
                            let other_pid = PlayerId::new(other_idx as u8);
                            Cow::Owned(if encoder_version == 9 {
                                session.observe_view_with_announcement_context(other_pid)
                            } else if encoder_version == 8 {
                                session.observe_view_with_payment_context(other_pid)
                            } else {
                                session.observe_view_with_context(other_pid)
                            })
                        };
                        let changed = if encoder_version == 9 {
                            knowledge[other_idx].observe_with_announcement_context(&other_v)
                        } else if encoder_version == 8 {
                            knowledge[other_idx].observe_with_payment_context(&other_v)
                        } else {
                            knowledge[other_idx].observe(&other_v)
                        };
                        if changed {
                            let st = encode_selected_state(
                                encoder_version,
                                &other_v,
                                None,
                                Some(&knowledge[other_idx]),
                                &teams,
                            );
                            let cur_life = other_v.seats.get(other_idx).map_or(20, |s| s.life);
                            let sc = seat_cursors[other_idx];
                            seat_cursors[other_idx] += 1;
                            emit(
                                Step4 {
                                    game_id,
                                    seat: other_idx as u8,
                                    step_cursor: sc,
                                    turn: other_v.turn.min(u32::from(u16::MAX)) as u16,
                                    is_decision: false,
                                    loss_weight: 0.0,
                                    is_terminal: false,
                                    state: st,
                                    head: 0,
                                    pending_kind: PendingKind4::Priority as u8,
                                    cand_feat: Vec::new(),
                                    cand_entity_idx: Vec::new(),
                                    cand_rel_seat_idx: Vec::new(),
                                    cand_card_id: Vec::new(),
                                    cand_face_id: Vec::new(),
                                    cand_ability_idx: Vec::new(),
                                    cand_rule_refs: Vec::new(),
                                    pairs: Vec::new(),
                                    target: TeacherTarget4::default(),
                                    outcome: 0.0,
                                    aux: AuxTargets4::default(),
                                    provenance: StepProvenance4 {
                                        source: SourceKind4::Forced,
                                        ..StepProvenance4::default()
                                    },
                                    shadow_label: None,
                                    llm_label: None,
                                    seat_input: None,
                                    distill: None,
                                    cand_classes: None,
                                    behavior_mixture: None,
                                    search_root: None,
                                    record_input_n: None,
                                },
                                cur_life,
                            )?;
                        }
                    }
                }

                let state = encode_selected_state(
                    encoder_version,
                    &view,
                    Some(&pending),
                    Some(&knowledge[seat_u8 as usize]),
                    &teams,
                );
                let cands = if encoder_version == 11 {
                    crate::features11::encode_candidates11(&state, &view, &pending)
                } else if encoder_version == 10 {
                    crate::features10::encode_candidates10(&state, &view, &pending)
                } else {
                    encode_candidates7_grouped(&state, &view, &pending)
                };

                // The order of triggers is no decision of the net's: a seat
                // of it keeps the order offered (`netplay4::fallback`), and a
                // table's answer to it is not a label for a head that is
                // never asked.
                let is_forced = is_trigger_order(&pending)
                    || match cands.head {
                        HeadKind4::SingleChoice => cands.candidates.len() <= 1,
                        HeadKind4::SubsetPick => cands.candidates.is_empty(),
                        HeadKind4::PairPick => cands.pairs.is_empty(),
                        HeadKind4::ScalarValue => cands.max_choices <= cands.min_choices,
                    };

                let mut llm_label = if matches!(by, Source::Seat) {
                    llm.as_deref_mut()
                        .map(|labels| labels.input(input_n, seat_u8, &action, is_forced))
                        .transpose()?
                        .flatten()
                } else {
                    None
                };

                if is_forced
                    || (llm.is_some()
                        && matches!(action, baylee_engine::choice::PlayerAction::Concede))
                {
                    if shadow
                        .as_ref()
                        .is_some_and(|labels| labels.has_label(input_n))
                    {
                        return Err("Shadow label attached to a forced decision".into());
                    }
                    coverage.record(
                        p_kind,
                        if is_forced {
                            SourceKind4::Forced
                        } else {
                            SourceKind4::External
                        },
                    );
                } else if let Some(mut target) = if llm.is_some()
                    || cur_sidecar.is_some_and(|entry| entry.provenance.source == SourceKind4::Net)
                {
                    crate::features4::encode_executed_action4(&cands, &pending, &action)
                } else {
                    encode_teacher_action4(&cands, &pending, &action)
                } {
                    if llm_label
                        .as_ref()
                        .is_some_and(|label| label.model == "gpt-6.2-astra")
                        && !super::llm_bc::verified_direct_target(
                            &cands, &view, &pending, &target, &action,
                        )
                    {
                        llm_label = None;
                    }
                    let default_src = match by {
                        Source::Seat => SourceKind4::Net,
                        _ => SourceKind4::House,
                    };
                    let mut prov = if let (true, Some(sc_entry)) = (asks.value_only, cur_sidecar) {
                        // Who answered, and nothing the sampler drew: no
                        // probability, mask or visit order crosses to a critic.
                        StepProvenance4 {
                            source: sc_entry.provenance.source,
                            temperature: 0.0,
                            thinking_steps: 0,
                            behavior_logprob: 0.0,
                            has_logprob: false,
                        }
                    } else if let Some(sc_entry) = cur_sidecar {
                        if matches!(purpose, FeaturePurpose::Research { .. }) {
                            if sc_entry.free_mask.len() != target.multi_mask.len()
                                || sc_entry.free_mask.iter().any(|&bit| bit > 1)
                                || sc_entry
                                    .pick_sequence
                                    .iter()
                                    .any(|&pick| usize::from(pick) >= target.multi_mask.len())
                            {
                                return Err(
                                    "research original action mask/sequence is incompatible".into(),
                                );
                            }
                            target.free_mask.clone_from(&sc_entry.free_mask);
                            target.pick_sequence.clone_from(&sc_entry.pick_sequence);
                        } else if !sc_entry.free_mask.is_empty()
                            && sc_entry.free_mask.len() == target.multi_mask.len()
                        {
                            target.free_mask.clone_from(&sc_entry.free_mask);
                        }
                        if matches!(purpose, FeaturePurpose::Ordinary)
                            && !sc_entry.pick_sequence.is_empty()
                        {
                            target.pick_sequence.clone_from(&sc_entry.pick_sequence);
                        }
                        sc_entry.provenance
                    } else {
                        StepProvenance4 {
                            source: default_src,
                            temperature: 0.0,
                            thinking_steps: 1,
                            behavior_logprob: 0.0,
                            has_logprob: false,
                        }
                    };
                    // The behaviour mixture rides only on the net's own executed
                    // answer in an ordinary conversion; never on a relabelled step.
                    let behavior_mixture = cur_sidecar
                        .filter(|_| !asks.value_only)
                        .and_then(|entry| entry.exploration.clone());
                    if behavior_mixture.is_some()
                        && (prov.source != SourceKind4::Net
                            || shadow.is_some()
                            || llm.is_some()
                            || live_bc
                            || !matches!(purpose, FeaturePurpose::Ordinary))
                    {
                        return Err("an exploration record outside an ordinary neural step".into());
                    }
                    let mut policy_weight = step_loss_weight;
                    let mut shadow_label = None;
                    if llm.is_some() {
                        policy_weight = if llm_label.is_some() {
                            super::idle_pass::llm_weight(&pending, &view, &action)
                        } else {
                            0.0_f32
                        };
                        prov.source = if matches!(by, Source::Seat) {
                            SourceKind4::External
                        } else {
                            SourceKind4::House
                        };
                        prov.temperature = 0.0;
                        prov.thinking_steps = 0;
                        prov.has_logprob = false;
                        prov.behavior_logprob = 0.0;
                    }
                    if let Some(labels) = shadow.as_deref_mut() {
                        let original_provenance = prov;
                        policy_weight = 0.0;
                        prov.has_logprob = false;
                        prov.behavior_logprob = 0.0;
                        if let Some((advice, identity)) = labels.target(
                            input_n,
                            session.decision_seq(),
                            seat_u8,
                            &action,
                            &original_provenance,
                            &view,
                            &pending,
                            &state,
                            &cands,
                            &teams,
                        )? {
                            target = advice;
                            // A watching model's advice is an external teacher's, as
                            // an LLM seat's own answers are, and weighs as they do;
                            // the house's is the house's.
                            let watched = identity.teacher.starts_with("llm:");
                            policy_weight = if watched {
                                super::idle_pass::llm_shadow_weight(
                                    &pending,
                                    &view,
                                    &identity.teacher_action,
                                )
                            } else {
                                1.0
                            };
                            prov.source = if watched {
                                SourceKind4::External
                            } else {
                                SourceKind4::House
                            };
                            prov.temperature = 0.0;
                            shadow_label = Some(identity);
                        }
                    }
                    if asks.value_only {
                        // A critic reads the answer, never the policy: the
                        // decision weighs nothing in any policy loss.
                        policy_weight = 0.0;
                    }
                    if prov.has_logprob
                        || (asks.certified
                            && prov.source == SourceKind4::Net
                            && prov.temperature > super::asks::STOCHASTIC_ABOVE)
                    {
                        let certifies = crate::features4::certifies_behavior_probability4(
                            asks.contract,
                            &cands,
                            &view,
                            &pending,
                        );
                        if !certifies {
                            prov.clear_behavior_probability();
                        } else if !prov.has_logprob {
                            return Err(format!(
                                "input {input_n} of seat {seat_u8}: a draw from a menu that \
                                 certifies, without its probability"
                            ));
                        } else if cands.head == HeadKind4::SingleChoice
                            && asks.contract.certifies_mana_aliases()
                            && cur_sidecar.and_then(|entry| entry.single_idx)
                                != Some(target.single_idx)
                        {
                            // Two indices may share an effect under this
                            // contract: the probability is the drawn index's,
                            // so the recorded answer must re-encode to the
                            // index the collector drew.
                            return Err(format!(
                                "input {input_n} of seat {seat_u8}: a certified single choice \
                                 whose recorded answer is not the drawn index {:?} but {}",
                                cur_sidecar.and_then(|entry| entry.single_idx),
                                target.single_idx
                            ));
                        } else if matches!(cands.head, HeadKind4::SubsetPick | HeadKind4::PairPick)
                            && !cur_sidecar.is_some_and(|entry| {
                                entry.free_mask == target.free_mask
                                    && crate::features4::combat_draw_is_canonical(
                                        &cands,
                                        &pending,
                                        &target.multi_mask,
                                        &entry.free_mask,
                                    )
                            })
                        {
                            // The trainer replays the probability over the
                            // recorded free entries: they must be the sampler's
                            // own for the executed answer, not ones re-derived
                            // in another order.
                            return Err(format!(
                                "input {input_n} of seat {seat_u8}: a certified combat draw \
                                 whose recorded free entries are not the sampler's"
                            ));
                        }
                    }
                    if let Some((tally, learner)) = asks.probability_coverage
                        && seat_u8 == learner
                        && prov.source == SourceKind4::Net
                        && prov.temperature > super::asks::STOCHASTIC_ABOVE
                    {
                        tally
                            .lock()
                            .map_err(|_| "probability coverage lock poisoned".to_owned())?
                            .record(&cands, &view, &pending);
                    }
                    coverage.record(p_kind, prov.source);
                    let s_idx = seat_u8 as usize;
                    let sc = seat_cursors[s_idx];
                    seat_cursors[s_idx] += 1;
                    let cur_life = view.seats.get(s_idx).map_or(20, |s| s.life);
                    // Each candidate's coarse class at priority, beside the frame.
                    let cand_classes = matches!(pending, Pending::Priority { .. })
                        .then(|| crate::coarse_class::coarse_classes_of(&cands, &view));
                    // A search-advantage root: its payable menu, built where
                    // the frame's own menu is, beside the frame.
                    let search_root = roots
                        .filter(|roots| {
                            matches!(pending, Pending::Priority { .. })
                                && roots.asks(seat_u8, input_n)
                        })
                        .map(|roots| {
                            let encode = |question: &Pending| {
                                if encoder_version == 11 {
                                    crate::features11::encode_candidates11(&state, &view, question)
                                } else if encoder_version == 10 {
                                    crate::features10::encode_candidates10(&state, &view, question)
                                } else {
                                    encode_candidates7_grouped(&state, &view, question)
                                }
                            };
                            let (menu, first_added) =
                                (roots.menu)(&view, &pending, &cands, &encode);
                            let classes = crate::coarse_class::coarse_classes_of(&menu, &view);
                            // Its afterstates, where asked for: forks of the
                            // table as it stands, before the recorded answer.
                            #[cfg(feature = "onnx")]
                            let afterstates =
                                roots
                                    .afterstates
                                    .get(&(seat_u8, input_n))
                                    .map(|candidates| {
                                        super::afterstates::capture(
                                            &super::afterstates::RootContext {
                                                session: &session,
                                                seat,
                                                view: &view,
                                                pending: &pending,
                                                knowledge: &knowledge[seat_u8 as usize],
                                                teams: &teams,
                                                game: game_id,
                                                cursor: sc,
                                            },
                                            candidates,
                                        )
                                    });
                            Box::new(super::search_roots::SearchRoot4 {
                                record_input_n: input_n,
                                pending: pending.clone(),
                                menu,
                                first_added,
                                classes,
                                #[cfg(feature = "onnx")]
                                afterstates,
                            })
                        });
                    if let Some(probe) = asks.probe {
                        probe(&super::DecisionProbe {
                            game_id,
                            input_n,
                            seat: seat_u8,
                            step_cursor: sc,
                            seat_input: matches!(by, Source::Seat)
                                .then(|| u32::try_from(input_idx - 1).unwrap_or(u32::MAX)),
                            turn: view.turn.min(u32::from(u16::MAX)) as u16,
                            source: prov.source,
                            pending: &pending,
                            cands: &cands,
                            target: &target,
                        });
                    }
                    emit(
                        Step4 {
                            game_id,
                            seat: seat_u8,
                            step_cursor: sc,
                            turn: view.turn.min(u32::from(u16::MAX)) as u16,
                            is_decision: true,
                            loss_weight: policy_weight,
                            is_terminal: false,
                            cand_rule_refs: cands
                                .candidates
                                .iter()
                                .map(|c| crate::cardstructure::refs::candidate_refs(c, &state))
                                .collect(),
                            state,
                            head: cands.head as u8,
                            pending_kind: p_kind as u8,
                            cand_feat: cands.candidates.iter().map(|c| c.feat.clone()).collect(),
                            cand_entity_idx: cands
                                .candidates
                                .iter()
                                .map(|c| c.entity_idx)
                                .collect(),
                            cand_rel_seat_idx: cands
                                .candidates
                                .iter()
                                .map(|c| c.rel_seat_idx)
                                .collect(),
                            cand_card_id: cands.candidates.iter().map(|c| c.card_id).collect(),
                            cand_face_id: cands
                                .candidates
                                .iter()
                                .map(crate::features4::Candidate4::named_face)
                                .collect(),
                            cand_ability_idx: cands
                                .candidates
                                .iter()
                                .map(|c| c.ability_idx)
                                .collect(),
                            pairs: cands.pairs,
                            target,
                            outcome: 0.0,
                            aux: AuxTargets4::default(),
                            provenance: prov,
                            shadow_label,
                            llm_label,
                            seat_input: matches!(by, Source::Seat)
                                .then(|| u32::try_from(input_idx - 1).unwrap_or(u32::MAX)),
                            distill: None,
                            cand_classes,
                            behavior_mixture,
                            search_root,
                            record_input_n: Some(input_n),
                        },
                        cur_life,
                    )?;
                } else if live_bc
                    && (is_client_only_live_action(&action) || is_payable_cast(&pending, &action))
                {
                    coverage.record(p_kind, SourceKind4::Forced);
                } else {
                    eprintln!(
                        "[convert4] UNENCODED game_id={game_id} kind={p_kind:?} head={:?} cands={} pairs={} action={action:?} pending={pending:?}",
                        cands.head,
                        cands.candidates.len(),
                        cands.pairs.len(),
                    );
                    unencoded_decisions += 1;
                    coverage.record(p_kind, SourceKind4::House);
                }

                session
                    .act(seat, action)
                    .map_err(|e| format!("engine rejected recorded action for {seat:?}: {e}"))?;
                final_turn = session.state().turn.number;
            }
            Line::End {
                winners: w, turn, ..
            } => {
                winners = Some(w);
                final_turn = turn.unwrap_or(final_turn);
            }
        }
    }

    if let Some(labels) = shadow {
        if sidecar.is_none_or(|rows| rows.len() != input_idx) {
            return Err("Original behavior provenance length mismatch".into());
        }
        labels.finish()?;
    }

    if let Some(labels) = llm {
        labels.finish()?;
    }

    if winners.is_none() && !matches!(purpose, FeaturePurpose::Research { natural: false }) {
        return Err("record has no End line".to_owned());
    }
    if winners.is_some() != matches!(session.pending(), Pending::GameOver(_)) {
        return Err("record terminal marker differs from Pending::GameOver".to_owned());
    }

    // Compute final life totals and surviving seats for side_utility + AuxTargets4
    let final_state = session.state();
    let mut final_lives = [0_i32; MAX_SEATS];
    let mut surviving_seats = Vec::new();
    for (s, life) in final_lives.iter_mut().enumerate().take(seat_count) {
        let pid = PlayerId::new(s as u8);
        *life = final_state.players[s].life;
        if !final_state.has_left(pid) {
            surviving_seats.push(s as u8);
        }
    }

    Ok(super::streaming::FeatureReplaySummary {
        coverage,
        unencoded_decisions,
        targets: winners.map(|winners| {
            Targets::new(
                seat_count,
                &teams,
                &surviving_seats,
                &winners,
                final_turn,
                final_lives,
                session.snapshot_hash(),
            )
        }),
        snapshot_hash: session.snapshot_hash(),
    })
}

fn cancelled_cast_inputs<D: baylee_engine::engine::LoopDetection>(
    preset: &baylee_core::preset::GamePreset,
    record: &[u8],
) -> Result<std::collections::BTreeSet<u64>, String> {
    let seat_count = preset.seats.len().clamp(1, MAX_SEATS);
    let mut session = Session::<D>::with_detection(preset)
        .ok_or_else(|| "preset failed to build session".to_owned())?;
    for s in 0..seat_count {
        session.take_over(PlayerId::new(s as u8));
    }
    let mut active_cast: [Vec<u64>; MAX_SEATS] = std::array::from_fn(|_| Vec::new());
    let mut cast_start_journal = [0_usize; MAX_SEATS];
    let mut cast_start_hash = [None::<u64>; MAX_SEATS];
    let mut cancelled = std::collections::BTreeSet::new();
    for line in record.split(|&b| b == b'\n').filter(|l| !l.is_empty()) {
        if let Line::Input {
            seat: seat_u8,
            action,
            n: input_n,
            ..
        } = serde_json::from_slice::<Line>(line).map_err(|e| e.to_string())?
        {
            let seat = PlayerId::new(seat_u8);
            if action.is_automation_setting() {
                let _ = session.act(seat, action);
                continue;
            }
            let s_idx = usize::from(seat_u8).min(MAX_SEATS - 1);
            let view = session.observe_view_with_payment_context(seat);
            let journal_before = session.state().journal.len();
            if matches!(session.pending(), Pending::Priority { .. })
                && view.casting.is_none()
                && view.announced_cast.is_none()
                && view.owed.is_none()
            {
                active_cast[s_idx].clear();
                cast_start_journal[s_idx] = journal_before;
                cast_start_hash[s_idx] = Some(session.snapshot_hash());
            }
            active_cast[s_idx].push(input_n);
            let _ = session.act(seat, action);
            let entries = session.state().journal.entries();
            let start = cast_start_journal[s_idx].min(journal_before);
            let tail = entries.get(start..).unwrap_or(entries);
            let cast_cancelled = tail.iter().any(|entry| {
                matches!(
                    entry.event,
                    baylee_engine::event::GameEvent::CastCancelled { player, .. }
                        if player == seat
                )
            });
            let reversed_to_start = cast_start_hash[s_idx] == Some(session.snapshot_hash());
            if cast_cancelled || reversed_to_start {
                cancelled.extend(active_cast[s_idx].drain(..));
                cast_start_journal[s_idx] = entries.len();
                cast_start_hash[s_idx] = Some(session.snapshot_hash());
            }
        }
    }
    Ok(cancelled)
}

fn encode_selected_state(
    encoder: u32,
    view: &baylee_view::PlayerView,
    pending: Option<&Pending>,
    knowledge: Option<&SeatKnowledge4>,
    teams: &[Option<u8>],
) -> crate::features4::EncodedState4 {
    if encoder == 11 {
        crate::features11::encode_state11(view, pending, knowledge, teams)
    } else if encoder == 9 {
        crate::features9::encode_state9(view, pending, knowledge, teams)
    } else if encoder == 8 {
        crate::features8::encode_state8(view, pending, knowledge, teams)
    } else {
        encode_state7(view, pending, knowledge, teams)
    }
}

#[cfg(test)]
mod seat_mind_tests {
    use super::*;

    fn mind(kind: MindKind, model: &str) -> SeatMind {
        SeatMind {
            kind,
            model: model.to_owned(),
            effort: String::new(),
        }
    }

    /// Without a filter every person and language model counts; with one, only
    /// seats declaring that exact model do, never a person, house or other model.
    #[test]
    fn a_model_filter_keeps_only_that_declared_model() {
        let astra = "gpt-6-astra";
        assert!(mind(MindKind::LlmCli, astra).is_live_demonstrator(&[], false));
        assert!(mind(MindKind::LlmApi, "other").is_live_demonstrator(&[], false));
        assert!(mind(MindKind::Human, "").is_live_demonstrator(&[], false));
        assert!(!mind(MindKind::House, "").is_live_demonstrator(&[], false));
        assert!(!mind(MindKind::Scripted, "").is_live_demonstrator(&[], false));

        assert!(mind(MindKind::LlmCli, astra).is_live_demonstrator(&[astra.to_owned()], false));
        assert!(mind(MindKind::LlmApi, astra).is_live_demonstrator(&[astra.to_owned()], false));
        assert!(
            !mind(MindKind::LlmApi, "gpt-6-astra-mini").is_live_demonstrator(&[astra.to_owned()], false)
        );
        assert!(!mind(MindKind::Human, "").is_live_demonstrator(&[astra.to_owned()], false));
        assert!(!mind(MindKind::House, astra).is_live_demonstrator(&[astra.to_owned()], false));
    }

    /// Several models, bare or with an effort, each keep their own seats and
    /// nothing else.
    #[test]
    fn several_model_filters_keep_each_of_their_models() {
        let two = ["gpt-6-astra".to_owned(), "gpt-6-terra@low".to_owned()];
        assert!(mind(MindKind::LlmCli, "gpt-6-astra").is_live_demonstrator(&two, false));
        let mut terra = mind(MindKind::LlmApi, "gpt-6-terra");
        assert!(!terra.is_live_demonstrator(&two, false));
        terra.effort = "low".to_owned();
        assert!(terra.is_live_demonstrator(&two, false));
        assert!(!mind(MindKind::LlmApi, "gpt-6-sol").is_live_demonstrator(&two, false));
        assert!(!mind(MindKind::Human, "").is_live_demonstrator(&two, false));
    }

    /// With tiers the house, a net that declared nothing, a model-less MCP seat and a person all
    /// weigh, whatever the model filter says; a model still needs the filter.
    #[test]
    fn tiers_admit_house_mcp_and_persons_but_not_a_model_outside_the_filter() {
        let filter = ["gpt-6-astra".to_owned()];
        for kind in [MindKind::House, MindKind::Mcp, MindKind::Undeclared, MindKind::Human] {
            assert!(mind(kind, "").is_live_demonstrator(&filter, true));
            assert!(!mind(kind, "").is_live_demonstrator(&filter, false));
        }
        assert!(!mind(MindKind::LlmApi, "gpt-6-sol").is_live_demonstrator(&filter, true));
        assert!(!mind(MindKind::Scripted, "").is_live_demonstrator(&filter, true));
    }
}
