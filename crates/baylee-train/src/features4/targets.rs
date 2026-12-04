/// Computes the binary `free_mask` (`1` = free Bernoulli decision, `0` = forced
/// or forbidden by constraints, `P0-3`) when visiting `cands.candidates` in
/// `visit_order` (completed with any remaining indices in `0..N`).
///
/// # Panics
/// If the internal attacker-count map loses an entry inserted in the same call.
#[must_use]
pub fn compute_subset_free_mask(
    cands: &EncodedCandidates4,
    pending: &Pending,
    multi_mask: &[u8],
    visit_order: &[u16],
) -> Vec<u8> {
    let n = cands.candidates.len();
    let mut free_mask = vec![0_u8; n];
    if n == 0 {
        return free_mask;
    }
    let mut order: Vec<usize> = Vec::with_capacity(n);
    let mut in_order = vec![false; n];
    for &idx in visit_order {
        let i = idx as usize;
        if i < n && !in_order[i] {
            in_order[i] = true;
            order.push(i);
        }
    }
    for (i, &visited) in in_order.iter().enumerate() {
        if !visited {
            order.push(i);
        }
    }

    if let Pending::ChooseAttackers {
        required,
        alone,
        minimum_required,
        ..
    } = pending
    {
        let mut subset = AttackSubset::new(
            cands.candidates.iter().filter_map(|c| c.object_id),
            required,
            alone,
            *minimum_required,
        );
        for i in order {
            let Some(id) = cands.candidates[i].object_id else {
                continue;
            };
            let (can_take, can_skip) = subset.options(id);
            free_mask[i] = u8::from(can_take && can_skip);
            if can_take && (!can_skip || multi_mask.get(i).copied().unwrap_or(0) != 0) {
                subset.take(id);
            }
        }
        return free_mask;
    }

    let min_k = (cands.min_choices as usize).min(n);
    let max_k = (cands.max_choices as usize).min(n);
    let mut picked = 0_usize;
    for (pos, i) in order.into_iter().enumerate() {
        let rem = n - pos;
        if picked >= max_k {
            free_mask[i] = 0;
        } else if picked + rem <= min_k {
            free_mask[i] = 0;
            picked += 1;
        } else {
            free_mask[i] = 1;
            if multi_mask.get(i).copied().unwrap_or(0) != 0 {
                picked += 1;
            }
        }
    }
    free_mask
}

/// Computes the binary `free_mask` (`1` = free Bernoulli decision, `0` =
/// forbidden because blocker is already assigned, `P0-3`) for `PairPick` when
/// visiting `cands.pair_objects` in `visit_order`.
#[must_use]
pub fn compute_pair_free_mask(
    cands: &EncodedCandidates4,
    multi_mask: &[u8],
    visit_order: &[u16],
) -> Vec<u8> {
    let n = cands.pair_objects.len();
    let mut free_mask = vec![0_u8; n];
    if n == 0 {
        return free_mask;
    }
    let mut order: Vec<usize> = Vec::with_capacity(n);
    let mut in_order = vec![false; n];
    for &idx in visit_order {
        let i = idx as usize;
        if i < n && !in_order[i] {
            in_order[i] = true;
            order.push(i);
        }
    }
    for (i, &visited) in in_order.iter().enumerate() {
        if !visited {
            order.push(i);
        }
    }

    let mut used_blockers: Vec<ObjectId> = Vec::new();
    for i in order {
        let (blk, _atk) = cands.pair_objects[i];
        if used_blockers.contains(&blk) {
            free_mask[i] = 0;
        } else {
            free_mask[i] = 1;
            if multi_mask.get(i).copied().unwrap_or(0) != 0 {
                used_blockers.push(blk);
            }
        }
    }
    free_mask
}

/// Normalizes an integer `v` in `[min, max]` into `[0.0, 1.0]`, using linear
/// scaling when `max - min <= 20` and log-scaling when `max - min > 20` (`P1-8`).
#[must_use]
pub fn normalize_scalar_choice(v: u32, min: u32, max: u32) -> f32 {
    let lo = min;
    let hi = max.max(lo);
    let span = hi.saturating_sub(lo);
    if span == 0 {
        return 0.0;
    }
    let offset = v.clamp(lo, hi).saturating_sub(lo);
    if span <= 20 {
        (offset as f32 / span as f32).clamp(0.0, 1.0)
    } else {
        ((f64::from(offset).ln_1p() / f64::from(span).ln_1p()) as f32).clamp(0.0, 1.0)
    }
}

