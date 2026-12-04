use super::*;
use baylee_core::preset::AIProfile;
use baylee_engine::choice::{AttackerBound, BlockDemand, BlockOption, NumberPrompt};
use baylee_train_ops::admission::ProbabilityContract;

#[test]
fn strict_subset_map_uses_logits_and_only_cardinality_constraints() {
    let mut cands = EncodedCandidates4 {
        head: HeadKind4::SubsetPick,
        pending_kind: PendingKind4::ChooseCards,
        min_choices: 0,
        max_choices: 3,
        candidates: vec![crate::features4::Candidate4::default(); 3],
        pairs: vec![],
        pair_objects: vec![],
    };
    assert_eq!(
        strict_subset_map(&[-0.2, 0.1, 2.0], &cands).unwrap(),
        vec![0, 1, 1]
    );
    cands.max_choices = 1;
    assert_eq!(
        strict_subset_map(&[-0.2, 0.1, 2.0], &cands).unwrap(),
        vec![0, 0, 1]
    );
    cands.min_choices = 2;
    cands.max_choices = 3;
    assert_eq!(
        strict_subset_map(&[-0.2, -1.0, 2.0], &cands).unwrap(),
        vec![1, 0, 1]
    );
    assert!(strict_subset_map(&[f32::NAN, 0.1, 2.0], &cands).is_err());
}

#[test]
fn strict_pair_map_maximizes_legal_score_and_rejects_missing_options() {
    let view = view();
    let blocker = ObjectId::new(111, 0);
    let attackers = [ObjectId::new(112, 0), ObjectId::new(113, 0)];
    let pending = Pending::ChooseBlockers {
        player: view.seat,
        attacker: PlayerId::new(1),
        blockers: vec![BlockOption {
            blocker,
            attackers: attackers.to_vec(),
        }],
        capacity: vec![],
        obeying: vec![],
        demands: vec![],
        bounds: vec![],
    };
    let mut candidates = menu(&view, &pending);
    assert_eq!(candidates.pairs.len(), 2);
    assert_eq!(
        strict_pair_map(&[1.0, 2.0], &candidates, &pending).unwrap(),
        vec![0, 1]
    );
    assert_eq!(
        strict_pair_map(&[-1.0, -2.0], &candidates, &pending).unwrap(),
        vec![0, 0]
    );
    candidates.pairs.pop();
    candidates.pair_objects.pop();
    assert!(strict_pair_map(&[1.0], &candidates, &pending).is_err());
}

#[test]
fn strict_pair_map_solves_large_independent_blocker_menus() {
    let view = view();
    let attackers = [
        ObjectId::new(110, 0),
        ObjectId::new(111, 0),
        ObjectId::new(112, 0),
    ];
    let blockers: Vec<_> = (120..130)
        .map(|id| BlockOption {
            blocker: ObjectId::new(id, 0),
            attackers: attackers.to_vec(),
        })
        .collect();
    let double = blockers[0].blocker;
    let pending = Pending::ChooseBlockers {
        player: view.seat,
        attacker: PlayerId::new(1),
        capacity: vec![baylee_engine::choice::BlockCapacity {
            blocker: double,
            most: Some(2),
        }],
        blockers,
        obeying: vec![],
        demands: vec![],
        bounds: vec![],
    };
    let choices = menu(&view, &pending);
    assert_eq!(choices.pairs.len(), 30);
    let logits: Vec<_> = choices
        .pair_objects
        .iter()
        .map(|&(_, attacker)| {
            if attacker == attackers[1] {
                3.0
            } else if attacker == attackers[2] {
                2.0
            } else {
                1.0
            }
        })
        .collect();
    let selected = strict_pair_map(&logits, &choices, &pending).unwrap();
    for (&(blocker, attacker), &bit) in choices.pair_objects.iter().zip(&selected) {
        let wanted = attacker == attackers[1] || (blocker == double && attacker == attackers[2]);
        assert_eq!(bit, u8::from(wanted));
    }
    let PlayerAction::DeclareBlockers { blockers } =
        strict_block_action(&choices, &pending, &selected).unwrap()
    else {
        panic!("blocker declaration");
    };
    assert_eq!(blockers.len(), 11);
}

