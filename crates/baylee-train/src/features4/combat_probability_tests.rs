//! The combat contract (`ProbabilityContract::Combat`): which attackers' and
//! blockers' draws keep the sampler's probability, and that it is exact.
use super::*;
use crate::deckgen::Rng;
use crate::housedeck::HouseDeck;
use crate::selfplay::table_for;
use baylee_core::preset::AIProfile;
use baylee_engine::choice::{AttackLimit, AttackerBound, BlockDemand, BlockOption};
use baylee_gamehost::Session;
use baylee_train_ops::admission::{
    ATTACKERS_PENDING_KIND, BLOCKERS_PENDING_KIND, ProbabilityContract,
};

const TAU: f32 = 0.7;

fn view() -> PlayerView {
    let deck = HouseDeck::named("victory").unwrap();
    let preset = table_for(42, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
    let session = Session::new(&preset).unwrap();
    session.view_for(PlayerId::new(0)).unwrap().1
}

fn creature(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

const PLAYER: Defender = Defender::Player(PlayerId::new(1));

fn walker() -> Defender {
    Defender::Planeswalker(creature(40))
}

/// Three creatures against a player and a planeswalker: the second attacks
/// if able, the third may attack only the player. The menu as the encoder
/// lays it out, every creature's first defender first.
fn attack() -> (Pending, EncodedCandidates4) {
    let (c0, c1, c2) = (creature(10), creature(11), creature(12));
    let pending = Pending::ChooseAttackers {
        player: PlayerId::new(0),
        attackers: vec![c0, c1, c2],
        defenders: vec![PLAYER, walker()],
        required: vec![c1],
        alone: Vec::new(),
        minimum_required: None,
        limits: vec![AttackLimit {
            creature: c2,
            defenders: vec![PLAYER],
        }],
    };
    let entry = |object, defender| Candidate4 {
        object_id: Some(object),
        defender: Some(defender),
        ..Candidate4::default()
    };
    let cands = EncodedCandidates4 {
        head: HeadKind4::SubsetPick,
        pending_kind: PendingKind4::DeclareAttackers,
        min_choices: 1,
        max_choices: 3,
        candidates: vec![
            entry(c0, PLAYER),
            entry(c1, PLAYER),
            entry(c2, PLAYER),
            entry(c0, walker()),
            entry(c1, walker()),
        ],
        pairs: Vec::new(),
        pair_objects: Vec::new(),
    };
    (pending, cands)
}

/// Two blockers that may each block either of two attackers, `bounds` on
/// the attackers' counts.
fn block(bounds: Vec<AttackerBound>) -> (Pending, EncodedCandidates4) {
    let (b0, b1, a0, a1) = (creature(20), creature(21), creature(30), creature(31));
    let pending = Pending::ChooseBlockers {
        player: PlayerId::new(0),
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
        capacity: Vec::new(),
        obeying: Vec::new(),
        demands: Vec::new(),
        bounds,
    };
    let cands = EncodedCandidates4 {
        head: HeadKind4::PairPick,
        pending_kind: PendingKind4::DeclareBlockers,
        min_choices: 0,
        max_choices: 2,
        candidates: Vec::new(),
        pairs: vec![[0, 2], [1, 2], [0, 3], [1, 3]],
        pair_objects: vec![(b0, a0), (b1, a0), (b0, a1), (b1, a1)],
    };
    (pending, cands)
}

/// The product over the draw's free entries of the Bernoulli terms the
/// sampler drew them with, `σ(l/τ)` taken and `1 − σ(l/τ)` left, in f64.
fn bernoulli_product(logits: &[f32], mask: &[u8], free_mask: &[u8]) -> f64 {
    (0..mask.len())
        .filter(|&i| free_mask[i] == 1)
        .map(|i| {
            let p = 1.0 / (1.0 + (-f64::from(logits[i]) / f64::from(TAU)).exp());
            if mask[i] == 1 { p } else { 1.0 - p }
        })
        .product()
}

/// Draws `draws` times and checks every draw: its log-probability is the
/// product of its free Bernoulli terms, and the samplers' own sum of
/// [`bernoulli_entry_logprob`] to the bit; it decodes to an answer the engine
/// takes that re-encodes to exactly the draw; its free entries are the
/// canonical ones. Returns each distinct answer's probability and count.
fn draw_all(
    view: &PlayerView,
    pending: &Pending,
    cands: &EncodedCandidates4,
    logits: &[f32],
    draws: usize,
) -> BTreeMap<Vec<u8>, (f64, usize)> {
    let mut rng = Rng::new(20_261_203);
    let mut answers = BTreeMap::new();
    for _ in 0..draws {
        let (mask, free_mask, sequence, lp) = match cands.head {
            HeadKind4::SubsetPick => {
                sample_subset_constrained(logits, cands, pending, TAU, &mut rng)
            }
            _ => {
                let (mask, free_mask, sequence, lp) =
                    sample_pairs_constrained(logits, cands, pending, TAU, &mut rng);
                (
                    mask,
                    free_mask,
                    sequence,
                    lp.expect("no count moves a draw"),
                )
            }
        };
        let expected = bernoulli_product(logits, &mask, &free_mask);
        assert!(
            (f64::from(lp) - expected.ln()).abs() < 1e-5,
            "{mask:?}: recorded {lp}, product {}",
            expected.ln()
        );
        let summed: f32 = (0..mask.len())
            .filter(|&i| free_mask[i] == 1)
            .map(|i| bernoulli_entry_logprob(logits[i], 1.0 / TAU, mask[i] == 1))
            .sum();
        assert_eq!(lp.to_bits(), summed.to_bits(), "{mask:?}");
        let target = TeacherTarget4 {
            multi_mask: mask.clone(),
            free_mask: free_mask.clone(),
            pick_sequence: sequence,
            ..TeacherTarget4::default()
        };
        let action = decode_action4(cands, view, pending, &target).expect("decodes");
        assert_eq!(pending.answer_fault(&action), None, "{action:?}");
        assert_eq!(
            encode_executed_action4(cands, pending, &action).map(|t| t.multi_mask),
            Some(mask.clone()),
            "the answer is the draw"
        );
        assert!(combat_draw_is_canonical(cands, pending, &mask, &free_mask));
        let entry = answers.entry(mask).or_insert((f64::from(lp).exp(), 0));
        entry.1 += 1;
    }
    answers
}

/// The answers' probabilities sum to one, so none is lost to an answer the
/// engine refuses or shared with another draw, and they are the frequencies
/// the sampler draws them with.
fn assert_exact_distribution(answers: &BTreeMap<Vec<u8>, (f64, usize)>, draws: usize) {
    let total: f64 = answers.values().map(|(p, _)| p).sum();
    assert!((total - 1.0).abs() < 1e-5, "probabilities sum to {total}");
    for (mask, &(p, count)) in answers {
        let frequency = count as f64 / draws as f64;
        let sigma = (p * (1.0 - p) / draws as f64).sqrt();
        assert!(
            (frequency - p).abs() < 5.0 * sigma + 1e-9,
            "{mask:?}: drawn {frequency}, probability {p}"
        );
    }
}

/// A recorded attackers' subset keeps the product over its free entries of
/// the Bernoulli terms the sampler drew it with; every draw is its own legal
/// answer, so that product is the answer's probability.
#[test]
fn an_attacker_subsets_probability_is_the_product_of_its_free_bernoulli_terms() {
    let view = view();
    let (pending, cands) = attack();
    assert!(certifies_behavior_probability4(
        ProbabilityContract::Combat,
        &cands,
        &view,
        &pending
    ));
    assert!(
        !certifies_behavior_probability4(ProbabilityContract::Categorical, &cands, &view, &pending),
        "the categorical contract certifies no subset"
    );
    let logits = [0.9_f32, -0.3, 1.4, 0.2, -1.1];
    let draws = 20_000;
    let answers = draw_all(&view, &pending, &cands, &logits, draws);
    // The second creature attacks one of two; the first one of two or not;
    // the third the player or not.
    assert_eq!(answers.len(), 3 * 2 * 2);
    assert_exact_distribution(&answers, draws);
}

/// A blockers' assignment no attacker's count can move keeps its draw's
/// probability; where a count can move one (menace, or fewer blockers
/// allowed than may block), no assignment keeps one, drawn whole or not.
#[test]
fn a_blocker_assignment_keeps_its_probability_only_where_no_count_can_move_it() {
    let view = view();
    let (pending, cands) = block(Vec::new());
    assert!(certifies_behavior_probability4(
        ProbabilityContract::Combat,
        &cands,
        &view,
        &pending
    ));
    let logits = [0.6_f32, -0.4, 0.1, 1.2];
    let draws = 20_000;
    let answers = draw_all(&view, &pending, &cands, &logits, draws);
    assert_eq!(answers.len(), 3 * 3);
    assert_exact_distribution(&answers, draws);

    let a0 = creature(30);
    for bound in [
        AttackerBound {
            attacker: a0,
            min_blockers: 2,
            max_blockers: u32::MAX,
        },
        AttackerBound {
            attacker: a0,
            min_blockers: 0,
            max_blockers: 1,
        },
    ] {
        let (pending, cands) = block(vec![bound]);
        assert!(attacker_counts_may_move(&cands, &pending));
        for contract in [
            ProbabilityContract::Combat,
            ProbabilityContract::Categorical,
        ] {
            assert!(
                !certifies_behavior_probability4(contract, &cands, &view, &pending),
                "{bound:?} under {contract:?}"
            );
        }
    }
    // A count that allows every creature that may block moves nothing.
    let (pending, cands) = block(vec![AttackerBound {
        attacker: a0,
        min_blockers: 1,
        max_blockers: 2,
    }]);
    assert!(supports_combat_probability4(&cands, &view, &pending));
}

/// What the combat contract leaves out of the attackers' and blockers'
/// menus, and every other subset.
#[test]
fn menus_whose_draws_may_be_refused_or_shared_are_not_certified() {
    let view = view();
    let certified = |pending: &Pending, cands: &EncodedCandidates4| {
        supports_combat_probability4(cands, &view, pending)
    };
    let (pending, cands) = attack();
    assert!(certified(&pending, &cands));
    let with = |edit: fn(&mut Pending)| {
        let mut pending = pending.clone();
        edit(&mut pending);
        pending
    };
    // A creature that may attack only alone.
    let alone = with(|pending| {
        if let Pending::ChooseAttackers { alone, .. } = pending {
            alone.push(ObjectId::new(10, 0));
        }
    });
    assert!(!certified(&alone, &cands));
    // More creatures that attack if able than the menu can declare.
    let unmet = with(|pending| {
        if let Pending::ChooseAttackers { required, .. } = pending {
            required.push(ObjectId::new(13, 0));
        }
    });
    assert!(!certified(&unmet, &cands));
    // An entry for a defender its creature may not attack.
    let mut limited = cands.clone();
    limited.candidates.push(Candidate4 {
        object_id: Some(creature(12)),
        defender: Some(walker()),
        ..Candidate4::default()
    });
    assert!(!certified(&pending, &limited));
    // An entry twice: the second never re-encodes to itself.
    let mut twice = cands.clone();
    twice.candidates.push(twice.candidates[0].clone());
    assert!(!certified(&pending, &twice));
    // An entry without its defender.
    let mut open = cands.clone();
    open.candidates[2].defender = None;
    assert!(!certified(&pending, &open));
    // Another subset: a discard's decoder fills a short draw.
    let discard = Pending::DiscardChoice {
        player: PlayerId::new(0),
        count: 1,
    };
    let mut cards = cands.clone();
    cards.pending_kind = PendingKind4::DiscardChoice;
    assert!(!certified(&discard, &cards));

    let (pending, cands) = block(Vec::new());
    assert!(certified(&pending, &cands));
    // A block requirement refuses the draws that obey it less.
    let mut demanded = pending.clone();
    if let Pending::ChooseBlockers {
        obeying, demands, ..
    } = &mut demanded
    {
        obeying.push((creature(20), creature(30)));
        demands.push(BlockDemand {
            blocker: creature(20),
            attacker: creature(30),
            count: 1,
        });
    }
    assert!(!certified(&demanded, &cands));
    // A pair the encoder could not place.
    let mut unplaced = cands.clone();
    unplaced.pairs[3] = [1, -1];
    assert!(!certified(&pending, &unplaced));
    // A pair the question does not offer.
    let mut unoffered = cands.clone();
    unoffered.pair_objects[3] = (creature(21), creature(32));
    assert!(!certified(&pending, &unoffered));
    // The head and the question must agree.
    assert!(!certified(&attack().0, &cands));
}

/// A recorded draw's free entries are held to the sampler's canonical ones
/// for its mask, with one free at least; the order an answer's re-encoding
/// visits in is not the sampler's.
#[test]
fn a_recorded_combat_draw_must_carry_the_samplers_free_entries() {
    let (pending, cands) = attack();
    let mask = [0, 0, 1, 1, 1];
    let canonical = subset_free_mask_of(&cands, &pending, &mask).unwrap();
    assert_eq!(
        canonical,
        [1, 1, 1, 1, 0],
        "the second creature's last entry is forced"
    );
    assert!(combat_draw_is_canonical(
        &cands, &pending, &mask, &canonical
    ));
    let reordered = compute_subset_free_mask(&cands, &pending, &mask, &[4, 3, 2]);
    assert_ne!(reordered, canonical);
    assert!(!combat_draw_is_canonical(
        &cands, &pending, &mask, &reordered
    ));
    assert!(!combat_draw_is_canonical(&cands, &pending, &mask, &[0; 5]));
    assert!(!combat_draw_is_canonical(
        &cands,
        &pending,
        &mask[..4],
        &canonical[..4]
    ));
    let (pending, cands) = block(Vec::new());
    let mask = [1, 0, 0, 1];
    assert!(combat_draw_is_canonical(
        &cands,
        &pending,
        &mask,
        &[1, 1, 0, 1]
    ));
    assert!(!combat_draw_is_canonical(
        &cands,
        &pending,
        &mask,
        &[1, 1, 1, 1]
    ));
}

/// Admission reads a combat frame's question by its `PendingKind4`.
#[test]
fn admission_reads_the_combat_questions_by_their_pending_kinds() {
    assert_eq!(PendingKind4::DeclareAttackers as u8, ATTACKERS_PENDING_KIND);
    assert_eq!(PendingKind4::DeclareBlockers as u8, BLOCKERS_PENDING_KIND);
}

/// The stable term is the plain one where the plain one is exact, and keeps
/// the skipped entry's probability where `1 − σ(z)` cancels in f32.
#[test]
fn the_bernoulli_term_survives_where_one_minus_p_cancels() {
    for z in [-3.0_f32, -0.5, 0.0, 0.5, 3.0] {
        let p = 1.0 / (1.0 + f64::from(-z).exp());
        assert!((f64::from(bernoulli_entry_logprob(z, 1.0, true)) - p.ln()).abs() < 1e-6);
        assert!((f64::from(bernoulli_entry_logprob(z, 1.0, false)) - (1.0 - p).ln()).abs() < 1e-6);
    }
    for z in [10.0_f32, 14.0, 16.0, 30.0] {
        // ln(1 − σ(z)) = −z − ln(1 + e^−z), exact in f64.
        let exact = -f64::from(z) - f64::from(-z).exp().ln_1p();
        let term = f64::from(bernoulli_entry_logprob(z, 1.0, false));
        assert!(
            (term - exact).abs() < 1e-5 * exact.abs(),
            "z {z}: {term} vs {exact}"
        );
    }
}

/// The trainer replays this draw (`tools/trainer/test_combat_contract4.py`,
/// `RECORDED`): the samplers' sum for it is the number its fixture records,
/// so `policy_math4` is held to what a collector writes, to the bit here and
/// within its audit there.
#[test]
fn the_trainers_replay_fixture_is_the_samplers_sum() {
    let logits = [0.9_f32, -0.3, 1.4];
    let (mask, free) = ([1_u8, 0, 1], [1_u8, 1, 0]);
    let mut sum = 0.0_f32;
    for i in 0..logits.len() {
        if free[i] == 1 {
            sum += bernoulli_entry_logprob(logits[i], 1.0 / TAU, mask[i] == 1);
        }
    }
    assert_eq!(sum.to_bits(), TRAINER_FIXTURE.to_bits(), "{sum:e}");
    let product = bernoulli_product(&logits, &mask, &free);
    assert!((f64::from(sum) - product.ln()).abs() < 1e-6);
}

/// [`the_trainers_replay_fixture_is_the_samplers_sum`]'s draw probability.
const TRAINER_FIXTURE: f32 = -0.745_732_25;