/// Inverts [`normalize_scalar_choice`] back to an integer in `[min, max]`.
#[must_use]
pub fn denormalize_scalar_choice(scalar_norm: f32, min: u32, max: u32) -> u32 {
    let lo = min;
    let hi = max.max(lo);
    let span = hi.saturating_sub(lo);
    if span == 0 {
        return lo;
    }
    let norm = scalar_norm.clamp(0.0, 1.0);
    let offset = if span <= 20 {
        (norm * span as f32).round() as u32
    } else {
        ((f64::from(norm) * f64::from(span).ln_1p()).exp_m1().round() as u32).min(span)
    };
    lo.saturating_add(offset).clamp(lo, hi)
}

/// Encodes a canonical BC teacher [`PlayerAction`] into a
/// [`TeacherTarget4`] against `cands`.
///
/// Never falls back to `single_idx = 0` when an action is missing from `cands`:
/// returns `None` so `convert4` increments `unencoded_decisions` honestly (`P0-2`).
#[must_use]
pub fn encode_teacher_action4(
    cands: &EncodedCandidates4,
    pending: &Pending,
    action: &PlayerAction,
) -> Option<TeacherTarget4> {
    encode_action4(cands, pending, action, true)
}

/// Encodes an executed policy action without canonicalizing subset members.
///
/// Neural behavior masks and probabilities refer to the actual selected objects
/// and defenders. BC teachers keep their existing canonical targets through
/// [`encode_teacher_action4`]; single-choice equivalence groups remain intact.
#[must_use]
pub fn encode_executed_action4(
    cands: &EncodedCandidates4,
    pending: &Pending,
    action: &PlayerAction,
) -> Option<TeacherTarget4> {
    encode_action4(cands, pending, action, false)
}