#[test]
fn greedy_policy_honors_required_blocks_even_when_the_logits_prefer_no_block() {
    let view = view();
    let blocker = ObjectId::new(111, 0);
    let attacker = ObjectId::new(112, 0);
    let pairs = vec![(blocker, attacker)];
    let pending = Pending::ChooseBlockers {
        player: view.seat,
        attacker: PlayerId::new(1),
        blockers: vec![BlockOption {
            blocker,
            attackers: vec![attacker],
        }],
        capacity: vec![],
        obeying: pairs.clone(),
        demands: vec![BlockDemand {
            blocker,
            attacker,
            count: 1,
        }],
        bounds: vec![],
    };
    let cands = menu(&view, &pending);
    let mut rng = Rng::new(77);
    let (action, _, lp, target) = PolicySampler4 {
        tactician: None,
        distill: None,
        explorer: None,
        mode: PolicyMode4::Raw,
        temperature: 0.0,
        rng: &mut rng,
        active_source: None,
        guard: &mut crate::netplay4::ChoiceGuard4::default(),
        rules: &mut crate::netplay4::TacticRules4::default(),
    }
    .select(
        &cands,
        &view,
        &pending,
        PolicyOutputs4 {
            embeddings: None,
            cand_logits: &[],
            pair_logits: &[-10.0],
            scalar_pred: 0.0,
            value: 0.4,
        },
    )
    .unwrap();
    assert_eq!(
        action,
        PlayerAction::DeclareBlockers {
            blockers: pairs.clone()
        }
    );
    assert!(pending.answer_fault(&action).is_none());
    assert_eq!(lp, None);
    assert_eq!(target.free_mask, vec![0]);

    let truncated = EncodedCandidates4 {
        pairs: vec![],
        pair_objects: vec![],
        ..cands
    };
    let (action, _) = required_block(&truncated, &view, &pending, &TeacherTarget4::default(), &[])
        .unwrap()
        .unwrap();
    assert_eq!(action, PlayerAction::DeclareBlockers { blockers: pairs });
}

