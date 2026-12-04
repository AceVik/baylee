/// Whether the behaviour probability of an answer at this question is
/// certified under `contract`: a single choice by
/// [`supports_single_probability4`] under `contract`, an attackers'
/// subset or a blockers' assignment by [`supports_combat_probability4`] under
/// [`ProbabilityContract::Combat`] and [`ProbabilityContract::CombatMana`]
/// only, a number never. The test depends only
/// on the state and the offered menu, never on the answer drawn.
#[must_use]
pub fn certifies_behavior_probability4(
    contract: ProbabilityContract,
    cands: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
) -> bool {
    match cands.head {
        HeadKind4::SingleChoice => supports_single_probability4(contract, cands, view, pending),
        HeadKind4::SubsetPick | HeadKind4::PairPick => {
            contract.certifies_combat() && supports_combat_probability4(cands, view, pending)
        }
        HeadKind4::ScalarValue => false,
    }
}

/// Whether every draw of the raw subset or pair sampler at this question is
/// an answer the engine takes, decodes to exactly itself, and has the
/// product of the sampler's Bernoulli terms over its free entries
/// ([`bernoulli_entry_logprob`]) as its probability, with at least one free
/// entry. Then that product is the answer's probability, as a categorical
/// menu's softmax is ([`supports_behavior_probability4`]).
///
/// - Attackers (`ChooseAttackers`, [`sample_subset_constrained`]): every
///   candidate an offered creature against a defender it may attack,
///   re-encoding to its own entry alone; no creature that may attack only
///   alone; each creature that attacks if able named once, and enough of
///   them among the candidates to meet the declaration's count. The
///   sampler's walk (`AttackSubset`) then takes at most one entry per
///   creature and never leaves a requirement unmet, so every draw is legal.
/// - Blockers (`ChooseBlockers`, [`sample_pairs_constrained`]): every pair
///   encoded, distinct, offered and a legal block on its own; blocking
///   nothing legal, so no block requirement (`obeying`) refuses a draw; and
///   no attacker's count able to move a draw ([`attacker_counts_may_move`]),
///   so no draw is repaired and none receives another's mass.
///
/// Every other subset (cards, targets, discards) and every other question is
/// left out: their decoders may fill or trim a draw.
#[must_use]
pub fn supports_combat_probability4(
    cands: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
) -> bool {
    if view.owed.is_some() || view.casting.is_some() {
        return false;
    }
    match (cands.head, pending) {
        (HeadKind4::SubsetPick, Pending::ChooseAttackers { .. }) => {
            attackers_certify(cands, pending)
        }
        (HeadKind4::PairPick, Pending::ChooseBlockers { .. }) => blockers_certify(cands, pending),
        _ => false,
    }
}

/// Whether `action` re-encodes to the single entry `index` and nothing else.
fn encodes_to_entry(
    cands: &EncodedCandidates4,
    pending: &Pending,
    action: &PlayerAction,
    index: usize,
) -> bool {
    encode_executed_action4(cands, pending, action).is_some_and(|target| {
        target
            .multi_mask
            .iter()
            .enumerate()
            .all(|(at, &bit)| (bit == 1) == (at == index))
    })
}

fn attackers_certify(cands: &EncodedCandidates4, pending: &Pending) -> bool {
    let Pending::ChooseAttackers {
        player,
        attackers,
        defenders,
        required,
        alone,
        minimum_required,
        limits,
    } = pending
    else {
        return false;
    };
    if cands.candidates.is_empty() || !alone.is_empty() {
        return false;
    }
    let mut named = std::collections::BTreeSet::new();
    if !required.iter().all(|id| named.insert(*id)) {
        return false;
    }
    // The question without its requirements: what each entry is on its own.
    let entry_rules = Pending::ChooseAttackers {
        player: *player,
        attackers: attackers.clone(),
        defenders: defenders.clone(),
        required: Vec::new(),
        alone: Vec::new(),
        minimum_required: None,
        limits: limits.clone(),
    };
    for (index, candidate) in cands.candidates.iter().enumerate() {
        let (Some(creature), Some(defender)) = (candidate.object_id, candidate.defender) else {
            return false;
        };
        let single = PlayerAction::DeclareAttackers {
            attackers: vec![(creature, defender)],
        };
        if entry_rules.answer_fault(&single).is_some()
            || !encodes_to_entry(cands, pending, &single, index)
        {
            return false;
        }
    }
    let minimum = minimum_required.map_or(required.len(), |n| n as usize);
    let offered = required
        .iter()
        .filter(|id| cands.candidates.iter().any(|c| c.object_id == Some(**id)))
        .count();
    if offered < minimum {
        return false;
    }
    // The walk is forced up to its first free entry, the same for every draw.
    let mut subset = AttackSubset::new(
        cands.candidates.iter().filter_map(|c| c.object_id),
        required,
        alone,
        *minimum_required,
    );
    for candidate in &cands.candidates {
        let Some(id) = candidate.object_id else {
            continue;
        };
        match subset.options(id) {
            (true, true) => return true,
            (true, false) => subset.take(id),
            _ => {}
        }
    }
    false
}

fn blockers_certify(cands: &EncodedCandidates4, pending: &Pending) -> bool {
    let n = cands.pairs.len();
    if n == 0
        || cands.pair_objects.len() != n
        || attacker_counts_may_move(cands, pending)
        || pending
            .answer_fault(&PlayerAction::DeclareBlockers {
                blockers: Vec::new(),
            })
            .is_some()
    {
        return false;
    }
    // Every pair encoded: the first is free in every draw.
    cands.pairs.iter().zip(&cands.pair_objects).enumerate().all(
        |(index, (&[blocker, attacker], &pair))| {
            let single = PlayerAction::DeclareBlockers {
                blockers: vec![pair],
            };
            blocker >= 0
                && attacker >= 0
                && pending.answer_fault(&single).is_none()
                && encodes_to_entry(cands, pending, &single, index)
        },
    )
}

/// Whether a recorded combat draw's free entries are the sampler's own: those
/// [`subset_free_mask_of`] or [`pair_free_mask_of`] read off the executed
/// `mask` in canonical order, with at least one free. A converter holds a
/// certified subset or pair to this before it keeps the draw's probability.
#[must_use]
pub fn combat_draw_is_canonical(
    cands: &EncodedCandidates4,
    pending: &Pending,
    mask: &[u8],
    free_mask: &[u8],
) -> bool {
    let canonical = match cands.head {
        HeadKind4::SubsetPick => subset_free_mask_of(cands, pending, mask),
        HeadKind4::PairPick => pair_free_mask_of(cands, pending, mask),
        HeadKind4::SingleChoice | HeadKind4::ScalarValue => None,
    };
    let width = match cands.head {
        HeadKind4::PairPick => cands.pairs.len(),
        _ => cands.candidates.len(),
    };
    mask.len() == width && canonical.as_deref() == Some(free_mask) && free_mask.contains(&1)
}