#[allow(
    clippy::too_many_lines,
    reason = "Explicit action-to-label mapping for each Pending variant"
)]
fn encode_action4(
    cands: &EncodedCandidates4,
    pending: &Pending,
    action: &PlayerAction,
    canonicalize: bool,
) -> Option<TeacherTarget4> {
    let mut target = TeacherTarget4::default();
    match cands.head {
        HeadKind4::SingleChoice => {
            if let Some(idx) = cands
                .candidates
                .iter()
                .position(|c| c.action.as_ref() == Some(action))
            {
                target.single_idx = idx as u16;
                return Some(target);
            }
            if let Some(idx) = cands
                .candidates
                .iter()
                .position(|c| matches_grouped_single_action(c, action))
            {
                target.single_idx = idx as u16;
                return Some(target);
            }
            // Match ChooseObjects / ChooseTargets / ChooseTargetBatch for single-target questions
            if let (
                Pending::ChooseTargets { .. },
                PlayerAction::ChooseObjects { objects }
                | PlayerAction::ChooseTargets { objects, .. }
                | PlayerAction::ChooseTargetBatch { objects, .. },
            ) = (pending, action)
            {
                let players = match action {
                    PlayerAction::ChooseTargets { players, .. }
                    | PlayerAction::ChooseTargetBatch { players, .. } => players.as_slice(),
                    _ => &[],
                };
                if objects.is_empty()
                    && players.is_empty()
                    && let Some(idx) = cands.candidates.iter().position(|c| {
                        matches!(
                            &c.action,
                            Some(PlayerAction::ChooseTargets { objects: o, players: p })
                                if o.is_empty() && p.is_empty()
                        )
                    })
                {
                    target.single_idx = idx as u16;
                    return Some(target);
                }
                if let Some(&first_oid) = objects.first()
                    && let Some(idx) = cands.candidates.iter().position(|c| {
                        matches!(
                            &c.action,
                            Some(PlayerAction::ChooseTargets { objects: o, .. })
                                if o.first() == Some(&first_oid)
                        )
                    })
                {
                    target.single_idx = idx as u16;
                    return Some(target);
                }
                if objects.is_empty()
                    && let Some(&first_pid) = players.first()
                    && let Some(idx) = cands.candidates.iter().position(|c| {
                        matches!(
                            &c.action,
                            Some(PlayerAction::ChooseTargets { objects: o, players: p })
                                if o.is_empty() && p.first() == Some(&first_pid)
                        )
                    })
                {
                    target.single_idx = idx as u16;
                    return Some(target);
                }
            }
            if let (Pending::Arrange { .. }, PlayerAction::Arrange { piles: act_piles }) =
                (pending, action)
                && let Some(idx) = cands.candidates.iter().position(|c| {
                    let Some(PlayerAction::Arrange { piles: cand_piles }) = &c.action else {
                        return false;
                    };
                    cand_piles.len() == act_piles.len()
                        && cand_piles.iter().zip(act_piles.iter()).all(|(cp, ap)| {
                            cp.len() == ap.len() && ap.iter().all(|oid| cp.contains(oid))
                        })
                })
            {
                target.single_idx = idx as u16;
                return Some(target);
            }
            None
        }

        HeadKind4::SubsetPick => {
            let n = cands.candidates.len();
            if n == 0 {
                return None;
            }
            target.multi_mask = vec![0; n];
            match action {
                PlayerAction::DeclareAttackers { attackers } => {
                    for &(oid, def) in attackers {
                        let maybe_idx = cands
                            .candidates
                            .iter()
                            .position(|c| c.object_id == Some(oid) && c.defender == Some(def))
                            .or_else(|| {
                                canonicalize
                                    .then(|| {
                                        cands
                                            .candidates
                                            .iter()
                                            .position(|c| c.object_id == Some(oid))
                                    })
                                    .flatten()
                            });
                        if let Some(idx) = maybe_idx {
                            target.multi_mask[idx] = 1;
                            target.pick_sequence.push(idx as u16);
                        } else if !canonicalize || cands.candidates.len() < MAX_CANDIDATES {
                            return None;
                        }
                    }
                    if !attackers.is_empty() && target.pick_sequence.is_empty() {
                        return None;
                    }
                    if canonicalize {
                        canonicalize_grouped_subset_mask(
                            cands,
                            &mut target.multi_mask,
                            &mut target.pick_sequence,
                        );
                    }
                    target.free_mask = compute_subset_free_mask(
                        cands,
                        pending,
                        &target.multi_mask,
                        &target.pick_sequence,
                    );
                    Some(target)
                }
                PlayerAction::ChooseObjects { objects } => {
                    for oid in objects {
                        let idx = cands
                            .candidates
                            .iter()
                            .position(|c| c.object_id == Some(*oid))?;
                        target.multi_mask[idx] = 1;
                        target.pick_sequence.push(idx as u16);
                    }
                    if canonicalize {
                        canonicalize_grouped_subset_mask(
                            cands,
                            &mut target.multi_mask,
                            &mut target.pick_sequence,
                        );
                    }
                    target.free_mask = compute_subset_free_mask(
                        cands,
                        pending,
                        &target.multi_mask,
                        &target.pick_sequence,
                    );
                    Some(target)
                }
                PlayerAction::ChooseTargets { objects, players }
                | PlayerAction::ChooseTargetBatch {
                    objects, players, ..
                } => {
                    for oid in objects {
                        let idx = cands
                            .candidates
                            .iter()
                            .position(|c| c.object_id == Some(*oid))?;
                        target.multi_mask[idx] = 1;
                        target.pick_sequence.push(idx as u16);
                    }
                    for pid in players {
                        let idx = cands
                            .candidates
                            .iter()
                            .position(|c| c.player_id == Some(*pid))?;
                        target.multi_mask[idx] = 1;
                        target.pick_sequence.push(idx as u16);
                    }
                    if canonicalize {
                        canonicalize_grouped_subset_mask(
                            cands,
                            &mut target.multi_mask,
                            &mut target.pick_sequence,
                        );
                    }
                    target.free_mask = compute_subset_free_mask(
                        cands,
                        pending,
                        &target.multi_mask,
                        &target.pick_sequence,
                    );
                    Some(target)
                }
                _ => None,
            }
        }

        HeadKind4::PairPick => {
            let n = cands.pair_objects.len();
            target.multi_mask = vec![0; n];
            if let PlayerAction::DeclareBlockers { blockers } = action {
                for &(blk, atk) in blockers {
                    if let Some(idx) = cands
                        .pair_objects
                        .iter()
                        .position(|&(b, a)| b == blk && a == atk)
                    {
                        target.multi_mask[idx] = 1;
                        target.pick_sequence.push(idx as u16);
                    } else if cands.pair_objects.len() < MAX_PAIRS {
                        return None;
                    }
                }
                if !blockers.is_empty() && target.pick_sequence.is_empty() {
                    return None;
                }
                target.free_mask =
                    compute_pair_free_mask(cands, &target.multi_mask, &target.pick_sequence);
                return Some(target);
            }
            None
        }

        HeadKind4::ScalarValue => {
            if let PlayerAction::ChooseNumber(v) = action {
                if let Pending::ChooseNumber { min, max, .. } = pending {
                    if *v < *min || *v > *max {
                        return None;
                    }
                } else if *v < cands.min_choices || *v > cands.max_choices {
                    return None;
                }
                let clamped = (*v).clamp(cands.min_choices, cands.max_choices);
                target.scalar_norm =
                    normalize_scalar_choice(clamped, cands.min_choices, cands.max_choices);
                return Some(target);
            }
            None
        }
    }
}