fn view() -> PlayerView {
    let deck = crate::housedeck::HouseDeck::named("victory").unwrap();
    let mut preset = crate::selfplay::table_for(12, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
    preset.format = baylee_core::preset::FormatId::Freeform;
    preset.modifiers.clear();
    let spell = baylee_cards::all()
        .find(|card| card.name() == "Shock")
        .unwrap()
        .index;
    for seat in &mut preset.seats {
        let mut entry = seat.deck[0];
        entry.card = spell;
        entry.rule_print = None;
        entry.choices = baylee_core::card_metadata::DeckChoices::default();
        seat.starting_hand = Some(vec![entry; 3]);
    }
    baylee_gamehost::Session::new(&preset)
        .unwrap()
        .observe_view(PlayerId::new(0))
}

fn menu(view: &PlayerView, pending: &Pending) -> EncodedCandidates4 {
    let state = encode_state4(view, Some(pending), None, &[]);
    encode_candidates4(&state, view, pending)
}

fn select(
    mode: PolicyMode4,
    view: &PlayerView,
    pending: &Pending,
    cands: &EncodedCandidates4,
    logits: &[f32],
    scalar: f32,
) -> (PlayerAction, Option<f32>, TeacherTarget4) {
    let mut rng = Rng::new(77);
    let (action, _, lp, target) = PolicySampler4 {
        tactician: None,
        distill: None,
        explorer: None,
        mode,
        temperature: 0.8,
        rng: &mut rng,
        active_source: None,
        guard: &mut crate::netplay4::ChoiceGuard4::default(),
        rules: &mut crate::netplay4::TacticRules4::default(),
    }
    .select(
        cands,
        view,
        pending,
        PolicyOutputs4 {
            embeddings: None,
            cand_logits: logits,
            pair_logits: logits,
            scalar_pred: scalar,
            value: 0.4,
        },
    )
    .unwrap();
    (action, lp, target)
}

#[test]
fn tactical_demonstrations_are_house_never_ppo_and_raw_greedy_scalar_are_not_stochastic() {
    for head in [
        HeadKind4::SingleChoice,
        HeadKind4::SubsetPick,
        HeadKind4::PairPick,
        HeadKind4::ScalarValue,
    ] {
        let tactical = PolicyMode4::Tactical.provenance(0.8, 4, head, Some(-2.0));
        assert_eq!(tactical.source, SourceKind4::House);
        assert!(!tactical.has_logprob);
        assert_eq!(tactical.behavior_logprob, 0.0);
        let greedy = PolicyMode4::Raw.provenance(0.0, 4, head, Some(-2.0));
        assert_eq!(greedy.source, SourceKind4::Net);
        assert!(!greedy.has_logprob);
        let stochastic = PolicyMode4::Raw.provenance(0.8, 4, head, Some(-2.0));
        // Every sampled head keeps its draw's probability; the menu decides
        // whether the answer does (`certifies_behavior_probability4`).
        assert_eq!(stochastic.has_logprob, head != HeadKind4::ScalarValue);
        if stochastic.has_logprob {
            assert_eq!(stochastic.behavior_logprob, -2.0);
        }
        // An answer that is no plain draw carries no probability at all.
        let undrawn = PolicyMode4::Raw.provenance(0.8, 4, head, None);
        assert_eq!(undrawn.source, SourceKind4::Net);
        assert!(!undrawn.has_logprob);
        assert_eq!(undrawn.behavior_logprob, 0.0);
    }
    for tau in [-1.0, 0.00001, 0.2, 0.35, f32::NAN, f32::INFINITY] {
        assert!(!valid_raw_temperature(tau));
    }
    assert!(valid_raw_temperature(0.0));
    assert!(valid_raw_temperature(0.35001));
}

#[test]
fn entire_categorical_menu_loses_probability_if_a_candidate_is_aliased() {
    use crate::features4::supports_behavior_probability4;
    let view = view();
    let pending = Pending::Mulligan {
        player: view.seat,
        taken: 0,
        next_is_free: false,
        can_take: true,
    };
    let mut cands = menu(&view, &pending);
    assert!(supports_behavior_probability4(&cands, &view, &pending));
    cands.candidates.push(cands.candidates[0].clone());
    assert!(!supports_behavior_probability4(&cands, &view, &pending));
    cands.candidates.pop();
    cands.head = HeadKind4::SubsetPick;
    assert!(!supports_behavior_probability4(&cands, &view, &pending));
    cands.head = HeadKind4::PairPick;
    assert!(!supports_behavior_probability4(&cands, &view, &pending));
}

#[test]
fn raw_single_bypasses_mulligan_rules_and_matches_raw_categorical_probability() {
    let view = view();
    let pending = Pending::Mulligan {
        player: view.seat,
        taken: 0,
        next_is_free: false,
        can_take: true,
    };
    let cands = menu(&view, &pending);
    let logits = [20.0, -20.0];
    let (raw, lp, _) = select(PolicyMode4::Raw, &view, &pending, &cands, &logits, 0.2);
    let (tactical, _, _) = select(PolicyMode4::Tactical, &view, &pending, &cands, &logits, 0.2);
    assert_eq!(raw, PlayerAction::MulliganKeep);
    assert_eq!(tactical, PlayerAction::MulliganTake);
    assert!(lp.is_some_and(|lp| lp.abs() < 1e-6));
    let logits = [0.4, -0.7];
    let (_, lp, target) = select(PolicyMode4::Raw, &view, &pending, &cands, &logits, 0.2);
    let chosen = usize::from(target.single_idx);
    let expected = logits[chosen] / 0.8 - ((logits[0] / 0.8).exp() + (logits[1] / 0.8).exp()).ln();
    assert!(lp.is_some_and(|lp| (lp - expected).abs() < 1e-6));
}

/// The raw subset and pair samplers' draws are returned as drawn, with the
/// drawn mask's own probability where no count can move it; whether the
/// answer keeps it is the menu's question: a discard's decoder may fill a
/// short draw, so its menu is not certified, nor is a block of creatures
/// the encoder places on no entity.
#[test]
fn raw_subset_and_pair_preserve_unmodified_sampler_masks_with_their_draw_probability() {
    let view = view();
    let subset = Pending::DiscardChoice {
        player: view.seat,
        count: 1,
    };
    let subset_menu = menu(&view, &subset);
    let subset_logits = vec![0.4; subset_menu.candidates.len()];
    let mut rng = Rng::new(77);
    let (mask, free, seq, lp) =
        sample_subset_constrained(&subset_logits, &subset_menu, &subset, 0.8, &mut rng);
    let (_, raw_lp, target) = select(
        PolicyMode4::Raw,
        &view,
        &subset,
        &subset_menu,
        &subset_logits,
        0.2,
    );
    assert_eq!(
        (target.multi_mask, target.free_mask, target.pick_sequence),
        (mask, free, seq)
    );
    assert_eq!(raw_lp.map(f32::to_bits), Some(lp.to_bits()));
    for contract in [
        ProbabilityContract::Categorical,
        ProbabilityContract::Combat,
    ] {
        assert!(!crate::features4::certifies_behavior_probability4(
            contract,
            &subset_menu,
            &view,
            &subset
        ));
    }
    let a = ObjectId::new(111, 0);
    let b = ObjectId::new(112, 0);
    let pair = Pending::ChooseBlockers {
        player: view.seat,
        attacker: PlayerId::new(1),
        blockers: vec![BlockOption {
            blocker: a,
            attackers: vec![b],
        }],
        capacity: vec![],
        obeying: vec![],
        demands: vec![],
        bounds: vec![],
    };
    let pair_menu = menu(&view, &pair);
    let pair_logits = vec![0.4; pair_menu.pairs.len()];
    let mut rng = Rng::new(77);
    let (mask, free, seq, lp) =
        sample_pairs_constrained(&pair_logits, &pair_menu, &pair, 0.8, &mut rng);
    let (_, raw_lp, target) = select(
        PolicyMode4::Raw,
        &view,
        &pair,
        &pair_menu,
        &pair_logits,
        0.2,
    );
    assert_eq!(
        (target.multi_mask, target.free_mask, target.pick_sequence),
        (mask, free, seq)
    );
    assert_eq!(raw_lp.map(f32::to_bits), lp.map(f32::to_bits));
    assert!(raw_lp.is_some(), "no count moves a plain block");
    // These creatures stand on no entity of the view, so the encoder places
    // no pair and even the combat contract leaves the menu out
    // (`features4::combat_probability_tests` certifies placed ones).
    assert!(
        pair_menu
            .pairs
            .iter()
            .all(|&[blocker, attacker]| blocker < 0 || attacker < 0),
        "{:?}",
        pair_menu.pairs
    );
    assert!(!crate::features4::certifies_behavior_probability4(
        ProbabilityContract::Combat,
        &pair_menu,
        &view,
        &pair
    ));
    assert!(!crate::features4::certifies_behavior_probability4(
        ProbabilityContract::Categorical,
        &pair_menu,
        &view,
        &pair
    ));
}

/// A blocker draw a menace attacker's count changed (CR 702.111b) is no draw
/// from the plain policy, and the same answer drawn as it stands also stands
/// for the draws the counts turn into it
/// (`repaired_and_unrepaired_pair_draws_share_final_probability_mass`): no
/// blocker answer carries a behaviour probability, so PPO reads no importance
/// weight from it.
#[test]
fn a_blocker_answer_carries_no_behavior_probability_repaired_or_drawn_whole() {
    let view = view();
    let (b0, b1) = (ObjectId::new(20, 0), ObjectId::new(21, 0));
    let (a0, a1) = (ObjectId::new(30, 0), ObjectId::new(31, 0));
    let pending = Pending::ChooseBlockers {
        player: view.seat,
        attacker: PlayerId::new(1),
        blockers: vec![
            BlockOption {
                blocker: b0,
                attackers: vec![a0, a1],
            },
            BlockOption {
                blocker: b1,
                attackers: vec![a0, a1],
            },
        ],
        capacity: vec![],
        obeying: vec![],
        demands: vec![],
        bounds: vec![AttackerBound {
            attacker: a0,
            min_blockers: 2,
            max_blockers: u32::MAX,
        }],
    };
    let cands = EncodedCandidates4 {
        head: HeadKind4::PairPick,
        pending_kind: crate::features4::PendingKind4::DeclareBlockers,
        min_choices: 0,
        max_choices: 2,
        candidates: Vec::new(),
        pairs: vec![[0, 2], [0, 3], [1, 2], [1, 3]],
        pair_objects: vec![(b0, a0), (b0, a1), (b1, a0), (b1, a1)],
    };
    let answer = |logits: &[f32]| {
        let (action, lp, _) = select(PolicyMode4::Raw, &view, &pending, &cands, logits, 0.2);
        let provenance = PolicyMode4::Raw.provenance(0.8, 2, HeadKind4::PairPick, lp);
        (action, provenance)
    };
    let both = PlayerAction::DeclareBlockers {
        blockers: vec![(b0, a0), (b1, a0)],
    };
    // b0 drawn alone on a0: b1 joins it, and the answer has no probability.
    let (action, corrected) = answer(&[20.0, -20.0, -20.0, -20.0]);
    assert_eq!(action, both);
    assert!(!corrected.has_logprob);
    assert_eq!(corrected.behavior_logprob, 0.0);
    // Both drawn on a0: the count is met, and the answer still has none.
    let (action, drawn) = answer(&[20.0, -20.0, 20.0, -20.0]);
    assert_eq!(action, both);
    assert!(!drawn.has_logprob);
    assert_eq!(drawn.behavior_logprob, 0.0);
}

#[test]
fn raw_scalar_uses_prediction_instead_of_max_x_override() {
    let view = view();
    let pending = Pending::ChooseNumber {
        player: view.seat,
        min: 0,
        max: 10,
        reason: NumberPrompt::X,
    };
    let mut cands = menu(&view, &pending);
    cands.min_choices = 0;
    cands.max_choices = 10;
    let (raw, _, _) = select(PolicyMode4::Raw, &view, &pending, &cands, &[], 0.2);
    let (tactical, _, _) = select(PolicyMode4::Tactical, &view, &pending, &cands, &[], 0.2);
    assert_eq!(raw, PlayerAction::ChooseNumber(2));
    assert_eq!(tactical, PlayerAction::ChooseNumber(10));
}

/// At a table a trampler's last blocker is asked too (CR 702.19b). The net was
/// never taught that question: the tactical answer is what it calls lethal,
/// whatever the scalar says, and even a raw answer stays inside its bounds.
#[test]
fn a_tramplers_last_share_is_lethal_and_stays_in_bounds() {
    let view = view();
    let pending = Pending::ChooseNumber {
        player: view.seat,
        min: 3,
        max: 5,
        reason: NumberPrompt::CombatDamage {
            source: baylee_core::ids::ObjectId::new(1, 0),
            recipient: baylee_core::ids::ObjectId::new(2, 0),
            index: 1,
            of: 2,
            left: 5,
            lethal: Some(3),
        },
    };
    let cands = menu(&view, &pending);
    let (tactical, _, _) = select(PolicyMode4::Tactical, &view, &pending, &cands, &[], 0.9);
    assert_eq!(tactical, PlayerAction::ChooseNumber(3));
    for scalar in [0.0, 0.9] {
        let (raw, _, _) = select(PolicyMode4::Raw, &view, &pending, &cands, &[], scalar);
        assert!(pending.answer_fault(&raw).is_none(), "{raw:?}");
    }
}

#[test]
fn raw_sampler_refuses_unsupported_temperatures_and_nonfinite_outputs() {
    let view = view();
    let pending = Pending::Mulligan {
        player: view.seat,
        taken: 0,
        next_is_free: false,
        can_take: true,
    };
    let cands = menu(&view, &pending);
    for (temperature, logits) in [(0.2, [0.0, 1.0]), (0.8, [f32::NAN, 0.0])] {
        let mut rng = Rng::new(1);
        let result = PolicySampler4 {
            tactician: None,
            distill: None,
            explorer: None,
            mode: PolicyMode4::Raw,
            temperature,
            rng: &mut rng,
            active_source: None,
            guard: &mut crate::netplay4::ChoiceGuard4::default(),
            rules: &mut crate::netplay4::TacticRules4::default(),
        }
        .select(
            &cands,
            &view,
            &pending,
            PolicyOutputs4 {
                embeddings: None,
                cand_logits: &logits,
                pair_logits: &[],
                scalar_pred: 0.5,
                value: 0.5,
            },
        );
        assert!(result.is_err());
    }
}

#[test]
fn categorical_frequency_and_logprob_describe_the_same_raw_distribution() {
    let logits = [0.0, 1.0];
    let tau = 0.8;
    let expected = 1.0 / (1.0 + (-1.0_f32 / tau).exp());
    let mut rng = Rng::new(9123);
    let mut selected = 0_u32;
    for _ in 0..20_000 {
        let (index, lp) = sample_categorical(&logits, tau, &mut rng);
        let p = if index == 1 { expected } else { 1.0 - expected };
        assert!((lp - p.ln()).abs() < 1e-6);
        selected += u32::from(index == 1);
    }
    assert!((f64::from(selected) / 20_000.0 - f64::from(expected)).abs() < 0.015);
}

#[test]
fn raw_reencode_gate_rejects_decoder_minimum_fill_including_forced_bits() {
    let view = view();
    let pending = Pending::DiscardChoice {
        player: view.seat,
        count: 2,
    };
    let cands = menu(&view, &pending);
    let sampled = TeacherTarget4 {
        multi_mask: vec![0; cands.candidates.len()],
        ..TeacherTarget4::default()
    };
    let repaired = decode_action4(&cands, &view, &pending, &sampled).unwrap();
    assert!(pending.answer_fault(&repaired).is_none());
    assert!(!decoded_matches_sample(
        &cands, &pending, &repaired, &sampled
    ));
    let valid = crate::features4::encode_teacher_action4(&cands, &pending, &repaired).unwrap();
    assert!(decoded_matches_sample(&cands, &pending, &repaired, &valid));
}