/// Decodes a [`TeacherTarget4`] (or model prediction) back into a legal
/// [`PlayerAction`] for `pending`.
#[must_use]
#[allow(
    clippy::too_many_lines,
    reason = "Inverse label-to-action mapping for each Pending variant"
)]
pub fn decode_action4(
    cands: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
    choice: &TeacherTarget4,
) -> Option<PlayerAction> {
    match cands.head {
        HeadKind4::SingleChoice => cands
            .candidates
            .get(choice.single_idx as usize)
            .and_then(|c| c.action.clone()),

        HeadKind4::SubsetPick => match pending {
            Pending::ChooseAttackers {
                defenders, limits, ..
            } => {
                let default_def = choose_best_attack_target(view, defenders)?;
                let mut chosen: Vec<(ObjectId, Defender)> = Vec::new();
                let def_for = |cid: ObjectId| -> Defender {
                    if let Some(lim) = limits.iter().find(|l| l.creature == cid)
                        && !lim.defenders.contains(&default_def)
                        && let Some(&first_d) = lim.defenders.first()
                    {
                        return first_d;
                    }
                    default_def
                };
                for (idx, cand) in cands.candidates.iter().enumerate() {
                    if choice.multi_mask.get(idx).copied().unwrap_or(0) != 0
                        && let Some(oid) = cand.object_id
                        && !chosen.iter().any(|(c, _)| *c == oid)
                    {
                        let def = cand.defender.unwrap_or_else(|| def_for(oid));
                        chosen.push((oid, def));
                    }
                }
                let answer = PlayerAction::DeclareAttackers { attackers: chosen };
                if pending.answer_fault(&answer).is_none() {
                    Some(answer)
                } else {
                    baylee_engine::choice::timeout_answer(pending)
                }
            }
            Pending::MulliganBottom { count, .. } | Pending::DiscardChoice { count, .. } => {
                let need = usize::from(*count);
                let mut objects: Vec<ObjectId> = Vec::new();
                for (idx, cand) in cands.candidates.iter().enumerate() {
                    if choice.multi_mask.get(idx).copied().unwrap_or(0) != 0
                        && let Some(oid) = cand.object_id
                        && objects.len() < need
                    {
                        objects.push(oid);
                    }
                }
                for cand in &cands.candidates {
                    if objects.len() >= need {
                        break;
                    }
                    if let Some(oid) = cand.object_id
                        && !objects.contains(&oid)
                    {
                        objects.push(oid);
                    }
                }
                Some(PlayerAction::ChooseObjects { objects })
            }
            Pending::ChooseCards { min, max, .. } => {
                let mut objects: Vec<ObjectId> = Vec::new();
                for (idx, cand) in cands.candidates.iter().enumerate() {
                    if choice.multi_mask.get(idx).copied().unwrap_or(0) != 0
                        && let Some(oid) = cand.object_id
                        && objects.len() < usize::from(*max)
                    {
                        objects.push(oid);
                    }
                }
                if objects.len() < usize::from(*min) {
                    for cand in &cands.candidates {
                        if objects.len() >= usize::from(*min) {
                            break;
                        }
                        if let Some(oid) = cand.object_id
                            && !objects.contains(&oid)
                        {
                            objects.push(oid);
                        }
                    }
                }
                Some(PlayerAction::ChooseObjects { objects })
            }
            Pending::ChooseTargets { min, max, .. } => {
                let mut objects: Vec<ObjectId> = Vec::new();
                let mut players: Vec<PlayerId> = Vec::new();
                let max_n = *max as usize;
                let min_n = *min as usize;
                for (idx, cand) in cands.candidates.iter().enumerate() {
                    if choice.multi_mask.get(idx).copied().unwrap_or(0) != 0
                        && (objects.len() + players.len()) < max_n
                    {
                        if let Some(oid) = cand.object_id {
                            objects.push(oid);
                        } else if let Some(pid) = cand.player_id {
                            players.push(pid);
                        }
                    }
                }
                if (objects.len() + players.len()) < min_n {
                    for cand in &cands.candidates {
                        if (objects.len() + players.len()) >= min_n {
                            break;
                        }
                        if let Some(oid) = cand.object_id {
                            if !objects.contains(&oid) {
                                objects.push(oid);
                            }
                        } else if let Some(pid) = cand.player_id
                            && !players.contains(&pid)
                        {
                            players.push(pid);
                        }
                    }
                }
                Some(PlayerAction::ChooseTargets { objects, players })
            }
            _ => None,
        },

        HeadKind4::PairPick => {
            if let Pending::ChooseBlockers { .. } = pending {
                let mut blockers: Vec<(ObjectId, ObjectId)> = Vec::new();
                for (idx, &(blk, atk)) in cands.pair_objects.iter().enumerate() {
                    if choice.multi_mask.get(idx).copied().unwrap_or(0) != 0
                        && !blockers.iter().any(|&(b, _)| b == blk)
                    {
                        blockers.push((blk, atk));
                    }
                }
                return Some(PlayerAction::DeclareBlockers { blockers });
            }
            None
        }

        HeadKind4::ScalarValue => match pending {
            Pending::ChooseNumber { min, max, .. } => {
                let lo = cands.min_choices.max(*min);
                let hi = cands.max_choices.clamp(lo, *max);
                let v = denormalize_scalar_choice(choice.scalar_norm, lo, hi);
                Some(PlayerAction::ChooseNumber(v.clamp(*min, *max)))
            }
            _ => None,
        },
    }
}

/// Whether the complete sampling menu has a one-to-one action mapping suitable
/// for a categorical behavior probability. The test depends only on the state
/// and the offered menu.
#[must_use]
pub fn supports_behavior_probability4(
    cands: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
) -> bool {
    supports_single_probability4(ProbabilityContract::Categorical, cands, view, pending)
}

/// Whether a single choice keeps its drawn index's behaviour probability
/// under `contract`. The test depends only on the state and the offered menu.
///
/// Under every contract each entry must be an action the question takes that
/// re-encodes to that entry alone ([`single_menu_alias_under4`]), outside
/// payments and casts, at a certified question kind. Under the categorical
/// and combat contracts no two entries may share an effect either: a land's
/// intrinsic mana (`ActivateManaAbility`) beside an indexed activation of the
/// same land leaves the whole menu out. Under
/// [`ProbabilityContract::CombatMana`] that pair stays in when both entries
/// stand for the same land, or the same group of lands: each index is its own
/// recorded answer, so the drawn index's probability is exact though another
/// index has the same effect.
#[must_use]
pub fn supports_single_probability4(
    contract: ProbabilityContract,
    cands: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
) -> bool {
    // The subset decoder can fill, trim or replace a sampled mask; the pair
    // sampler merges the mass of multiple draws when it repairs blocker counts.
    // Payment can rewrite a grouped mana activation's source after decoding.
    cands.head == HeadKind4::SingleChoice
        && cands.candidates.len() >= 2
        && single_choice_exclusion_under4(contract, cands, view, pending).is_none()
}

/// Why a single choice's menu keeps no behaviour probability under the
/// categorical contract ([`supports_behavior_probability4`]), read in this
/// order: a payment is owed; a spell is being cast; the question is of a
/// kind outside the certified ones; or an entry of the menu does not map
/// one-to-one onto its own action. `None`: the menu certifies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SingleExclusion4 {
    /// `view.owed`: a payment step, whose decoder may rewrite a grouped
    /// mana activation's source.
    Payment,
    /// `view.casting`: a question asked while a spell is being cast.
    Casting,
    /// A question kind outside the certified ones.
    Prompt,
    /// An entry without its own action, or two entries of one action.
    Alias,
}

/// The first reason, in [`SingleExclusion4`]'s order, a single choice of two
/// or more entries keeps no behaviour probability under the categorical
/// contract; `None` where it keeps it.
#[must_use]
pub fn single_choice_exclusion4(
    cands: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
) -> Option<SingleExclusion4> {
    single_choice_exclusion_under4(ProbabilityContract::Categorical, cands, view, pending)
}

/// The first reason, in [`SingleExclusion4`]'s order, a single choice of two
/// or more entries keeps no behaviour probability under `contract`; `None`
/// where it keeps it.
#[must_use]
pub fn single_choice_exclusion_under4(
    contract: ProbabilityContract,
    cands: &EncodedCandidates4,
    view: &PlayerView,
    pending: &Pending,
) -> Option<SingleExclusion4> {
    if view.owed.is_some() {
        Some(SingleExclusion4::Payment)
    } else if view.casting.is_some() {
        Some(SingleExclusion4::Casting)
    } else if !matches!(
        pending,
        Pending::Priority { .. }
            | Pending::Mulligan { .. }
            | Pending::YesNo { .. }
            | Pending::ChooseColor { .. }
            | Pending::ChooseSubtype { .. }
            | Pending::ChooseCardType { .. }
            | Pending::ChooseCardName { .. }
            | Pending::ChoosePlayer { .. }
            | Pending::ChoosePile { .. }
    ) {
        Some(SingleExclusion4::Prompt)
    } else if single_menu_alias_under4(contract, cands, pending).is_none() {
        None
    } else {
        Some(SingleExclusion4::Alias)
    }
}

/// Whether every entry of a single choice's menu is an action the question
/// takes that re-encodes to that entry alone, and no two share an effect
/// through the mana shortcut: the sampled index is then the executed
/// action's, and no other index executes it.
#[must_use]
pub fn single_menu_round_trips4(cands: &EncodedCandidates4, pending: &Pending) -> bool {
    single_menu_alias4(cands, pending).is_none()
}

/// Why an entry of a single choice's menu does not map one to one onto its
/// own action ([`single_menu_alias_under4`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MenuAlias4 {
    /// The entry executes no action.
    NoAction,
    /// A granted path, which can alias an ordinary cast.
    Granted,
    /// An action the question refuses.
    Refused,
    /// An action that re-encodes to another entry, or to none.
    ReEncodes,
    /// A mana ability the shortcut can dispatch as an indexed activation of
    /// the same source.
    ManaShortcut,
}

/// The first entry of a single choice's menu that does not map one to one
/// onto its own action under the categorical contract, and why; `None`
/// where every entry does.
#[must_use]
pub fn single_menu_alias4(
    cands: &EncodedCandidates4,
    pending: &Pending,
) -> Option<(usize, MenuAlias4)> {
    single_menu_alias_under4(ProbabilityContract::Categorical, cands, pending)
}

/// The first entry of a single choice's menu that keeps the menu's drawn
/// index from carrying its probability under `contract`, and why; `None`
/// where no entry does. Every entry is read: one an earlier entry's alias
/// leaves unread cannot hide.
#[must_use]
pub fn single_menu_alias_under4(
    contract: ProbabilityContract,
    cands: &EncodedCandidates4,
    pending: &Pending,
) -> Option<(usize, MenuAlias4)> {
    cands
        .candidates
        .iter()
        .enumerate()
        .find_map(|(index, candidate)| {
            let Some(action) = candidate.action.as_ref() else {
                return Some((index, MenuAlias4::NoAction));
            };
            // Granted paths can alias an ordinary cast. The mana shortcut can
            // dispatch the same activation as a specifically indexed mana ability.
            let alias = if matches!(action, PlayerAction::TakeGrantedAction { .. }) {
                Some(MenuAlias4::Granted)
            } else if pending.answer_fault(action).is_some() {
                Some(MenuAlias4::Refused)
            } else if encode_executed_action4(cands, pending, action)
                .is_none_or(|target| usize::from(target.single_idx) != index)
            {
                Some(MenuAlias4::ReEncodes)
            } else if let PlayerAction::ActivateManaAbility { source } = action
                && cands.candidates.iter().any(|other| {
                    mana_shortcut_collides(contract, candidate, *source, other)
                })
            {
                Some(MenuAlias4::ManaShortcut)
            } else {
                None
            };
            alias.map(|alias| (index, alias))
        })
}

/// Whether `other`, an entry beside `mana` (`ActivateManaAbility { source }`),
/// is an indexed activation the shortcut may dispatch it as, and `contract`
/// leaves such a pair out. [`ProbabilityContract::CombatMana`] keeps the pair
/// where both entries stand for the same land, or the same group of lands:
/// two indices of one effect, each its own recorded answer. A pair whose
/// entries stand for different copies stays out under every contract.
fn mana_shortcut_collides(
    contract: ProbabilityContract,
    mana: &Candidate4,
    source: ObjectId,
    other: &Candidate4,
) -> bool {
    let Some(PlayerAction::ActivateAbility {
        source: indexed, ..
    }) = other.action
    else {
        return false;
    };
    let related = indexed == source
        || mana.group_object_ids.contains(&indexed)
        || other.group_object_ids.contains(&source);
    let same_lands = indexed == source && mana.group_object_ids == other.group_object_ids;
    related && !(contract.certifies_mana_aliases() && same_lands)
}

fn choose_best_attack_target(view: &PlayerView, targets: &[Defender]) -> Option<Defender> {
    // Prefer an opponent player who can be killed or has the lowest positive life
    let mut best: Option<(i32, Defender)> = None;
    for &def in targets {
        let score = match def {
            Defender::Player(pid) => view.seats.get(pid.get() as usize).map_or(20, |s| -s.life),
            Defender::Planeswalker(_) | Defender::Battle(_) => 0,
        };
        if best.is_none_or(|(b_score, _)| score > b_score) {
            best = Some((score, def));
        }
    }
    best.map(|(_, d)| d)
}

fn matches_grouped_single_action(cand: &Candidate4, action: &PlayerAction) -> bool {
    if cand.group_object_ids.is_empty() {
        return false;
    }
    match (&cand.action, action) {
        (
            Some(PlayerAction::ActivateManaAbility { .. }),
            PlayerAction::ActivateManaAbility { source },
        ) => cand.group_object_ids.contains(source),
        (
            Some(PlayerAction::ActivateAbility {
                ability_index: c_idx,
                ..
            }),
            PlayerAction::ActivateAbility {
                source,
                ability_index: a_idx,
            },
        ) => c_idx == a_idx && cand.group_object_ids.contains(source),
        (
            Some(PlayerAction::ChooseObjects { objects: c_objs }),
            PlayerAction::ChooseObjects { objects: a_objs },
        ) if c_objs.len() == 1 && a_objs.len() == 1 => cand.group_object_ids.contains(&a_objs[0]),
        (
            Some(PlayerAction::ChooseTargets {
                objects: c_objs,
                players: c_pl,
            }),
            PlayerAction::ChooseTargets {
                objects: a_objs,
                players: a_pl,
            }
            | PlayerAction::ChooseTargetBatch {
                objects: a_objs,
                players: a_pl,
                ..
            },
        ) if c_objs.len() == 1 && c_pl.is_empty() && a_objs.len() == 1 && a_pl.is_empty() => {
            cand.group_object_ids.contains(&a_objs[0])
        }
        _ => false,
    }
}

fn canonicalize_grouped_subset_mask(
    cands: &EncodedCandidates4,
    multi_mask: &mut [u8],
    pick_sequence: &mut Vec<u16>,
) {
    // Only active when within-group ranks (`feat[47] > 0.0`) were populated for grouped entities.
    if !cands.candidates.iter().any(|c| c.feat[47] > 0.0) {
        return;
    }
    let mut groups: BTreeMap<(i16, i8, u64), Vec<usize>> = BTreeMap::new();
    for (idx, cand) in cands.candidates.iter().enumerate() {
        if cand.entity_idx >= 0 {
            let def_key = match cand.defender {
                None => 0,
                Some(Defender::Player(p)) => 1 + u64::from(p.get()),
                Some(Defender::Planeswalker(id)) => (1 << 16) | pack_object_id(id),
                Some(Defender::Battle(id)) => (2 << 16) | pack_object_id(id),
            };
            groups
                .entry((cand.entity_idx, cand.rel_seat_idx, def_key))
                .or_default()
                .push(idx);
        }
    }
    let mut changed = false;
    for indices in groups.values() {
        if indices.len() <= 1 {
            continue;
        }
        let chosen_count = indices
            .iter()
            .filter(|&&i| multi_mask.get(i).copied().unwrap_or(0) != 0)
            .count();
        for (rank, &i) in indices.iter().enumerate() {
            let want = u8::from(rank < chosen_count);
            if multi_mask[i] != want {
                multi_mask[i] = want;
                changed = true;
            }
        }
    }
    if changed {
        pick_sequence.clear();
        for (i, &bit) in multi_mask.iter().enumerate() {
            if bit != 0 {
                pick_sequence.push(i as u16);
            }
        }
    }
}
